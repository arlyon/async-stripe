use std::path::PathBuf;

use anyhow::ensure;

use super::{FilePrinter, Printer};
use crate::component_catalog::ComponentId;
use crate::output::GeneratedWorkspace;
use crate::place::item_layout::SourceFile;
use crate::stripe_api::ItemId;

/// Write every item and request. The order here is the order of declarations
/// within each file.
pub(crate) fn write_items(
    printer: Printer<'_>,
    output: &mut GeneratedWorkspace,
) -> anyhow::Result<()> {
    let rust = &printer.definitions.rust;
    let mut writer = FileWriter::new(printer, output);
    for (&id, component) in &rust.components {
        writer.write_model(id, component.model)?;
        if let Some(id_type) = component.id_type {
            writer.write_item(id_type)?;
        }
        writer.write_requests(id)?;
        for &merged in &component.merged {
            writer.write_item(merged)?;
        }
    }
    for overridden in rust.overrides() {
        writer.write_item(overridden)?;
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
}

impl<'a> FileWriter<'a> {
    fn new(printer: Printer<'a>, output: &'a mut GeneratedWorkspace) -> Self {
        Self { printer, output, items_written: 0 }
    }

    fn write_item(&mut self, item: ItemId) -> anyhow::Result<()> {
        self.items_written += 1;
        let file = self.printer.layout.item(item).file;
        let path = self.path(file);
        let printer = FilePrinter { printer: self.printer, file };
        let mut text = String::new();
        printer.write_item(item, &mut text);
        self.output.append(&path, text)?;
        for nested in self.printer.definitions.rust.nested(item) {
            self.write_item(nested)?;
        }
        Ok(())
    }

    fn write_model(&mut self, component: ComponentId, model: ItemId) -> anyhow::Result<()> {
        self.write_item(model)?;
        let file = self.printer.layout.item(model).file;
        let path = self.path(file);
        let mut text = String::new();
        FilePrinter { printer: self.printer, file }.write_object_impl(component, model, &mut text);
        self.output.append(path, text)
    }

    fn write_requests(&mut self, component: ComponentId) -> anyhow::Result<()> {
        let rust = &self.printer.definitions.rust;
        let requests = &rust.component(component).requests;
        if requests.is_empty() {
            return Ok(());
        }
        let file = SourceFile::ComponentRequests(component);
        let path = self.path(file);
        self.output.append(&path, "use stripe_client_core::{StripeClient, StripeBlockingClient, StripeRequest, RequestBuilder, StripeMethod};\n\n")?;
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

    fn path(&self, file: SourceFile) -> PathBuf {
        self.printer.layout.file(file).path(self.printer.config)
    }
}
