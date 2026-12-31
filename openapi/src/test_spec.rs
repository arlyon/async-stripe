//! Builds small specs for tests, so that they start from what Stripe writes
//! instead of from our own types.

use serde_json::{Value, json};

use crate::codegen::CodeGen;
use crate::component_catalog::ComponentId;
use crate::crates::{CrateConfig, CrateGen, CrateInfo};
use crate::definitions::Definitions;
use crate::rust_api::RustApi;
use crate::spec::Spec;
use crate::stripe_api::{ItemId, ItemKind, StripeApi, Type};
use crate::url_finder::UrlFinder;

pub struct TestSpec(Value);

impl TestSpec {
    /// Every spec has the request that `ApiVersion` is taken from.
    pub fn new() -> Self {
        let spec = json!({
            "openapi": "3.0.0",
            "info": { "title": "Test", "version": "2025-01-01.test" },
            "paths": {},
            "components": { "schemas": { "error": object(json!({ "message": string() })) } },
        });
        let version = json!({ "type": "string", "enum": ["2025-01-01.test"] });
        Self(spec).component("webhook_endpoint", "core", json!({ "id": id() })).request(
            "webhook_endpoint",
            "post",
            "create",
            "/v1/webhook_endpoints",
            json!({ "api_version": version }),
            reference("webhook_endpoint"),
        )
    }

    /// Add an object with these properties, all of them required.
    pub fn component(self, name: &str, package: &str, mut properties: Value) -> Self {
        properties["object"] = json!({ "type": "string", "enum": [name] });
        let mut schema = object(properties);
        schema["x-stripeResource"] = json!({ "in_package": package });
        self.schema(name, schema)
    }

    pub fn schema(mut self, name: &str, schema: Value) -> Self {
        self.0["components"]["schemas"][name] = schema;
        self
    }

    /// Add a request with these parameters, all of them optional.
    pub fn request(
        mut self,
        component: &str,
        method: &str,
        name: &str,
        path: &str,
        params: Value,
        returned: Value,
    ) -> Self {
        let mut operation = json!({
            "responses": {
                "200": { "content": { "application/json": { "schema": returned } } },
                "default": { "content": { "application/json": { "schema": reference("error") } } },
            },
        });
        if method == "get" {
            let params = params.as_object().unwrap().iter();
            operation["parameters"] = params
                .map(|(name, schema)| json!({ "in": "query", "name": name, "schema": schema }))
                .collect();
        } else {
            operation["requestBody"]["content"]["application/x-www-form-urlencoded"]["schema"] =
                json!({ "type": "object", "properties": params });
        }
        self.0["paths"][path][method] = operation;

        let operations = &mut self.0["components"]["schemas"][component]["x-stripeOperations"];
        if operations.is_null() {
            *operations = json!([]);
        }
        operations.as_array_mut().unwrap().push(json!({
            "method_name": name,
            "method_on": "service",
            "operation": method,
            "path": path,
        }));
        self
    }

    /// Declare a parameter in the path of a request that was already added.
    pub fn path_param(mut self, path: &str, method: &str, name: &str) -> Self {
        let parameters = &mut self.0["paths"][path][method]["parameters"];
        if parameters.is_null() {
            *parameters = json!([]);
        }
        parameters
            .as_array_mut()
            .unwrap()
            .push(json!({ "in": "path", "name": name, "required": true, "schema": string() }));
        self
    }

    pub fn event(self, event_type: &str, payload: Value) -> Self {
        let mut schema = object(json!({ "object": payload }));
        schema["description"] = json!("Occurs sometimes.");
        schema["x-stripeEvent"] = json!({ "type": event_type });
        self.schema(event_type, schema)
    }

    fn spec(&self) -> Spec {
        Spec::from_json(&self.0).unwrap()
    }

    pub fn try_definitions(&self) -> anyhow::Result<Definitions> {
        Definitions::build(&self.spec(), &UrlFinder::default())
    }

    pub fn definitions(&self) -> Definitions {
        self.try_definitions().unwrap()
    }

    /// Generate with one crate for each of the packages `core` and `billing`.
    pub fn try_codegen(&self) -> anyhow::Result<CodeGen> {
        let krate = |name: &str, packages: &[&str]| CrateGen {
            name: name.to_owned(),
            paths: Vec::new(),
            packages: packages.iter().map(|&package| package.to_owned()).collect(),
            description: String::new(),
        };
        let crates =
            vec![krate("shared", &[]), krate("core", &["core"]), krate("billing", &["billing"])];
        let config = CrateConfig::new(CrateInfo { crates })?;
        CodeGen::new(self.spec(), UrlFinder::default(), "1.0.0".to_owned(), config)
    }

    pub fn codegen(&self) -> CodeGen {
        self.try_codegen().unwrap()
    }
}

pub fn reference(component: &str) -> Value {
    json!({ "$ref": format!("#/components/schemas/{component}") })
}

pub fn string() -> Value {
    json!({ "type": "string" })
}

pub fn id() -> Value {
    json!({ "type": "string", "description": "Unique identifier for the object." })
}

pub fn string_enum(values: &[&str]) -> Value {
    json!({ "type": "string", "enum": values })
}

/// An object with these properties, all of them required.
pub fn object(properties: Value) -> Value {
    let required = properties.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    json!({ "type": "object", "properties": properties, "required": required })
}

pub fn with(mut schema: Value, key: &str, value: Value) -> Value {
    schema[key] = value;
    schema
}

pub fn component(api: &StripeApi, name: &str) -> ComponentId {
    api.catalog.iter().find(|(_, other)| other.as_ref() == name).unwrap().0
}

pub fn model_of(api: &StripeApi, name: &str) -> ItemId {
    api.component(component(api, name)).model
}

/// The parameters of a component's only request with this name.
pub fn params_of(api: &StripeApi, name: &str, request: &str) -> ItemId {
    let mut requests = api.component(component(api, name)).requests.iter();
    requests.find(|other| other.name == request).unwrap().params.unwrap()
}

pub fn field_type<'a>(api: &'a StripeApi, item: ItemId, field: &str) -> &'a Type {
    let ItemKind::Struct { fields, .. } = &api.item(item).kind else { panic!("not a struct") };
    &fields.iter().find(|other| other.wire_name == field).unwrap().typ
}

/// The item found by following these fields from `item`.
pub fn item_at(api: &StripeApi, item: ItemId, fields: &[&str]) -> ItemId {
    fields.iter().fold(item, |item, field| field_type(api, item, field).item().unwrap())
}

/// The generated item found by following these fields from `item`.
pub fn rust_item_at(rust: &RustApi, item: ItemId, fields: &[&str]) -> ItemId {
    fields.iter().fold(item, |item, name| {
        let mut fields = rust.fields(item).iter();
        fields.find(|field| field.wire_name == *name).unwrap().typ.item().unwrap()
    })
}
