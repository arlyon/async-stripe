use std::collections::HashMap;
use std::path::PathBuf;

use anyhow::ensure;
use indoc::formatdoc;

use super::{FilePrinter, Printer};
use crate::api::ItemId;
use crate::component_catalog::ComponentId;
use crate::crates::Crate;
use crate::output::GeneratedWorkspace;
use crate::place::item_layout::SourceFile;

/// Write every item and request. The order here is the order of declarations
/// within each file.
pub(crate) fn write_items(
    printer: Printer<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let rust = &printer.bindings.rust;
    let mut writer = FileWriter::new(printer, output);
    for (&id, component) in &rust.components {
        writer.write_model(id, component.model)?;
        if let Some(id_type) = component.id_type {
            writer.write_item(id_type)?;
        }
        writer.write_requests(id)?;
        writer.write_reexport(id)?;
        for merged in &component.merged {
            writer.write_item(merged.item)?;
        }
    }
    for overridden in &rust.overrides {
        writer.write_item(overridden.item)?;
    }
    for item in rust.events.iter().filter_map(|event| rust.nested_in_type(&event.payload)) {
        writer.write_item(item)?;
    }
    let placed = printer.layout.iter().count();
    ensure!(writer.items_written == placed, "wrote {} of {placed} items", writer.items_written);
    Ok(())
}

struct FileWriter<'a> {
    printer: Printer<'a>,
    output: &'a mut GeneratedWorkspace,
    items_written: usize,
    files: HashMap<PathBuf, SourceFile>,
    /// Components own modules through their types file, since types and
    /// requests can share a module.
    modules: HashMap<(Crate, String), SourceFile>,
}

impl<'a> FileWriter<'a> {
    fn new(printer: Printer<'a>, output: &'a mut GeneratedWorkspace) -> Self {
        Self { printer, output, items_written: 0, files: HashMap::new(), modules: HashMap::new() }
    }

    fn write_item(&mut self, item: ItemId) -> anyhow::Result<()> {
        self.items_written += 1;
        let file = self.printer.layout.item(item).file;
        let path = self.open_file(file)?;
        let printer = FilePrinter { printer: self.printer, file };
        let mut text = String::new();
        printer.write_item(item, &mut text);
        self.output.append(&path, text)?;
        for nested in self.printer.bindings.rust.nested(item) {
            self.write_item(nested)?;
        }
        Ok(())
    }

    fn write_model(&mut self, component: ComponentId, model: ItemId) -> anyhow::Result<()> {
        self.write_item(model)?;
        let file = self.printer.layout.item(model).file;
        let path = self.open_file(file)?;
        let mut text = String::new();
        FilePrinter { printer: self.printer, file }.write_object_impl(component, model, &mut text);
        self.output.append(path, text)
    }

    fn write_requests(&mut self, component: ComponentId) -> anyhow::Result<()> {
        let rust = &self.printer.bindings.rust;
        let requests = &rust.component(component).requests;
        if requests.is_empty() {
            return Ok(());
        }
        let file = SourceFile::ComponentRequests(component);
        let path = self.open_file(file)?;
        for request in requests {
            if let Some(params) = request.params {
                self.write_item(params)?;
            }
            let mut text = String::new();
            FilePrinter { printer: self.printer, file }.write_request(request, &mut text);
            self.output.append(&path, text)?;
            if let Some(item) = rust.nested_in_type(&request.returned) {
                self.write_item(item)?;
            }
        }
        self.output.append(path, "\n")
    }

    /// Keep a component's types available beside its requests when they are
    /// written to another crate.
    fn write_reexport(&mut self, component: ComponentId) -> anyhow::Result<()> {
        let Printer { bindings, layout, config } = self.printer;
        let placement = layout.component(component);
        if placement.types_split_from_requests() {
            let module = bindings.names.module(component);
            self.output.append(
                placement.request_crate().get_path_to_mod(config),
                format!("pub use {}::{module}::*;", placement.types_crate().lib_name(config)),
            )?;
        }
        Ok(())
    }

    /// The path of `file`. The first time it is used, this also declares its
    /// modules and writes its header.
    fn open_file(&mut self, file: SourceFile) -> anyhow::Result<PathBuf> {
        let Printer { bindings, layout, config } = self.printer;
        let Some(krate) = layout.file_crate(file) else {
            return Ok(PathBuf::from("async-stripe-webhook/mod.rs"));
        };
        let (module, owner) = match file {
            SourceFile::ComponentTypes(component) | SourceFile::ComponentRequests(component) => {
                (bindings.names.module(component), SourceFile::ComponentTypes(component))
            }
            SourceFile::SharedOverride(item) => {
                let overridden = bindings.rust.overrides.iter().find(|other| other.item == item);
                (overridden.expect("item has no override").module.to_owned(), file)
            }
            SourceFile::Webhooks => unreachable!("webhooks have no generated crate"),
        };
        let crate_dir = krate.get_path(config);
        let single_file = crate_dir.join(format!("{module}.rs"));
        let folder = crate_dir.join(&module);
        let path = match file {
            SourceFile::ComponentRequests(_) => folder.join("requests.rs"),
            SourceFile::ComponentTypes(component) if self.types_beside_requests(component) => {
                folder.join("types.rs")
            }
            _ => single_file,
        };
        if let Some(previous) = self.files.insert(path.clone(), file) {
            ensure!(previous == file, "{previous:?} and {file:?} both use {}", path.display());
            return Ok(path);
        }
        if let Some(previous) = self.modules.insert((krate, module.clone()), owner) {
            ensure!(
                previous == owner,
                "{previous:?} and {owner:?} both use module {}::{module}",
                krate.lib_name(config)
            );
        }

        let crate_mod = krate.get_path_to_mod(config);
        let folder_mod = folder.join("mod.rs");
        match file {
            SourceFile::ComponentTypes(component) if self.types_beside_requests(component) => {
                self.output.append(folder_mod, "pub(crate) mod types;")?;
                self.output.append(crate_mod, format!("pub use {module}::types::*;"))?;
            }
            SourceFile::ComponentTypes(_) => {
                self.output.append(
                    crate_mod,
                    format!(
                        "#[doc(hidden)]\npub mod {module};#[doc(inline)]\npub use {module}::*;"
                    ),
                )?;
            }
            SourceFile::ComponentRequests(_) => {
                self.output.append(crate_mod, format!("pub mod {module};"))?;
                self.output.append(
                    folder_mod,
                    formatdoc! {
                        r#"
                    #[cfg(feature = "{module}")]
                    mod requests;
                    #[cfg(feature = "{module}")]
                    pub use requests::*;
                    "#
                    },
                )?;
                self.output.append(&path, "use stripe_client_core::{StripeClient, StripeBlockingClient, StripeRequest, RequestBuilder, StripeMethod};\n\n")?;
            }
            SourceFile::SharedOverride(item) => {
                let ident = bindings.names.item(item);
                self.output
                    .append(crate_mod, format!("pub mod {module}; pub use {module}::{ident};"))?;
            }
            SourceFile::Webhooks => {}
        }
        Ok(path)
    }

    /// Whether a component's types share a folder with its requests.
    fn types_beside_requests(&self, component: ComponentId) -> bool {
        !self.printer.bindings.rust.component(component).requests.is_empty()
            && !self.printer.layout.component(component).types_split_from_requests()
    }
}
