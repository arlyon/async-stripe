use std::fmt::Write;

use indoc::{formatdoc, writedoc};

use super::FilePrinter;
use super::structs::StructStyle;
use crate::analyze::{Traits, Usage};
use crate::api::{Field, HttpMethod, ItemId, ItemKind, PageKind, Request, Type};
use crate::component_catalog::ComponentId;
use crate::item_layout::SourceFile;
use crate::names::field_ident;
use crate::print::utils::{write_default_impl, write_doc_comment};
use crate::types::RustIdent;

impl FilePrinter<'_> {
    /// Whether `item` holds all of the parameters of one request.
    pub(super) fn is_request_params(&self, item: ItemId) -> bool {
        let SourceFile::ComponentRequests(component) = self.file else { return false };
        let requests = &self.model.api.component(component).requests;
        requests.iter().any(|request| request.params == Some(item))
    }

    pub(super) fn write_request(
        &self,
        component: ComponentId,
        request: &Request,
        out: &mut String,
    ) {
        let name = self.model.names.request(component, request);
        self.write_builder(&name, request, out);

        let output = self.typ(&request.returned);
        let paginate = match &request.returned {
            Type::Page(kind, _) if request.params.is_some() => {
                write_paginate(request, *kind, &output)
            }
            _ => String::new(),
        };
        let build = write_build(request);
        let _ = writedoc!(
            out,
            r#"
            impl {name} {{
                /// Send the request and return the deserialized response.
                pub async fn send<C: StripeClient>(&self, client: &C) -> Result<<Self as StripeRequest>::Output, C::Err> {{
                    self.customize().send(client).await
                }}

                /// Send the request and return the deserialized response, blocking until completion.
                pub fn send_blocking<C: StripeBlockingClient>(&self, client: &C) -> Result<<Self as StripeRequest>::Output, C::Err> {{
                    self.customize().send_blocking(client)
                }}

                {paginate}
            }}

            impl StripeRequest for {name} {{
                type Output = {output};

                {build}
            }}
        "#
        );
    }

    /// Write the public struct for a request: its path parameters, and `inner`
    /// for the parameters that are sent in the query or body.
    fn write_builder(&self, name: &RustIdent, request: &Request, out: &mut String) {
        if let Some(docs) = &request.docs {
            let _ = writeln!(out, "{}", write_doc_comment(docs, 1).trim_end());
        }

        let private =
            |name: &str, typ| Field { wire_name: name.to_owned(), docs: None, typ, required: true };
        let mut fields = Vec::new();
        fields.extend(request.params.map(|params| private("inner", Type::Item(params))));
        fields.extend(request.path_params.iter().map(|p| private(&p.name, p.typ.clone())));
        let style = StructStyle {
            name,
            usage: Usage { sent: true, received: false },
            traits: Traits { copy: false, eq: false },
            public: true,
            public_fields: false,
            object_tag: None,
        };
        self.write_struct(&fields, style, out);

        let params = match request.params.map(|params| &self.model.api.item(params).kind) {
            Some(ItemKind::Struct { fields, .. }) => fields.as_slice(),
            _ => &[],
        };
        let (required, optional): (Vec<_>, Vec<_>) = params.iter().partition(|f| f.required);

        let mut args = Vec::new();
        let mut values = String::new();
        for param in &request.path_params {
            args.push(format!("{}:impl Into<{}>", param.name, self.typ(&param.typ)));
            let _ = write!(values, "{}: {}.into(),", param.name, param.name);
        }
        let mut inner_values = String::new();
        for field in required {
            let ident = field_ident(&field.wire_name);
            args.push(format!("{ident}:impl Into<{}>", self.field_type(field)));
            let _ = write!(inner_values, "{ident}.into(),");
        }
        if let Some(params) = request.params {
            let _ = write!(values, "inner: {}::new({inner_values})", self.item_path(params));
        }

        let args_str = args.join(",");
        let mut body = formatdoc! {
            r"
                /// Construct a new `{name}`.
                pub fn new({args_str}) -> Self {{
                    Self {{
                        {values}
                    }}
                }}
                "
        };
        for field in optional {
            let ident = field_ident(&field.wire_name);
            let typ = self.stored_type(field.typ.non_null());
            if let Some(docs) = &field.docs {
                let _ = writeln!(body, "{}", write_doc_comment(docs, 1).trim_end());
            }
            let _ = writedoc!(
                body,
                r#"
                pub fn {ident}(mut self, {ident}: impl Into<{typ}>) -> Self {{
                    self.inner.{ident} = Some({ident}.into());
                    self
                }}
                "#
            );
        }

        let _ = writedoc!(
            out,
            r"
            impl {name} {{
                {body}
            }}
                "
        );
        if args.is_empty() {
            write_default_impl(name, out);
        }
    }
}

/// An expression for the request's path, using variables named after its
/// parameters.
fn path_expression(request: &Request) -> String {
    let path = &request.path;
    if request.path_params.is_empty() {
        format!(r#""{path}""#)
    } else {
        format!(r#"format!("{path}")"#)
    }
}

fn path_param_assignments(request: &Request) -> String {
    let mut out = String::new();
    for param in &request.path_params {
        let name = &param.name;
        let _ = writeln!(out, r#"let {name} = &self.{name};"#);
    }
    out
}

fn write_build(request: &Request) -> String {
    let method = match request.method {
        HttpMethod::Get => "Get",
        HttpMethod::Post => "Post",
        HttpMethod::Delete => "Delete",
    };
    let params = match (request.params, request.method) {
        (None, _) => "",
        (Some(_), HttpMethod::Get) => ".query(&self.inner)",
        (Some(_), HttpMethod::Post | HttpMethod::Delete) => ".form(&self.inner)",
    };
    let assignments = path_param_assignments(request);
    let path = path_expression(request);
    formatdoc!(
        r#"
        fn build(&self) -> RequestBuilder {{
            {assignments}RequestBuilder::new(StripeMethod::{method}, {path}){params}
        }}
        "#
    )
}

fn write_paginate(request: &Request, kind: PageKind, output: &str) -> String {
    let constructor = match kind {
        PageKind::List => "new_list",
        PageKind::Search => "new_search_list",
    };
    let assignments = path_param_assignments(request);
    let path = path_expression(request);
    formatdoc!(
        r#"
        pub fn paginate(&self) -> stripe_client_core::ListPaginator<{output}> {{
            {assignments}
            stripe_client_core::ListPaginator::{constructor}({path}, &self.inner)
        }}
        "#
    )
}
