//! Writes the finished model as Rust source. Nothing is decided here beyond
//! formatting.

pub mod cargo_toml;
mod enums;
mod files;
mod miniserde;
mod object_trait;
mod requests;
mod structs;
pub mod utils;
mod webhook;

use std::fmt::Write;

pub(crate) use files::write_items;
pub(crate) use webhook::write_webhooks;

use crate::STRIPE_TYPES;
use crate::analyze::Traits;
use crate::api::{Field, IntegerKind, ItemId, ItemKind, MapKey, PageKind, Scalar, Type};
use crate::component_catalog::ComponentId;
use crate::crates::CrateConfig;
use crate::item_layout::{ItemLayout, SourceFile};
use crate::model::Model;
use crate::print::utils::write_doc_comment;
use crate::types::RustIdent;

/// What is being generated, regardless of the file it is written to.
#[derive(Copy, Clone)]
pub struct Printer<'a> {
    pub model: &'a Model,
    pub layout: &'a ItemLayout,
    pub config: &'a CrateConfig,
}

/// Writes code for one file. Types are named relative to it.
#[derive(Copy, Clone)]
struct FilePrinter<'a> {
    printer: Printer<'a>,
    file: SourceFile,
}

impl<'a> std::ops::Deref for FilePrinter<'a> {
    type Target = Printer<'a>;

    fn deref(&self) -> &Self::Target {
        &self.printer
    }
}

impl<'a> FilePrinter<'a> {
    fn item_name(&self, item: ItemId) -> &'a RustIdent {
        self.model.names.item(item)
    }

    fn component_name(&self, component: ComponentId) -> &'a RustIdent {
        self.model.names.component(component)
    }

    fn item_path(&self, item: ItemId) -> String {
        let name = self.item_name(item);
        let placement = self.layout.item(item);
        match self.layout.file_crate(placement.file) {
            Some(krate) if placement.exported => format!("{}::{name}", krate.lib_name(self.config)),
            _ => {
                assert_eq!(placement.file, self.file, "{name} is not visible from this file");
                name.to_string()
            }
        }
    }

    /// The type of a value on its own. See `stored_type` for fields.
    fn typ(&self, typ: &Type) -> String {
        match typ {
            Type::Scalar(scalar) => scalar_path(*scalar).to_owned(),
            Type::Item(item) => self.item_path(*item),
            Type::Expandable(item) => {
                format!("{STRIPE_TYPES}::Expandable<{}>", self.item_path(*item))
            }
            Type::List(inner) => format!("Vec<{}>", self.typ(inner)),
            Type::Page(PageKind::List, inner) => {
                format!("{STRIPE_TYPES}::List<{}>", self.typ(inner))
            }
            Type::Page(PageKind::Search, inner) => {
                format!("{STRIPE_TYPES}::SearchList<{}>", self.typ(inner))
            }
            Type::Map(key, value) => {
                let key = match key {
                    MapKey::String => scalar_path(Scalar::String),
                    MapKey::Currency => scalar_path(Scalar::Currency),
                };
                format!("std::collections::HashMap<{key}, {}>", self.typ(value))
            }
            Type::Nullable(inner) => format!("Option<{}>", self.typ(inner)),
        }
    }

    /// The type of a value inside a struct or enum, which has to be boxed if it
    /// could contain another of the same struct or enum.
    fn stored_type(&self, typ: &Type) -> String {
        match typ {
            Type::Item(item) if self.model.representation.is_boxed(*item) => {
                format!("Box<{}>", self.typ(typ))
            }
            Type::Nullable(inner) => format!("Option<{}>", self.stored_type(inner)),
            _ => self.typ(typ),
        }
    }

    fn field_type(&self, field: &Field) -> String {
        let value = self.stored_type(field.typ.non_null());
        if field.is_optional() { format!("Option<{value}>") } else { value }
    }

    /// Write the definition of `item`, not including anything nested in it.
    fn write_item(&self, item: ItemId, out: &mut String) {
        assert_eq!(self.layout.item(item).file, self.file, "item written to the wrong file");
        let source = self.model.api.item(item);
        if let Some(docs) = &source.docs {
            let _ = write!(out, "{}", write_doc_comment(docs, 0));
        }
        match &source.kind {
            ItemKind::Struct { fields, object_tag } => {
                self.write_struct_item(item, fields, object_tag.as_deref(), out)
            }
            ItemKind::StringEnum(values) => self.write_string_enum(item, values, out),
            ItemKind::Union(variants) => self.write_union(item, variants, out),
            ItemKind::Id => {
                let _ = writeln!(out, "{STRIPE_TYPES}::def_id!({});", self.item_name(item));
            }
        }
    }
}

fn scalar_path(scalar: Scalar) -> &'static str {
    match scalar {
        Scalar::Bool => "bool",
        Scalar::AlwaysTrue => "stripe_types::AlwaysTrue",
        Scalar::Float => "f64",
        Scalar::Integer(IntegerKind::Any) => "i64",
        Scalar::Integer(IntegerKind::Count) => "u64",
        Scalar::Integer(IntegerKind::Days) => "u32",
        Scalar::Integer(IntegerKind::DayOfMonth) => "u8",
        Scalar::String => "String",
        Scalar::Timestamp => "stripe_types::Timestamp",
        Scalar::Currency => "stripe_types::Currency",
        Scalar::TimestampRange => "stripe_types::RangeQueryTs",
        Scalar::Json => "miniserde::json::Value",
    }
}

/// `debug` is false for types that implement `Debug` themselves.
fn write_derives(traits: Traits, debug: bool, out: &mut String) {
    let _ = out.write_str("#[derive(");
    if traits.copy {
        let _ = write!(out, "Copy,");
    }
    let _ = write!(out, "Clone,");
    if traits.eq {
        let _ = write!(out, "Eq, PartialEq,");
    }
    let _ = out.write_str(")]");
    if debug {
        let _ =
            out.write_str(r#"#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]"#);
    }
}

/// Write a redacted `Debug` impl that only shows the type name.
fn write_redacted_debug_impl(out: &mut String, name: &str) {
    let _ = writeln!(out, r#"#[cfg(feature = "redact-generated-debug")]"#);
    let _ = writeln!(
        out,
        r#"impl std::fmt::Debug for {name} {{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {{
        f.debug_struct("{name}").finish_non_exhaustive()
    }}
}}"#
    );
}
