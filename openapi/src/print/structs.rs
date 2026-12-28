use std::fmt::Write;

use indoc::{formatdoc, writedoc};

use super::{FilePrinter, scalar_path, write_derives, write_redacted_debug_impl};
use crate::analyze::{Traits, Usage};
use crate::api::{Field, ItemId, Scalar, Type};
use crate::names::field_ident;
use crate::print::utils::{SerdeDeriveState, ShouldDerive, write_default_impl, write_doc_comment};
use crate::types::RustIdent;

/// How to write a struct, apart from its fields.
#[derive(Copy, Clone)]
pub(super) struct StructStyle<'a> {
    pub name: &'a RustIdent,
    pub usage: Usage,
    pub traits: Traits,
    /// Whether the struct itself can be named by users.
    pub public: bool,
    pub public_fields: bool,
    pub object_tag: Option<&'a str>,
}

impl FilePrinter<'_> {
    pub(super) fn write_struct_item(
        &self,
        item: ItemId,
        fields: &[Field],
        object_tag: Option<&str>,
        out: &mut String,
    ) {
        let usage = self.model.analysis.usage(item);
        // The parameters of a request are set through its builder.
        let public = !self.is_request_params(item);
        let style = StructStyle {
            name: self.item_name(item),
            usage,
            traits: self.model.analysis.item_traits(item),
            public,
            public_fields: public,
            object_tag,
        };
        self.write_struct(fields, style, out);
        if usage.sent {
            self.write_constructor(fields, style, out);
        }
    }

    pub(super) fn write_struct(&self, fields: &[Field], style: StructStyle<'_>, out: &mut String) {
        let StructStyle { name, usage, traits, public, object_tag, .. } = style;
        let mut serde_derive = SerdeDeriveState::default();
        if usage.received {
            serde_derive.deserialize(ShouldDerive::Gated);
        }
        if usage.sent {
            assert!(object_tag.is_none(), "unexpected object marker in parameter type");
            serde_derive.serialize(ShouldDerive::Always);
        } else if object_tag.is_none() {
            // Otherwise we can just use the proc macro if there is no object sentinel field
            serde_derive.serialize(ShouldDerive::Gated);
        }

        let mut fields_str = String::with_capacity(64);
        for field in fields {
            self.write_field(field, style, serde_derive, &mut fields_str);
        }

        write_derives(traits, true, out);
        serde_derive.write_derives(out);
        let vis = visibility(public);
        let _ = writedoc!(
            out,
            r"
        {vis} struct {name} {{
        {fields_str}
        }}
    "
        );
        write_redacted_debug_impl(out, name);
        if usage.received {
            self.write_struct_deserialize(name, fields, out)
        }
        if let Some(object_tag) = object_tag {
            write_tagged_serialize(name, fields, object_tag, out);
        }
    }

    fn write_field(
        &self,
        field: &Field,
        style: StructStyle<'_>,
        serde_derive: SerdeDeriveState,
        out: &mut String,
    ) {
        // `AlwaysTrue` only distinguishes types when deserializing, so there is
        // no reason to make it public.
        let is_marker = !field.is_optional() && field.typ == Type::Scalar(Scalar::AlwaysTrue);
        let public = style.public_fields && !is_marker;
        // We skip writing the doc comment for private fields because we'll write them
        // later on the corresponding builder method.
        if public && let Some(docs) = &field.docs {
            let _ = writeln!(out, "{}", write_doc_comment(docs, 1).trim_end());
        }
        let ident = field_ident(&field.wire_name);
        if ident != field.wire_name {
            serde_derive.maybe_write_rename(out, &field.wire_name);
        }

        let optional = field.is_optional();
        if !field.required && style.usage.sent {
            serde_derive.maybe_write_tag(out, r#"skip_serializing_if = "Option::is_none""#);
        }
        if *field.typ.non_null() == Type::Scalar(Scalar::Json) {
            let with = json_serde_module(field);
            let default = if optional { "default, " } else { "" };
            serde_derive.maybe_write_tag(out, format!(r#"{default}with = "stripe_types::{with}""#));
        }
        if is_marker {
            let _ = writeln!(out, "#[allow(dead_code)]");
        }
        let _ = writeln!(out, "{} {ident}: {},", visibility(public), self.field_type(field));
    }

    fn write_constructor(&self, fields: &[Field], style: StructStyle<'_>, out: &mut String) {
        let name = style.name;
        let mut params = String::new();
        let mut values = String::new();
        for field in fields {
            let ident = field_ident(&field.wire_name);
            if field.required {
                let _ = write!(params, "{ident}: impl Into<{}>,", self.field_type(field));
                let _ = write!(values, "{ident}: {ident}.into(),");
            } else {
                // `Default::default()` would also work here, but nice to
                // generate less code and maybe make things easier for the compiler since all
                // of these types are `Option`.
                let _ = write!(values, "{ident}: None,");
            }
        }

        let vis = visibility(style.public);
        let constructor = formatdoc! {
            r"
                {vis} fn new({params}) -> Self {{
                    Self {{
                        {values}
                    }}
                }}
                "
        };
        let _ = writedoc!(
            out,
            r"
            impl {name} {{
                {constructor}
            }}
                "
        );

        // Implement `Default` for public types with no required parameters
        if style.public && params.is_empty() {
            write_default_impl(name, out);
        }
    }
}

fn visibility(public: bool) -> &'static str {
    if public { "pub" } else { "" }
}

/// The module of `stripe_types` that converts an arbitrary JSON field.
fn json_serde_module(field: &Field) -> &'static str {
    if field.is_optional() { "with_serde_json_opt" } else { "with_serde_json" }
}

