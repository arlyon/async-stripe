use anyhow::{bail, ensure};
use indexmap::IndexSet;

use crate::analyze::Analysis;
use crate::api::{Api, ComponentUnion, Item, ItemId, ItemKind, Variant};
use crate::component_catalog::ComponentId;
use crate::names::{Names, Origins, field_ident, literal_ident, payload_ident};
use crate::read::read_api;
use crate::represent::Representation;
use crate::spec::Spec;
use crate::unify::unify;
use crate::url_finder::UrlFinder;

/// Everything decided about the API's items except for where they are written.
/// Each stage only reads the results of those before it.
pub struct Model {
    pub api: Api,
    pub names: Names,
    pub representation: Representation,
    pub analysis: Analysis,
}

impl Model {
    pub fn build(spec: &Spec, url_finder: &UrlFinder) -> anyhow::Result<Self> {
        let mut api = read_api(spec, url_finder)?;

        let origins = Origins::trace(&api);
        let better_names = unify(&mut api, &origins)?;
        let names = Names::assign(&api, origins, better_names);

        let representation = Representation::choose(&api);
        let analysis = Analysis::new(&api, &representation);
        let model = Self { api, names, representation, analysis };
        model.check_unions()?;
        model.check_members()?;
        Ok(model)
    }

    pub(crate) fn referenced_components(&self, component: ComponentId) -> IndexSet<ComponentId> {
        self.api.referenced_components(component, &|typ| self.representation.uses(typ))
    }

    fn used_items(&self) -> impl Iterator<Item = (ItemId, &Item)> {
        self.api
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| (ItemId::from_index(index), item))
            .filter(|(item, _)| self.analysis.is_used(*item))
    }

    /// Check that no two fields or variants of an item have the same name.
    fn check_members(&self) -> anyhow::Result<()> {
        for (item, source) in self.used_items() {
            let usage = self.analysis.usage(item);
            let name = self.names.item(item);
            let members = match &source.kind {
                ItemKind::Struct { fields, object_tag } => {
                    ensure!(
                        object_tag.is_none() || !usage.sent,
                        "component {name} cannot be used as a parameter"
                    );
                    fields.iter().map(|field| field_ident(&field.wire_name)).collect()
                }
                ItemKind::Union(variants) => variants
                    .iter()
                    .map(|variant| match variant {
                        Variant::Literal(value) => literal_ident(value),
                        Variant::Payload { label, typ } => payload_ident(label.as_deref(), typ),
                    })
                    .map(|ident| ident.to_string())
                    .collect(),
                ItemKind::StringEnum(values) => {
                    values.iter().map(|value| literal_ident(value).to_string()).collect::<Vec<_>>()
                }
                ItemKind::Id => continue,
            };
            for (index, member) in members.iter().enumerate() {
                ensure!(
                    !members[..index].contains(member),
                    "{name} has several members named {member}"
                );
            }
        }
        Ok(())
    }

    /// Check that every union can be written. Responses need a way to tell the
    /// options apart, while parameters are only ever serialized.
    fn check_unions(&self) -> anyhow::Result<()> {
        for (item, source) in self.used_items() {
            let ItemKind::Union(variants) = &source.kind else { continue };
            let usage = self.analysis.usage(item);
            let name = self.names.item(item);
            let union = self.api.component_union(variants);
            ensure!(
                usage.sent != usage.received && usage.sent == union.is_none(),
                "union {name} is not supported when {usage:?}"
            );
            if self.api.component_of_model(item).is_some() {
                // Its `Object` impl uses the ID of whichever member it holds.
                let Some(ComponentUnion::Tagged(members)) = union else {
                    bail!("component {name} is a union without tags");
                };
                for &member in members.values() {
                    let id = self.api.id_field(member);
                    ensure!(
                        id.is_some_and(|field| !field.is_optional()),
                        "union {name} needs {} to have an ID",
                        self.names.component(member)
                    );
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::test_spec::*;

    fn list_charges(spec: TestSpec, returned: Value) -> TestSpec {
        spec.component("charge", "core", json!({ "id": id() })).request(
            "charge",
            "get",
            "list",
            "/v1/charges",
            json!({}),
            returned,
        )
    }

    #[test]
    fn unions_in_responses_have_to_be_distinguishable() {
        let union = |options: [Value; 2]| json!({ "anyOf": options });
        let spec =
            || {
                TestSpec::new()
                    .component("deleted_charge", "core", json!({ "id": id() }))
                    .component("refund", "core", json!({ "id": id() }))
            };
        let tagged = union([reference("charge"), reference("refund")]);
        list_charges(spec(), tagged).model();

        let untagged = union([
            with(object(json!({ "a": string() })), "title", json!("first")),
            with(object(json!({ "b": string() })), "title", json!("second")),
        ]);
        let error = list_charges(spec(), untagged).try_model().err().unwrap();
        assert!(error.to_string().starts_with("union ListChargeReturned is not supported"));
    }

    #[test]
    fn values_with_the_same_name_are_rejected() {
        let mode = string_enum(&["all", "*"]);
        let spec = TestSpec::new().component("mode", "core", json!({ "mode": mode }));
        let error = list_charges(spec, reference("mode")).try_model().err().unwrap();
        assert_eq!(error.to_string(), "ModeMode has several members named All");
    }
}
