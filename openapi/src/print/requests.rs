use std::fmt::Write;

use indoc::{formatdoc, writedoc};

use super::FilePrinter;
use super::structs::StructStyle;
use crate::analyze::{Traits, Usage};
use crate::api::{HttpMethod, ItemId};
use crate::item_layout::SourceFile;
use crate::print::utils::{write_default_impl, write_doc_comment};
use crate::rust_api::{RustField, RustRequest, RustType};

impl FilePrinter<'_> {
    /// Whether `item` holds all of the parameters of one request.
    pub(super) fn is_request_params(&self, item: ItemId) -> bool {
        let SourceFile::ComponentRequests(component) = self.file else { return false };
        self.model.rust.requests(component).iter().any(|request| request.params == Some(item))
    }

    pub(super) fn write_request(&self, request: &RustRequest, out: &mut String) {
        let name = &request.name;
        self.write_builder(request, out);

        let output = self.typ(&request.returned);
        // Pages after the first are requested with the same parameters.
        let constructor = match &request.returned {
            RustType::List(_) => Some("new_list"),
            RustType::SearchList(_) => Some("new_search_list"),
            _ => None,
        };
        let paginate = constructor
            .filter(|_| request.params.is_some())
            .map(|constructor| write_paginate(request, constructor, &output))
            .unwrap_or_default();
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
    fn write_builder(&self, request: &RustRequest, out: &mut String) {
        if let Some(docs) = &request.docs {
            let _ = writeln!(out, "{}", write_doc_comment(docs, 1).trim_end());
        }

        let name = &request.name;
        let inner = request.params.map(|params| RustField {
            ident: "inner".to_owned(),
            wire_name: "inner".to_owned(),
            docs: None,
            typ: RustType::Item(params),
            required: true,
        });
        let fields = inner.into_iter().chain(request.path_params.clone()).collect::<Vec<_>>();
        let style = StructStyle {
            name,
            usage: Usage { sent: true, received: false },
            traits: Traits { copy: false, eq: false },
            public: true,
            public_fields: false,
            object_tag: None,
        };
        self.write_struct(&fields, style, out);

        let params = request.params.iter().flat_map(|&params| self.model.rust.fields(params));
        let (required, optional): (Vec<_>, Vec<_>) = params.partition(|field| field.required);

        let mut args = Vec::new();
        let mut values = String::new();
        for param in &request.path_params {
            let ident = &param.ident;
            args.push(format!("{ident}:impl Into<{}>", self.typ(&param.typ)));
            let _ = write!(values, "{ident}: {ident}.into(),");
        }
        let mut inner_values = String::new();
        for field in required {
            let ident = &field.ident;
            args.push(format!("{ident}:impl Into<{}>", self.typ(&field.typ)));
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
            let ident = &field.ident;
            let typ = self.typ(field.typ.non_option());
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
fn path_expression(request: &RustRequest) -> String {
    let path = &request.path;
    if request.path_params.is_empty() {
        format!(r#""{path}""#)
    } else {
        format!(r#"format!("{path}")"#)
    }
}

fn path_param_assignments(request: &RustRequest) -> String {
    let mut out = String::new();
    for param in &request.path_params {
        let name = &param.ident;
        let _ = writeln!(out, r#"let {name} = &self.{name};"#);
    }
    out
}

fn write_build(request: &RustRequest) -> String {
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

fn write_paginate(request: &RustRequest, constructor: &str, output: &str) -> String {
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
