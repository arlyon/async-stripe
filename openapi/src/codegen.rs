use anyhow::Context;
use petgraph::prelude::DiGraphMap;
use tracing::info;

use crate::crates::{Crate, CrateConfig};
use crate::definitions::Definitions;
use crate::output::GeneratedWorkspace;
use crate::place::crate_dependencies::{crate_dependencies, validate_crate_dependencies};
use crate::place::crate_inference::CrateInferenceWarning;
use crate::place::item_layout::ItemLayout;
use crate::print::{
    Printer, write_crate_table, write_graphs, write_items, write_manifests, write_modules,
    write_object_checks, write_webhooks,
};
use crate::spec::Spec;
use crate::stripe_api::StripeApi;
use crate::url_finder::UrlFinder;

pub struct CodeGen {
    pub(crate) config: CrateConfig,
    pub(crate) definitions: Definitions,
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
        let definitions = Definitions::build(&spec, &url_finder)?;
        info!("Finished deciding on types");

        // A component with no inferable crate is auto-assigned with a warning
        // rather than an error, so the scheduled spec-update job still produces
        // a reviewable change; it reports these through `--emit-warnings`.
        let (request_crates, crate_inference_warnings) =
            definitions.infer_request_crates(&config)?;
        let component_layout = definitions.place_components(request_crates)?;
        let layout = ItemLayout::new(&definitions, component_layout, &config)?;

        let crate_dependencies = crate_dependencies(&definitions, &layout, &config)?;
        validate_crate_dependencies(&crate_dependencies, &config)?;

        Ok(Self {
            config,
            definitions,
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

    pub fn api(&self) -> &StripeApi {
        &self.definitions.api
    }

    pub fn crate_inference_warnings(&self) -> &[CrateInferenceWarning] {
        &self.crate_inference_warnings
    }

    pub fn render_workspace(&self) -> anyhow::Result<GeneratedWorkspace> {
        let printer = self.printer();
        let mut output = GeneratedWorkspace::default();
        write_manifests(printer, &self.crate_dependencies, &self.version, &mut output)?;
        write_modules(printer, &self.api_version, &mut output)?;
        write_items(printer, &mut output)?;
        write_webhooks(printer, &mut output).context("Could not write webhook generated code")?;
        write_crate_table(printer, &mut output)?;
        write_object_checks(printer, &mut output)?;
        Ok(output)
    }

    pub fn render_graphs(&self) -> anyhow::Result<GeneratedWorkspace> {
        let mut output = GeneratedWorkspace::default();
        write_graphs(self.printer(), &self.crate_dependencies, &mut output)?;
        Ok(output)
    }

    fn printer(&self) -> Printer<'_> {
        Printer { definitions: &self.definitions, layout: &self.layout, config: &self.config }
    }
}
