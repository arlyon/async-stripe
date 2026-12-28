use std::fmt::Write as _;

use indoc::writedoc;

use super::miniserde::object_enum_deserialize;
use super::{FilePrinter, write_derives, write_redacted_debug_impl};
use crate::api::ItemId;
use crate::print::utils::{SerdeDeriveState, ShouldDerive};
use crate::rust_api::{ObjectEnum, PayloadVariant, StringVariant};

impl FilePrinter<'_> {
    pub(super) fn write_param_enum(
        &self,
        item: ItemId,
        literals: &[StringVariant],
        payloads: &[PayloadVariant],
        out: &mut String,
    ) {
        let mut serde_derive = SerdeDeriveState::default();
        serde_derive.serialize(ShouldDerive::Always);

        let enum_name = self.item_name(item);

        let mut enum_body = String::with_capacity(64);
        for StringVariant { ident, value } in literals {
            if serde_snake_case(ident) != *value {
                let _ = writeln!(enum_body, "#[serde(rename = {value:?})]");
            }
            let _ = writeln!(enum_body, "{ident},");
        }
        // `untagged` variants have to come last
        for PayloadVariant { ident, typ } in payloads {
            let _ = writeln!(enum_body, "#[serde(untagged)]\n{ident}({}),", self.typ(typ));
        }
        write_derives(self.model.analysis.item_traits(item), true, out);
        serde_derive.write_derives(out);
        let _ = writedoc!(
            out,
            r#"
            #[serde(rename_all = "snake_case")]
            pub enum {enum_name} {{
            {enum_body}
            }}
        "#
        );
        write_redacted_debug_impl(out, enum_name);
    }

    pub(super) fn write_object_enum(&self, item: ItemId, options: &ObjectEnum, out: &mut String) {
        let mut serde_derive = SerdeDeriveState::default();
        serde_derive.serialize(ShouldDerive::Gated).deserialize(ShouldDerive::Gated);

        let enum_name = self.item_name(item);

        // Build the body of the enum definition
        let mut enum_body = String::with_capacity(64);
        let mut write_variant = |variant: &PayloadVariant, tag: Option<&str>| {
            if let Some(tag) = tag {
                serde_derive.maybe_write_rename(&mut enum_body, tag);
            }
            let _ = writeln!(enum_body, "{}({}),", variant.ident, self.typ(&variant.typ));
        };
        match options {
            ObjectEnum::MaybeDeleted { base, deleted } => {
                write_variant(base, None);
                write_variant(deleted, None);
            }
            ObjectEnum::Tagged(variants) => {
                variants.iter().for_each(|(tag, variant)| write_variant(variant, Some(tag)));
            }
        }
        write_derives(self.model.analysis.item_traits(item), true, out);
        serde_derive.write_derives(out);
        match options {
            ObjectEnum::MaybeDeleted { .. } => serde_derive.maybe_write_tag(out, "untagged"),
            ObjectEnum::Tagged(_) => serde_derive.maybe_write_tag(out, r#"tag = "object""#),
        }

        let miniserde_impl = object_enum_deserialize(enum_name, options);
        let _ = writedoc!(
            out,
            r#"
            pub enum {enum_name} {{
            {enum_body}
            }}

            {miniserde_impl}
        "#
        );
        write_redacted_debug_impl(out, enum_name);
    }

    pub(super) fn write_string_enum(
        &self,
        item: ItemId,
        variants: &[StringVariant],
        out: &mut String,
    ) {
        let enum_name = self.item_name(item);
        let usage = self.model.analysis.usage(item);
        // Stripe has its own `unknown` value in some enums
        let clashes = variants.iter().any(|variant| variant.ident.as_ref() == "Unknown");
        let unknown = if clashes { "_Unknown" } else { "Unknown" };

        let mut enum_def_body = String::with_capacity(128);
        let mut as_str_body = String::with_capacity(32);
        let mut from_str_body = String::with_capacity(32);
        for StringVariant { ident, value } in variants {
            let _ = writeln!(enum_def_body, "{ident},");
            let _ = writeln!(as_str_body, r#"{ident} => "{value}","#);
            let _ = writeln!(from_str_body, r#""{value}" => Ok({ident}),"#);
        }
        let _ = writeln!(
            enum_def_body,
            "/// An unrecognized value from Stripe. Should not be used as a request parameter."
        );
        if clashes {
            let _ = writeln!(
                enum_def_body,
                "/// This variant is prefixed with an underscore to avoid conflicts with Stripe's 'Unknown' variant."
            );
        }
        let _ = writeln!(enum_def_body, "{unknown}(String),");
        let _ = writeln!(as_str_body, "{unknown}(v) => v,");
        let _ = writeln!(
            from_str_body,
            r#"v => {{ tracing::warn!("Unknown value '{{}}' for enum '{{}}'", v, "{enum_name}"); Ok({unknown}(v.to_owned())) }}"#
        );

        // NB: we manually implement Debug, Serialize, Deserialize to avoid duplicating
        // the (potentially many) strings in `as_str` and `from_str` used with the default derive.
        // These derived implementations often show up running `llvm-lines`, so easy
        // binary size + compile time win by doing this.
        write_derives(self.model.analysis.item_traits(item), false, out);
        let _ = out.write_str("#[non_exhaustive]");
        let _ = writedoc!(
            out,
            r#"
            pub enum {enum_name} {{
            {enum_def_body}
            }}
            impl {enum_name} {{
                pub fn as_str(&self) -> &str {{
                    use {enum_name}::*;
                    match self {{
            {as_str_body}
                    }}
                }}
            }}
            
            impl std::str::FromStr for {enum_name} {{
                type Err = std::convert::Infallible;
                fn from_str(s: &str) -> Result<Self, Self::Err> {{
                    use {enum_name}::*;
                    match s {{
                {from_str_body}
                    }}
                }}
            }}
            impl std::fmt::Display for {enum_name} {{
                fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {{
                    f.write_str(self.as_str())
                }}
            }}

            #[cfg(not(feature = "redact-generated-debug"))]
            impl std::fmt::Debug for {enum_name} {{
                fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {{
                    f.write_str(self.as_str())
                }}
            }}
            #[cfg(feature = "redact-generated-debug")]
            impl std::fmt::Debug for {enum_name} {{
                fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {{
                    f.debug_struct(stringify!({enum_name})).finish_non_exhaustive()
                }}
            }}
        "#
        );

        if !usage.sent {
            let _ = writeln!(out, r#"#[cfg(feature = "serialize")]"#);
        }
        let _ = writedoc!(
            out,
            r#"
            impl serde::Serialize for {enum_name} {{
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: serde::Serializer {{
                    serializer.serialize_str(self.as_str())
                }}
            }}
            "#
        );

        if usage.received {
            let _ = writedoc!(
                out,
                r#"
            impl miniserde::Deserialize for {enum_name} {{
                fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {{
                    crate::Place::new(out)
                }}
            }}

            impl miniserde::de::Visitor for crate::Place<{enum_name}> {{
                fn string(&mut self, s: &str) -> miniserde::Result<()> {{
                    use std::str::FromStr;
                    self.out = Some({enum_name}::from_str(s).expect("infallible"));
                    Ok(())
                }}
            }}

            stripe_types::impl_from_val_with_from_str!({enum_name});
           "#
            );
        }

        let _ = writedoc!(
            out,
            r#"
            #[cfg(feature = "deserialize")]
            impl<'de> serde::Deserialize<'de> for {enum_name} {{
                fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {{
                    use std::str::FromStr;
                    let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
                    Ok(Self::from_str(&s).expect("infallible"))
                }}
            }}
            "#
        );
    }
}

/// The name `#[serde(rename_all = "snake_case")]` gives to a variant.
fn serde_snake_case(ident: &str) -> String {
    let mut out = String::with_capacity(ident.len());
    for (index, c) in ident.char_indices() {
        if index > 0 && c.is_uppercase() {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::test_spec::*;

    #[test]
    fn strings_in_unions_are_sent_unchanged() {
        let country =
            json!({ "anyOf": [string_enum(&["us_east", "US", "a_1"]), { "type": "integer" }] });
        let output = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .request(
                "charge",
                "post",
                "create",
                "/v1/charges",
                json!({ "country": country }),
                reference("charge"),
            )
            .codegen()
            .render_workspace()
            .unwrap();
        let file = output.contents("crates/async-stripe-core/src/charge/requests.rs").unwrap();
        let file = std::str::from_utf8(file).unwrap();
        assert!(file.contains(
            "\nUsEast,\n#[serde(rename = \"US\")]\nUs,\n#[serde(rename = \"a_1\")]\nA1,"
        ));
    }
}
