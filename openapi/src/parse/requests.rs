use std::collections::HashMap;

use anyhow::{Context, bail, ensure};
use heck::ToSnakeCase;
use tracing::debug;

use super::Parser;
use super::schema::{SchemaContext, SchemaResult};
use crate::component_catalog::ComponentId;
use crate::names::field_ident;
use crate::spec::{
    ObjectSchema, Parameter, ParameterLocation, ResourceOperation, Schema, SchemaOrRef,
};
use crate::stripe_api::{HttpMethod, Item, ItemKind, PathParam, Request, Scalar, Type};

/// Should we skip a currently unsupported request?
fn is_unsupported(operation: &ResourceOperation) -> bool {
    // TODO: what is the relevance of the `method_on` field? A small number of requests
    // use "collection" instead of "service", but the OpenAPI schema does not differentiate
    // so we just end up with duplicate requests if we don't skip like this
    operation.method_on != "service"
        // Skip PDF download (binary format response not supported by client yet)
        || operation.method_name == "pdf"
        // Skip file upload (form/multipart not supported by client yet)
        || (operation.method_name == "create" && operation.path == "/v1/files")
}

/// An operation along with the parts of its specification that we use.
struct RequestSpec<'a> {
    operation: &'a ResourceOperation,
    docs: Option<&'a str>,
    returned: &'a SchemaOrRef,
    error: Option<&'a SchemaOrRef>,
    path_params: Vec<&'a Parameter>,
    query_params: Vec<&'a Parameter>,
    form: Option<&'a ObjectSchema>,
}

impl Parser<'_> {
    pub(super) fn parse_requests(
        &mut self,
        component: &Schema,
        id_types: &HashMap<String, ComponentId>,
    ) -> anyhow::Result<Vec<Request>> {
        let mut details = Vec::with_capacity(component.operations.len());
        for operation in &component.operations {
            if is_unsupported(operation) {
                debug!("Skipping request {} at {}", operation.method_name, operation.path);
                continue;
            }
            details.push(self.find_request_spec(operation).with_context(|| {
                format!("invalid request {:?} {}", operation.method, operation.path)
            })?);
        }
        let names = request_names(&details)?;
        details
            .iter()
            .zip(names)
            .map(|(details, name)| {
                self.parse_request(details, name, id_types).with_context(|| {
                    let ResourceOperation { method, path, .. } = details.operation;
                    format!("invalid request {method:?} {path}")
                })
            })
            .collect()
    }

    fn find_request_spec<'d>(
        &self,
        operation: &'d ResourceOperation,
    ) -> anyhow::Result<RequestSpec<'d>>
    where
        Self: 'd,
    {
        let spec = self.spec;
        let endpoint =
            spec.get_operation(&operation.path, operation.method).context("request not found")?;
        let mut path_params = Vec::new();
        let mut query_params = Vec::new();
        for param in &endpoint.parameters {
            match param.location {
                ParameterLocation::Query => query_params.push(param),
                ParameterLocation::Path => {
                    ensure!(param.required, "expected path parameter to be required");
                    path_params.push(param);
                }
            }
        }
        let form = endpoint.form()?;
        match operation.method {
            HttpMethod::Get => ensure!(form.is_none(), "GET does not support a body"),
            HttpMethod::Post | HttpMethod::Delete => {
                ensure!(query_params.is_empty(), "unexpected query parameters");
            }
        }
        Ok(RequestSpec {
            operation,
            docs: endpoint.description.as_deref(),
            returned: endpoint.ok_response().context("request has no response schema")?,
            error: endpoint.error_response(),
            path_params,
            query_params,
            form,
        })
    }

    fn parse_request(
        &mut self,
        details: &RequestSpec<'_>,
        name: String,
        id_types: &HashMap<String, ComponentId>,
    ) -> anyhow::Result<Request> {
        let path = details.operation.path.trim_start_matches("/v1").to_owned();
        let returned = self.parse_type(SchemaContext::default(), details.returned)?;
        let error = details.error.map(|error| self.parse_type(SchemaContext::default(), error));
        let params = self.parse_params(details)?;
        let path_params = details
            .path_params
            .iter()
            .map(|param| self.parse_path_param(param, &path, params.as_ref(), id_types))
            .collect::<anyhow::Result<_>>()?;
        let params =
            params.map(|kind| self.push(Item { kind, component: None, title: None, docs: None }));
        Ok(Request {
            method: details.operation.method,
            path,
            name,
            docs: details.docs.map(str::to_owned),
            path_params,
            params,
            returned,
            error: error.transpose()?,
        })
    }

    fn parse_path_param(
        &mut self,
        param: &Parameter,
        path: &str,
        params: Option<&ItemKind>,
        id_types: &HashMap<String, ComponentId>,
    ) -> anyhow::Result<PathParam> {
        let name = param.name.clone();
        let typ = self.parse_type(param_context(param), &param.schema)?;
        ensure!(typ == Type::Scalar(Scalar::String), "expected `{name}` to be a string");
        // The name is also used for variables and arguments in Rust, where the
        // required parameters are arguments too.
        let clashes = match params {
            Some(ItemKind::Struct { fields, .. }) => {
                fields.iter().any(|field| field.required && field.wire_name == name)
            }
            _ => false,
        };
        ensure!(
            field_ident(&name) == name && name != "inner" && !clashes,
            "unsupported name for path parameter `{name}`"
        );
        let typ = match id_type_in_path(&name, path, id_types) {
            Some(component) => self.id_type(component),
            None => typ,
        };
        Ok(PathParam { name, typ })
    }

    fn parse_params(&mut self, details: &RequestSpec<'_>) -> anyhow::Result<Option<ItemKind>> {
        if let Some(form) = details.form {
            return match self.parse_object(SchemaContext::default(), form)? {
                SchemaResult::NewItem(kind @ ItemKind::Struct { .. }) => Ok(Some(kind)),
                _ => bail!("expected form parameters to be a struct"),
            };
        }
        if details.query_params.is_empty() {
            return Ok(None);
        }
        let mut fields = Vec::with_capacity(details.query_params.len());
        for param in &details.query_params {
            fields.push(self.parse_field(
                param_context(param),
                &param.name,
                &param.schema,
                param.required,
            )?);
        }
        Ok(Some(ItemKind::Struct { fields, object_tag: None }))
    }
}

