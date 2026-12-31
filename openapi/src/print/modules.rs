use std::collections::BTreeMap;
use std::fmt::Write;

use indoc::{formatdoc, writedoc};

use super::Printer;
use super::utils::write_top_level_doc_comment;
use crate::crates::{Crate, CrateConfig};
use crate::output::GeneratedWorkspace;
use crate::place::item_layout::SourceFile;

/// Write the root of every crate and the `mod.rs` of every folder, which declare
/// the files that items are written to and export what is in them.
pub(crate) fn write_modules(
    printer: Printer<'_>,
    api_version: &str,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let Printer { definitions, layout, config } = printer;
    let mut roots =
        config.all().map(|krate| (krate, crate_header(krate, config))).collect::<BTreeMap<_, _>>();
    let mut write_root = |krate, text: &str| {
        roots.get_mut(&krate).expect("crate is configured").push_str(text);
    };

    for (&id, component) in &definitions.rust.components {
        let module = definitions.names.module(id);
        let placement = layout.component(id);
        let (types_crate, request_crate) = (placement.types_crate(), placement.request_crate());
        let mut folder = String::new();
        if layout.file(SourceFile::ComponentTypes(id)).module.len() > 1 {
            folder.push_str("pub(crate) mod types;");
            write_root(types_crate, &format!("pub use {module}::types::*;"));
        } else {
            write_root(
                types_crate,
                &format!("#[doc(hidden)]\npub mod {module};#[doc(inline)]\npub use {module}::*;"),
            );
        }
        if !component.requests.is_empty() {
            write_root(request_crate, &format!("pub mod {module};"));
            let _ = writedoc! {folder, r#"
                #[cfg(feature = "{module}")]
                mod requests;
                #[cfg(feature = "{module}")]
                pub use requests::*;
            "#};
            output.write(request_crate.get_path(config).join(&module).join("mod.rs"), folder)?;
        }
        // Keep the types available from the crate that the component belongs to.
        if placement.types_split_from_requests() {
            let types_crate = types_crate.lib_name(config);
            write_root(request_crate, &format!("pub use {types_crate}::{module}::*;"));
        }
    }
    for item in definitions.rust.overrides() {
        let module = &layout.file(SourceFile::SharedOverride(item)).module[0];
        let ident = definitions.names.item(item);
        write_root(Crate::SHARED, &format!("pub mod {module}; pub use {module}::{ident};"));
    }

    write_root(Crate::SHARED, "pub mod version;");
    let version = api_version.replace(['-', '.'], "_");
    output.write(
        Crate::SHARED.get_path(config).join("version.rs"),
        format!("pub const VERSION: crate::ApiVersion = crate::ApiVersion::V{version};"),
    )?;

    for (krate, root) in roots {
        output.write(krate.get_path_to_mod(config), root)?;
    }
    Ok(())
}

fn crate_header(krate: Crate, config: &CrateConfig) -> String {
    let lib_name = krate.lib_name(config);
    let doc_comment = write_top_level_doc_comment(config.doc_comment(krate));
    // 1. Without this recursion limit increase, `cargo doc` fails
    // 2. The `extern` allows generated code to use absolute paths starting with the crate name instead of `crate`
    // 3. Allow some warnings that are not currently fixed, but could be.
    formatdoc! {
        r#"
        #![recursion_limit = "256"]
        #![deny(clippy::large_stack_frames)]
        #![allow(clippy::large_enum_variant)]
        #![allow(rustdoc::broken_intra_doc_links)]
        #![allow(rustdoc::invalid_html_tags)]
        #![allow(non_camel_case_types)]

        {doc_comment}
        extern crate self as {lib_name};

        miniserde::make_place!(Place);
        "#
    }
}
