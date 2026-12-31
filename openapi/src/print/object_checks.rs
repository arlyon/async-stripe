use std::fmt::Write;

use indoc::formatdoc;

use super::Printer;
use crate::output::GeneratedWorkspace;

/// Write tests that every tagged component can be deserialized.
pub(crate) fn write_object_checks(
    Printer { definitions, layout, config }: Printer<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let mut checks = String::new();
    for &component in definitions.api.components.keys() {
        if definitions.api.object_tag(component).is_none() {
            continue;
        }
        let name = definitions.api.component_name(component);
        // The crate with the component's requests always exports its model,
        // even when the types are written to the shared crate.
        let krate = layout.component(component).request_crate();
        let ident = definitions.names.component(component);
        let import_path = format!("{}::{ident}", krate.lib_name(config));
        let _ = writeln!(checks, r#"check_object::<{import_path}>(resources, "{name}");"#);
    }
    let content = formatdoc! {
        r#"
        use crate::deserialization_fixture::check_object;

        pub fn check_fixtures(resources: &serde_json::Value) {{
            {checks}
        }}
        "#
    };

    output.write("tests/mod.rs", content)
}