fn param_context(param: &Parameter) -> SchemaContext<'_> {
    SchemaContext {
        field_name: Some(&param.name),
        description: param.description.as_deref(),
        id_component: None,
    }
}

/// A name for each request that is unique within the component.
fn request_names(requests: &[RequestSpec<'_>]) -> anyhow::Result<Vec<String>> {
    let base = requests.iter().map(base_request_name).collect::<Vec<_>>();
    let names = requests
        .iter()
        .zip(&base)
        .map(|(request, name)| {
            if base.iter().filter(|other| *other == name).count() == 1 {
                return Ok(name.clone());
            }
            // Needed by e.g. `BankAccount` and `Card`, which can be updated
            // through several parents.
            let param = request.path_params.first().context("duplicate request name")?;
            Ok(format!("{name}_{}", param.name))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    for (index, name) in names.iter().enumerate() {
        ensure!(!names[..index].contains(name), "several requests are named `{name}`");
    }
    Ok(names)
}

fn base_request_name(request: &RequestSpec<'_>) -> String {
    let param = request.path_params.first();
    match (request.operation.method_name.as_str(), param) {
        ("retrieve", None) => "retrieve_for_my_account".to_owned(),
        (name @ ("list" | "create"), Some(param)) => format!("{name}_{}", param.name),
        // Explicit conversion to snake case handles a single method_name "upcomingLines" -
        // all other methods are already snake case
        (name, _) => name.to_snake_case(),
    }
}

/// Guess which component's ID a path parameter is, e.g. `AccountId` for
/// `/accounts/{account}`. Only the first parameter of a path is understood.
/// Parameter names are used inconsistently, so they do not help.
fn id_type_in_path(
    param: &str,
    path: &str,
    id_types: &HashMap<String, ComponentId>,
) -> Option<ComponentId> {
    let (prefix, rest) = path.split_once('{')?;
    if rest.split_once('}')?.0 != param {
        return None;
    }
    let object = match prefix.trim_matches('/').split('/').collect::<Vec<_>>().as_slice() {
        [""] => return None,
        // /accounts -> account
        [name] => singular(name),
        // /treasury/inbound_transfers -> treasury.inbound_transfer
        [class, name] => format!("{class}.{}", singular(name)),
        // Some cases here, but mostly around test helpers, so not too urgent to handle
        _ => return None,
    };
    id_types.get(&object).copied()
}

fn singular(name: &str) -> String {
    // A simple transformation covers the two cases we see in stripe request paths:
    if name.ends_with("ies") {
        // treasury_entries -> treasury_entry
        name.replace("ies", "y")
    } else {
        // accounts -> account
        name.trim_end_matches('s').to_owned()
    }
}
