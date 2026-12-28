use std::fmt::Write;

use indoc::writedoc;

use super::FilePrinter;
use crate::STRIPE_TYPES;
use crate::api::{ComponentUnion, ItemKind};
use crate::component_catalog::ComponentId;

impl FilePrinter<'_> {
    /// Implement `Object` for a component's model, if it has an ID.
    pub(super) fn write_object_impl(&self, component: ComponentId, out: &mut String) {
        let api = &self.model.api;
        let ident = self.component_name(component);
        let (id_type, id, into_id) = match &api.item(api.component(component).model).kind {
            ItemKind::Union(variants) => {
                let Some(ComponentUnion::Tagged(members)) = api.component_union(variants) else {
                    unreachable!("`check_unions` requires models to be tagged");
                };
                let arms = |method: &str| {
                    members.values().fold(String::new(), |mut arms, &member| {
                        let name = self.component_name(member);
                        let _ = writeln!(arms, "Self::{name}(v) => v.id.{method}(),");
                        arms
                    })
                };
                (
                    "smol_str::SmolStr".to_owned(),
                    format!("match self {{\n{}\n}}", arms("inner")),
                    format!("match self {{\n{}\n}}", arms("into_inner")),
                )
            }
            _ => match api.id_field(component) {
                Some(field) => {
                    (self.field_type(field), "&self.id".to_owned(), "self.id".to_owned())
                }
                None => return,
            },
        };
        let _ = writedoc!(
            out,
            r#"
            impl {STRIPE_TYPES}::Object for {ident} {{
                type Id = {id_type};
                fn id(&self) -> &Self::Id {{
                    {id}
                }}

                fn into_id(self) -> Self::Id {{
                    {into_id}
                }}
            }}
            "#
        );
    }
}
