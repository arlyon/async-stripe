use std::fmt::Write as _;

use indoc::writedoc;

use super::{FilePrinter, write_derives, write_redacted_debug_impl};
use crate::api::{ComponentUnion, ItemId, Type, Variant};
use crate::names::{literal_ident, payload_ident};
use crate::print::utils::{SerdeDeriveState, ShouldDerive};

impl FilePrinter<'_> {
    pub(super) fn write_union(&self, item: ItemId, variants: &[Variant], out: &mut String) {
        let sent = self.model.analysis.usage(item).sent;
        match self.model.api.component_union(variants) {
            Some(union) if !sent => self.write_component_union(item, &union, out),
            None if sent => self.write_untagged_union(item, variants, out),
            // `check_unions` rejects these before anything is written.
            _ => unreachable!("unsupported union: {}", self.item_name(item)),
        }
    }

    /// Fallback case if no more specific structure inferred
    fn write_untagged_union(&self, item: ItemId, variants: &[Variant], out: &mut String) {
        let mut serde_derive = SerdeDeriveState::default();
        serde_derive.serialize(ShouldDerive::Always);

        let enum_name = self.item_name(item);

        // `untagged` variants have to come last
        let mut literals = String::with_capacity(64);
        let mut payloads = String::with_capacity(64);
        for variant in variants {
            match variant {
                Variant::Literal(value) => {
                    let ident = literal_ident(value);
                    if serde_snake_case(&ident) != *value {
                        let _ = writeln!(literals, "#[serde(rename = {value:?})]");
                    }
                    let _ = writeln!(literals, "{ident},");
                }
                Variant::Payload { label, typ } => {
                    let variant = payload_ident(label.as_deref(), typ);
                    let _ = writeln!(
                        payloads,
                        "#[serde(untagged)]\n{variant}({}),",
                        self.stored_type(typ)
                    );
                }
            }
        }
        write_derives(self.model.analysis.item_traits(item), true, out);
        serde_derive.write_derives(out);
        let _ = writedoc!(
            out,
            r#"
            #[serde(rename_all = "snake_case")]
            pub enum {enum_name} {{
            {literals}{payloads}
            }}
        "#
        );
        write_redacted_debug_impl(out, enum_name);
    }

    fn write_component_union(&self, item: ItemId, union: &ComponentUnion, out: &mut String) {
        let mut serde_derive = SerdeDeriveState::default();
        serde_derive.serialize(ShouldDerive::Gated).deserialize(ShouldDerive::Gated);

        let enum_name = self.item_name(item);

        // Build the body of the enum definition
        let mut enum_body = String::with_capacity(64);
        let mut write_variant = |component, tag: Option<&String>| {
            if let Some(tag) = tag {
                serde_derive.maybe_write_rename(&mut enum_body, tag);
            }
            let name = self.component_name(component);
            let model = Type::Item(self.model.api.component(component).model);
            let _ = writeln!(enum_body, "{name}({}),", self.stored_type(&model));
        };
        match union {
            ComponentUnion::MaybeDeleted { base, deleted } => {
                write_variant(*base, None);
                write_variant(*deleted, None);
            }
            ComponentUnion::Tagged(members) => {
                members.iter().for_each(|(tag, component)| write_variant(*component, Some(tag)));
            }
        }
        write_derives(self.model.analysis.item_traits(item), true, out);
        serde_derive.write_derives(out);
        match union {
            ComponentUnion::MaybeDeleted { .. } => serde_derive.maybe_write_tag(out, "untagged"),
            ComponentUnion::Tagged(_) => serde_derive.maybe_write_tag(out, r#"tag = "object""#),
        }

        let miniserde_impl = self.component_union_deserialize(enum_name, union);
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

    pub(super) fn write_string_enum(&self, item: ItemId, values: &[String], out: &mut String) {
        let enum_name = self.item_name(item);
        let usage = self.model.analysis.usage(item);
        let variants = values.iter().map(|value| (value, literal_ident(value))).collect::<Vec<_>>();
        // Stripe has its own `unknown` value in some enums
        let clashes = variants.iter().any(|(_, ident)| ident.as_ref() == "Unknown");
        let unknown = if clashes { "_Unknown" } else { "Unknown" };

        let mut enum_def_body = String::with_capacity(128);
        let mut as_str_body = String::with_capacity(32);
        let mut from_str_body = String::with_capacity(32);
        for (value, ident) in &variants {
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
