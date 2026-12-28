use std::fmt::Write as _;
use std::path::PathBuf;

use anyhow::Context;
use indoc::formatdoc;
use petgraph::prelude::DiGraphMap;
use tracing::info;

use crate::api::Api;
use crate::bindings::Bindings;
use crate::crate_table::generate_crate_table;
use crate::crates::{Crate, CrateConfig};
use crate::output::GeneratedWorkspace;
use crate::place::crate_dependencies::{crate_dependencies, validate_crate_dependencies};
use crate::place::crate_inference::CrateInferenceWarning;
use crate::place::item_layout::ItemLayout;
use crate::print::cargo_toml::gen_crate_toml;
use crate::print::utils::write_top_level_doc_comment;
use crate::print::{Printer, write_items, write_webhooks};
use crate::spec::Spec;
use crate::url_finder::UrlFinder;

pub struct CodeGen {
    pub(crate) config: CrateConfig,
    pub(crate) bindings: Bindings,
    pub(crate) layout: ItemLayout,
    pub(crate) crate_dependencies: DiGraphMap<Crate, ()>,
    api_version: String,
    version: String,
    crate_inference_warnings: Vec<CrateInferenceWarning>,
}

impl CodeGen {
    pub fn new(
        spec: Spec,
        url_finder: UrlFinder,
        version: String,
        config: CrateConfig,
    ) -> anyhow::Result<Self> {
        let bindings = Bindings::build(&spec, &url_finder)?;
        info!("Finished deciding on types");

        // A component with no inferable crate is auto-assigned with a warning
        // rather than an error, so the scheduled spec-update job still produces
        // a reviewable change; it reports these through `--emit-warnings`.
        let reference_graph = bindings.component_reference_graph();
        let (request_crates, crate_inference_warnings) =
            bindings.infer_request_crates(&reference_graph, &config)?;
        let component_layout = bindings.place_components(request_crates, &reference_graph);
        let layout = ItemLayout::new(&bindings, component_layout, &config)?;

        let crate_dependencies = crate_dependencies(&bindings, &layout, &config)?;
        validate_crate_dependencies(&crate_dependencies, &config)?;

        Ok(Self {
            config,
            bindings,
            layout,
            crate_dependencies,
            api_version: spec.version().to_owned(),
            version,
            crate_inference_warnings,
        })
    }

    pub fn crate_config(&self) -> &CrateConfig {
        &self.config
    }

    pub fn api(&self) -> &Api {
        &self.bindings.api
    }

    pub fn crate_inference_warnings(&self) -> &[CrateInferenceWarning] {
        &self.crate_inference_warnings
    }

    pub(crate) fn printer(&self) -> Printer<'_> {
        Printer { bindings: &self.bindings, layout: &self.layout, config: &self.config }
    }

    fn write_api_version_file(&self, output: &mut GeneratedWorkspace) -> anyhow::Result<()> {
        let config = &self.config;
        let base_path = Crate::SHARED.get_path(config);
        let mut mod_rs_contents = String::new();
        let mod_rs_path = base_path.join("mod.rs");

        // Write the current API version
        let version_file_content = format!(
            "pub const VERSION: crate::ApiVersion = crate::ApiVersion::V{};",
            self.api_version.replace(['-', '.'], "_")
        );
        output.write(base_path.join("version.rs"), version_file_content)?;
        let _ = writeln!(mod_rs_contents, "pub mod version;");

        output.append(mod_rs_path, mod_rs_contents)
    }

    pub fn render_workspace(&self) -> anyhow::Result<GeneratedWorkspace> {
        let printer = self.printer();
        let mut output = GeneratedWorkspace::default();
        self.write_crate_base(&mut output)?;
        write_items(printer, &mut output)?;
        self.write_api_version_file(&mut output)?;
        write_webhooks(printer, &mut output).context("Could not write webhook generated code")?;
        output.write("crate_info.md", generate_crate_table(printer))?;
        self.write_object_checks(&mut output)?;
        Ok(output)
    }

    fn write_crate_base(&self, output: &mut GeneratedWorkspace) -> anyhow::Result<()> {
        let config = &self.config;
        for krate in config.all() {
            let mut dependencies = self.crate_dependencies.neighbors(krate).collect::<Vec<_>>();
            dependencies.sort_by_key(|c| c.base_name(config));
            let base_path = PathBuf::from(krate.generated_out_path(config));
            let request_features = self
                .bindings
                .api
                .components
                .keys()
                .copied()
                .filter(|&component| {
                    self.bindings.api.has_requests(component)
                        && self.layout.component(component).request_crate() == krate
                })
                .map(|component| self.bindings.names.module(component))
                .collect();

            let toml = gen_crate_toml(krate, dependencies, request_features, &self.version, config);
            output.write(base_path.join("Cargo.toml"), toml)?;

            let lib_name = krate.lib_name(config);
            let doc_comment = write_top_level_doc_comment(config.doc_comment(krate));

            // We set up some things in the base `mod.rs` file:
            // 1. Without this recursion limit increase, `cargo doc` fails
            // 2. The `extern` allows generated code to use absolute paths starting with the crate name instead of `crate`
            // 3. Allow some warnings that are not currently fixed, but could be.
            let mod_rs = formatdoc! {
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
            };

            let mod_path = base_path.join("src/mod.rs");
            output.write(&mod_path, mod_rs)?;

            // NB: a hack to avoid the insanely long lines generated because of _very_ long
            // type names causing `rustfmt` errors (https://github.com/rust-lang/rustfmt/issues/5315)
        }
        Ok(())
    }

    /// Write tests that every tagged component can be deserialized.
    fn write_object_checks(&self, output: &mut GeneratedWorkspace) -> anyhow::Result<()> {
        let mut checks = String::new();
        for &component in self.bindings.api.components.keys() {
            if self.bindings.api.object_tag(component).is_none() {
                continue;
            }
            let name = self.bindings.api.component_name(component);
            // The crate with the component's requests always exports its model,
            // even when the types are written to the shared crate.
            let krate = self.layout.component(component).request_crate();
            let ident = self.bindings.names.component(component);
            let import_path = format!("{}::{ident}", krate.lib_name(&self.config));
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
}
