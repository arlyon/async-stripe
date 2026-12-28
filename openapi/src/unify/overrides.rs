use std::collections::HashMap;

use anyhow::{Context, bail, ensure};

use crate::api::{Api, Home, HttpMethod, ItemId, ItemKind, Override};
use crate::types::RustIdent;

/// Gives the type of one request parameter its own public name and module in
/// the shared crate.
#[derive(Debug)]
struct OverrideSpec {
    method: HttpMethod,
    path: &'static str,
    field: &'static str,
    ident: &'static str,
    module: &'static str,
}

const OVERRIDES: &[OverrideSpec] = &[
    // API versions form a shared public type rather than an anonymous request enum
    OverrideSpec {
        method: HttpMethod::Post,
        path: "/webhook_endpoints",
        field: "api_version",
        ident: "ApiVersion",
        module: "api_version",
    },
];

pub(super) fn apply(api: &mut Api, names: &mut HashMap<ItemId, RustIdent>) -> anyhow::Result<()> {
    for spec in OVERRIDES {
        let item = find_item(api, spec).with_context(|| format!("invalid override {spec:?}"))?;
        let source = api.item_mut(item);
        source.home = Home::Override;
        source.docs = None;
        api.overrides.push(Override { item, module: spec.module });
        names.insert(item, RustIdent::unchanged(spec.ident));
    }
    Ok(())
}

fn find_item(api: &Api, spec: &OverrideSpec) -> anyhow::Result<ItemId> {
    let mut requests = api
        .components
        .values()
        .flat_map(|component| &component.requests)
        .filter(|request| request.method == spec.method && request.path == spec.path);
    let request = requests.next().context("request was not found")?;
    ensure!(requests.next().is_none(), "several components have this request");
    let params = request.params.context("request has no parameters")?;
    let ItemKind::Struct { fields, .. } = &api.item(params).kind else {
        bail!("expected parameters to be a struct");
    };
    let field =
        fields.iter().find(|field| field.wire_name == spec.field).context("field not found")?;
    api.nested_in_type(&field.typ).context("field does not declare a type")
}
