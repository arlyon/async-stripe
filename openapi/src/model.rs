use anyhow::{bail, ensure};

use crate::analyze::Analysis;
use crate::api::Api;
use crate::lower::lower;
use crate::names::{Names, Origins};
use crate::read::read_api;
use crate::rust_api::{ObjectEnum, RustApi, RustItemKind};
use crate::spec::Spec;
use crate::unify::unify;
use crate::url_finder::UrlFinder;

/// Everything decided about the generated types except for where they are
/// written. Each stage only reads the results of those before it.
pub struct Model {
    pub api: Api,
    pub names: Names,
    pub rust: RustApi,
    pub analysis: Analysis,
}

impl Model {
    pub fn build(spec: &Spec, url_finder: &UrlFinder) -> anyhow::Result<Self> {
        let mut api = read_api(spec, url_finder)?;

        let origins = Origins::trace(&api);
        let better_names = unify(&mut api, &origins)?;
        let names = Names::assign(&api, origins, better_names);

        let rust = lower(&api, &names);
        let analysis = Analysis::new(&rust);
        let model = Self { api, names, rust, analysis };
        model.check_usage()?;
        model.check_component_enums()?;
        model.check_members()?;
        Ok(model)
    }

    /// Check that no two fields or variants of an item have the same name.
    fn check_members(&self) -> anyhow::Result<()> {
        for (&item, source) in &self.rust.items {
            let name = self.names.item(item);
            let members = source.kind.members();
            for (index, member) in members.iter().enumerate() {
                ensure!(
                    !members[..index].contains(member),
                    "{name} has several members named {member}"
                );
            }
        }
        Ok(())
    }

    /// Check that every item supports how it is used. Responses need a way to
    /// tell the options of an enum apart, while parameters are only serialized.
    fn check_usage(&self) -> anyhow::Result<()> {
        for (&item, source) in &self.rust.items {
            let usage = self.analysis.usage(item);
            let name = self.names.item(item);
            match &source.kind {
                RustItemKind::ParamEnum { .. } => {
                    ensure!(!usage.received, "union {name} is not supported when {usage:?}");
                }
                RustItemKind::ObjectEnum(_) => {
                    ensure!(!usage.sent, "union {name} is not supported when {usage:?}");
                }
                RustItemKind::Struct { object_tag: Some(_), .. } => {
                    ensure!(!usage.sent, "component {name} cannot be used as a parameter");
                }
                RustItemKind::Struct { object_tag: None, .. }
                | RustItemKind::StringEnum { .. }
                | RustItemKind::Id => {}
            }
        }
        Ok(())
    }

    /// Check that every component that is an enum can implement `Object`, which
    /// uses the ID of whichever component it holds.
    fn check_component_enums(&self) -> anyhow::Result<()> {
        for (&component, source) in &self.rust.components {
            let RustItemKind::ObjectEnum(options) = &self.rust.item(source.model).kind else {
                continue;
            };
            let name = self.names.component(component);
            let ObjectEnum::Tagged(variants) = options else {
                bail!("component {name} is a union without tags");
            };
            for (_, variant) in variants {
                let id = variant.typ.item().and_then(|member| self.rust.id_field(member));
                ensure!(
                    id.is_some_and(|field| !field.typ.is_option()),
                    "union {name} needs {} to have an ID",
                    variant.ident
                );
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
