use std::fmt::Write;
use std::path::Path;

use indoc::writedoc;

use super::{FilePrinter, Printer, write_derives, write_redacted_debug_impl};
use crate::analyze::Traits;
use crate::crates::Crate;
use crate::item_layout::SourceFile;
use crate::output::GeneratedWorkspace;
use crate::print::utils::write_doc_comment;
use crate::types::RustIdent;

pub(crate) fn write_webhooks(
    printer: Printer<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let file = FilePrinter { printer, file: SourceFile::Webhooks };
    let mut out = String::new();
    let mut enum_body = String::new();
    let mut match_inner = String::new();
    let mut match_inner_serde = String::new();
    for event in &printer.model.api.events {
        let event_type = &event.event_type;
        let ident = RustIdent::create(event_type);
        // The webhook crate does not always depend on the crates containing payloads.
        let gate = event
            .payload
            .item()
            .and_then(|item| printer.layout.file_crate(printer.layout.item(item).file))
            .filter(|krate| *krate != Crate::SHARED)
            .map(|krate| format!("#[cfg(feature = \"{}\")]\n", krate.crate_name(printer.config)))
            .unwrap_or_default();

        let docs = write_doc_comment(&event.docs, 1);
        let payload = file.typ(&event.payload);
        let _ = writeln!(enum_body, "{docs}{gate}{ident}(Box<{payload}>),");
        for out in [&mut match_inner, &mut match_inner_serde] {
            let _ = writeln!(
                out,
                r#"{gate}if typ == "{event_type}" {{ return parse_and_box(data).map(Self::{ident}); }}"#
            );
        }
    }
    let _ = writedoc! {enum_body, r#"
    #[cfg_attr(
        any(feature = "deserialize", feature = "serialize"),
        serde(with = "stripe_types::with_serde_json")
    )]
    Unknown(miniserde::json::Value),
    "#};

    write_derives(Traits { copy: false, eq: false }, true, &mut out);
    let _ = writedoc! {out, r#"
    #[cfg_attr(feature = "serialize", derive(serde::Serialize))]
    #[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
    #[cfg_attr(any(feature = "serialize", feature = "deserialize"), serde(untagged))]
    #[non_exhaustive]
    /// The event data for a webhook event.
    pub enum EventObject {{
        {enum_body}
    }}
    "#};
    write_redacted_debug_impl(&mut out, "EventObject");

    let _ = writedoc! {out, r#"
    impl EventObject {{
        #[inline(never)]
        pub(crate) fn from_raw_data(typ: &str, data: miniserde::json::Value) -> Option<Self> {{
            use stripe_types::miniserde_helpers::FromValueOpt;

            // Keep parsing temporaries out of the dispatcher frame. Inlining this
            // helper accumulates large stack slots across branches in debug builds.
            #[inline(never)]
            fn parse_and_box<T: FromValueOpt>(data: miniserde::json::Value) -> Option<Box<T>> {{
                FromValueOpt::from_value(data).map(Box::new)
            }}

            {match_inner}

            Some(Self::Unknown(data))
        }}

        #[cfg(feature = "deserialize")]
        #[inline(never)]
        pub(crate) fn from_json_value(typ: &str, data: serde_json::Value) -> Result<Self, String> {{
            // Keep parsing temporaries out of the dispatcher frame. Inlining this
            // helper accumulates large stack slots across branches in debug builds.
            #[inline(never)]
            fn parse_and_box<T: serde::de::DeserializeOwned>(data: serde_json::Value) -> Result<Box<T>, String> {{
                use serde::de::IntoDeserializer;
                let deserializer = data.into_deserializer();
                #[cfg(feature = "detailed-errors")]
                {{
                serde_path_to_error::deserialize(deserializer).map(Box::new).map_err(|e| e.to_string())
                }}
                #[cfg(not(feature = "detailed-errors"))]
                {{
                T::deserialize(deserializer).map(Box::new).map_err(|e| e.to_string())
                }}
            }}

            {match_inner_serde}

            // Unknown event type - error instead of silently accepting
            Err(format!("unknown event type '{{typ}}'"))
        }}
    }}
    "#};

    output.append(Path::new("async-stripe-webhook").join("mod.rs"), out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::test_spec::*;

    #[test]
    fn payloads_outside_the_shared_crate_are_feature_gated() {
        let output = TestSpec::new()
            .component("charge", "core", json!({ "id": id() }))
            .component("event", "core", json!({ "id": id() }))
            .event("charge.made", reference("charge"))
            .event("event.made", reference("event"))
            .codegen()
            .render_workspace()
            .unwrap();
        let file = output.contents("async-stripe-webhook/mod.rs").unwrap();
        let file = std::str::from_utf8(file).unwrap();
        let gate = "#[cfg(feature = \"async-stripe-core\")]\n";
        assert!(file.contains(&format!("{gate}ChargeMade(Box<stripe_core::Charge>)")));
        assert!(file.contains(&format!("{gate}if typ == \"charge.made\"")));
        assert!(file.contains("EventMade(Box<stripe_shared::Event>)"));
        assert_eq!(file.matches("feature = \"async-stripe-").count(), 3);
    }
}
