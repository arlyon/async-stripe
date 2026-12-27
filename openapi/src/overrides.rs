use anyhow::{Context, ensure};

use crate::components::{Components, RequestSource, TypeSpec};
use crate::operations::{OperationSelector, OperationType};
use crate::rust_object::{ObjectKind, ObjectUsage};
use crate::rust_type::{DeclarationRoot, RustType};
use crate::types::RustIdent;

#[derive(Debug, Copy, Clone)]
pub struct OverrideData {
    pub doc: &'static str,
    pub mod_path: &'static str,
    pub ident: &'static str,
    pub source: RequestSource,
    pub reason: &'static str,
}

const OVERRIDES: &[OverrideData] = &[OverrideData {
    doc: "",
    mod_path: "api_version",
    ident: "ApiVersion",
    source: RequestSource {
        operation: OperationSelector { path: "/webhook_endpoints", method: OperationType::Post },
        field_name: "api_version",
    },
    reason: "API versions form a shared public type rather than an anonymous request enum",
}];

/// Give the types selected by `OVERRIDES` their own public names and modules.
pub(crate) fn apply_overrides(components: &mut Components) -> anyhow::Result<()> {
    for data in OVERRIDES {
        let ident = RustIdent::unchanged(data.ident);
        let spec = take_override(components, data, &ident).with_context(|| {
            format!("failed to construct override for {:?}; reason: {}", data.source, data.reason)
        })?;
        ensure!(
            components.extra_types.insert(ident, spec).is_none(),
            "multiple overrides are named `{}`",
            data.ident
        );
    }
    Ok(())
}

/// Move the selected field's object out of its request, leaving a reference to
/// the override. Other fields with an equal type are unaffected.
fn take_override(
    components: &mut Components,
    data: &OverrideData,
    ident: &RustIdent,
) -> anyhow::Result<TypeSpec> {
    let field = data.source.field_name;
    let operation = components.resolve_operation(data.source.operation)?;
    let request = components
        .get_request_spec_mut(operation)
        .context("resolved operation did not have a generated request")?;
    let typ = request
        .get_param_field_mut(field)
        .with_context(|| format!("request parameter field `{field}` was not found"))?
        .innermost_mut();
    let (obj, _) = std::mem::replace(typ, RustType::path(DeclarationRoot::Shared(ident.clone())))
        .into_object()
        .with_context(|| format!("request parameter field `{field}` is not an object"))?;
    Ok(TypeSpec {
        obj,
        doc: Some(data.doc.to_string()),
        mod_path: data.mod_path.to_string(),
        usage: ObjectUsage { kind: ObjectKind::Type, used_as_request_param: true },
    })
}
