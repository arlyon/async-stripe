use anyhow::{Context, bail, ensure};

use crate::rust_api::{Role, RustApi};
use crate::stripe_api::{HttpMethod, ItemId, ItemKind, StripeApi};
use crate::types::RustIdent;

/// Gives the type of one request parameter its own public name and module in
/// the shared crate.
#[derive(Debug)]
struct Override {
    method: HttpMethod,
    path: &'static str,
    field: &'static str,
    ident: &'static str,
}

const OVERRIDES: &[Override] = &[
    // API versions form a shared public type rather than an anonymous request enum
    Override {
        method: HttpMethod::Post,
        path: "/webhook_endpoints",
        field: "api_version",
        ident: "ApiVersion",
    },
];

pub(super) fn apply(api: &StripeApi, rust: &mut RustApi) -> anyhow::Result<()> {
    for overridden in OVERRIDES {
        let id = find_item(api, overridden)
            .with_context(|| format!("invalid override {overridden:?}"))?;
        let item = rust.items.get_mut(&id).context("overridden type is unused")?;
        item.role = Role::Override { name: RustIdent::unchanged(overridden.ident) };
        item.docs = None;
    }
    Ok(())
}

fn find_item(api: &StripeApi, overridden: &Override) -> anyhow::Result<ItemId> {
    let mut requests =
        api.components.values().flat_map(|component| &component.requests).filter(|request| {
            request.method == overridden.method && request.path == overridden.path
        });
    let request = requests.next().context("request was not found")?;
    ensure!(requests.next().is_none(), "several components have this request");
    let params = request.params.context("request has no parameters")?;
    let ItemKind::Struct { fields, .. } = &api.item(params).kind else {
        bail!("expected parameters to be a struct");
    };
    let field = fields
        .iter()
        .find(|field| field.wire_name == overridden.field)
        .context("field not found")?;
    api.nested_in_type(&field.typ).context("field does not declare a type")
}
