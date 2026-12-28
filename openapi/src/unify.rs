//! Decides which items are the same, and redirects every reference to the one
//! that is kept. Nothing refers to the others afterwards.

mod duplicates;
mod overrides;

use std::collections::HashMap;

use crate::api::{Api, ItemId};
use crate::names::Origins;
use crate::types::RustIdent;

/// Returns better names for some items than their position gives them.
pub(crate) fn unify(
    api: &mut Api,
    origins: &Origins,
) -> anyhow::Result<HashMap<ItemId, RustIdent>> {
    let mut names = HashMap::new();
    // Items with an override are already named, so they do not take part in
    // finding duplicates.
    overrides::apply(api, &mut names)?;
    duplicates::merge(api, origins, &mut names);
    Ok(names)
}