fn write_tagged_serialize(name: &str, fields: &[Field], object_tag: &str, out: &mut String) {
    let field_count = fields.len() + 1;
    let mut fields_inner = String::new();
    for field in fields {
        let wire_name = &field.wire_name;
        let ident = field_ident(&field.wire_name);
        let value = if *field.typ.non_null() == Type::Scalar(Scalar::Json) {
            // `Value` only implements the `miniserde` traits.
            let with = json_serde_module(field);
            let typ = scalar_path(Scalar::Json);
            let typ = if field.is_optional() { format!("Option<{typ}>") } else { typ.to_owned() };
            formatdoc! {r#"
                &{{
                    struct Json<'a>(&'a {typ});
                    impl serde::Serialize for Json<'_> {{
                        fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {{
                            stripe_types::{with}::serialize(self.0, s)
                        }}
                    }}
                    Json(&self.{ident})
                }}"#}
        } else {
            format!("&self.{ident}")
        };
        let _ = writeln!(fields_inner, r#"s.serialize_field("{wire_name}", {value})?;"#);
    }

    let _ = writedoc!(
        out,
        r#"
        #[cfg(feature = "serialize")]
        impl serde::Serialize for {name} {{
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {{
                use serde::ser::SerializeStruct;
                let mut s = s.serialize_struct("{name}", {field_count})?;
                {fields_inner}
                s.serialize_field("object", "{object_tag}")?;
                s.end()
            }}
        }}
        "#
    );
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::test_spec::*;

    #[test]
    fn json_fields_of_components_are_converted_to_serialize_them() {
        let output = TestSpec::new()
            .component("charge", "core", json!({ "id": id(), "data": { "type": "object" } }))
            .request("charge", "get", "list", "/v1/charges", json!({}), reference("charge"))
            .codegen()
            .render_workspace()
            .unwrap();
        let file = output.contents("crates/async-stripe-core/src/charge/types.rs").unwrap();
        let file = std::str::from_utf8(file).unwrap();
        assert!(file.contains("stripe_types::with_serde_json::serialize(self.0, s)"));
    }
}
