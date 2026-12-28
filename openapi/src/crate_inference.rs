use std::collections::{BTreeSet, HashMap};
use std::fmt;

use anyhow::ensure;
use indexmap::{IndexMap, IndexSet};
use petgraph::Direction;
use tracing::{debug, trace, warn};

use crate::component_catalog::ComponentId;
use crate::component_layout::{ComponentLayout, RequestOwners};
use crate::crates::{Crate, CrateConfig, ResolvedCrateConfig};
use crate::graph::ComponentReferenceGraph;
use crate::model::Model;
use crate::types::ComponentName;

/// A warning emitted when a component's crate had to be auto-resolved
/// because normal inference couldn't determine a unique crate.
#[derive(Debug, Clone)]
pub struct CrateInferenceWarning {
    pub component: ComponentName,
    pub chosen_crate: String,
    pub depended_on_by: Vec<ComponentName>,
    pub candidate_crates: Vec<String>,
}

impl fmt::Display for CrateInferenceWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Auto-assigned `{}` to crate `{}` (depended on by: {}, candidate crates: {})",
            self.component,
            self.chosen_crate,
            self.depended_on_by.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", "),
            self.candidate_crates.join(", "),
        )
    }
}

/// Request owners while inference is still running: `None` marks a component
/// no rule has placed yet. Only [`Model::infer_request_owners`] sees this
/// state; it hands out a total [`RequestOwners`].
type PartialOwners = HashMap<ComponentId, Option<Crate>>;

impl Model {
    #[tracing::instrument(skip_all)]
    pub(crate) fn infer_request_owners(
        &self,
        reference_graph: &ComponentReferenceGraph,
        config: &CrateConfig,
    ) -> anyhow::Result<(RequestOwners, Vec<CrateInferenceWarning>)> {
        let mut owners = self.configured_request_owners(config)?;

        // If a component includes requests that have URLs building off another component,
        // place with that component. This automates determinations like `external_account`
        // ending up in the same crate as `account` since all its requests start with `/account`.
        let mut new_assignments: IndexMap<ComponentId, Crate> = IndexMap::new();
        for &component_id in self.api.components.keys() {
            let path = self.api.component_name(component_id);
            if owners[&component_id].is_some() {
                continue;
            }
            let words = path.split('_');
            let first_two = words.take(2).collect::<Vec<_>>().join("_");
            let first_word = path.split_once('_').map(|f| f.0);
            for &other_id in self.api.components.keys() {
                let other_path = self.api.component_name(other_id);
                let Some(other_crate) = owners[&other_id] else {
                    continue;
                };
                if self.is_nested_resource_of(component_id, other_id) {
                    new_assignments.insert(component_id, other_crate);
                    break;
                }

                if other_path.as_ref() == first_two {
                    new_assignments.insert(component_id, other_crate);
                    break;
                }
                if first_word == Some(other_path.as_ref()) {
                    new_assignments.insert(component_id, other_crate);
                    break;
                }
            }
        }
        debug!("Inferred based on naming: {new_assignments:#?} ");
        for (component, krate) in new_assignments {
            owners.insert(component, Some(krate));
        }

        infer_crates_using_references(
            self,
            &mut owners,
            reference_graph,
            crate_from_what_references_it,
        );
        infer_crates_using_references(
            self,
            &mut owners,
            reference_graph,
            crate_from_what_it_references,
        );
        let warnings = self.resolve_missing_crates(&mut owners, reference_graph, config);

        let owners = owners
            .into_iter()
            .map(|(component, krate)| {
                (component, krate.expect("resolve_missing_crates assigns every component"))
            })
            .collect::<HashMap<_, _>>();
        let in_shared = owners
            .iter()
            .filter(|&(&component, &krate)| {
                krate == Crate::SHARED && self.api.has_requests(component)
            })
            .map(|(&component, _)| self.api.component_name(component))
            .collect::<BTreeSet<_>>();
        ensure!(in_shared.is_empty(), "the shared crate cannot have requests: {in_shared:?}");
        Ok((owners, warnings))
    }

    /// Seed request owners from `gen_crates.toml`: a component's spec package
    /// decides its crate, falling back to an explicit path entry.
    fn configured_request_owners(&self, config: &CrateConfig) -> anyhow::Result<PartialOwners> {
        let crate_config = ResolvedCrateConfig::from_catalog(config, &self.api.catalog)?;
        let mut owners = PartialOwners::new();
        for (&component, source) in &self.api.components {
            let configured = match &source.package {
                Some(package) => Some(crate_config.crate_for_package(package)?),
                None => {
                    let name = self.api.component_name(component);
                    debug!("No package for {name}. Using path name for inference instead");
                    crate_config.crate_for_component(component)
                }
            };
            owners.insert(component, configured);
        }
        Ok(owners)
    }

    /// Decide which crate holds each component's types: the crate with its
    /// requests, unless another crate needs them too.
    pub(crate) fn component_layout(
        &self,
        request_owners: RequestOwners,
        reference_graph: &ComponentReferenceGraph,
    ) -> ComponentLayout {
        let mut layout = ComponentLayout::from_request_owners(request_owners);
        self.assign_paths_required_to_share_types(&mut layout, reference_graph);
        layout
    }

    /// For components with no assigned crate, use the crate that needs them most.
    #[tracing::instrument(skip_all)]
    fn resolve_missing_crates(
        &self,
        owners: &mut PartialOwners,
        graph: &ComponentReferenceGraph,
        config: &CrateConfig,
    ) -> Vec<CrateInferenceWarning> {
        let components_without_crates: Vec<ComponentId> = self
            .api
            .components
            .keys()
            .copied()
            .filter(|component| owners[component].is_none())
            .collect();

        if components_without_crates.is_empty() {
            return Vec::new();
        }

        let mut resolutions = Vec::new();

        for missing_id in &components_without_crates {
            let depended_on_ids =
                graph.neighbors_directed(*missing_id, Direction::Incoming).collect::<Vec<_>>();
            let depended_on = depended_on_ids
                .iter()
                .map(|id| self.api.component_name(*id).clone())
                .collect::<Vec<_>>();
            let candidate_crates: Vec<Crate> =
                depended_on_ids.iter().filter_map(|id| owners[id]).collect();

            // Pick the most common crate, breaking ties alphabetically
            let chosen = if candidate_crates.is_empty() {
                Crate::SHARED
            } else {
                let mut counts: HashMap<Crate, usize> = HashMap::new();
                for c in &candidate_crates {
                    *counts.entry(*c).or_default() += 1;
                }
                let max_count = *counts.values().max().unwrap();
                let mut best: Vec<Crate> =
                    counts.into_iter().filter(|(_, c)| *c == max_count).map(|(k, _)| k).collect();
                best.sort_by_key(|c| c.base_name(config));
                best[0]
            };

            let unique_crates: Vec<Crate> =
                candidate_crates.iter().copied().collect::<IndexSet<_>>().into_iter().collect();
            let candidate_crate_names =
                unique_crates.iter().map(|c| c.base_name(config).to_owned()).collect::<Vec<_>>();

            let missing = self.api.component_name(*missing_id);
            warn!(
                "Auto-assigning component {missing} to crate {} (depended on by {depended_on:?}, \
                 candidate crates: {candidate_crate_names:?}). Consider adding a path entry in gen_crates.toml.",
                chosen.base_name(config)
            );

            resolutions.push((
                *missing_id,
                chosen,
                CrateInferenceWarning {
                    component: missing.clone(),
                    chosen_crate: chosen.base_name(config).to_owned(),
                    depended_on_by: depended_on,
                    candidate_crates: candidate_crate_names,
                },
            ));
        }

        for (component, chosen, _) in &resolutions {
            owners.insert(*component, Some(*chosen));
        }

        resolutions.into_iter().map(|(_, _, warning)| warning).collect()
    }

    /// Whether every request of `component` is for a path under `other`.
    fn is_nested_resource_of(&self, component: ComponentId, other: ComponentId) -> bool {
        let prefix = format!("/{}", self.api.component_name(other));
        let requests = &self.api.component(component).requests;
        !requests.is_empty() && requests.iter().all(|request| request.path.starts_with(&prefix))
    }

    fn assign_paths_required_to_share_types(
        &self,
        layout: &mut ComponentLayout,
        graph: &ComponentReferenceGraph,
    ) {
        // Paths for components required to live in the `async-stripe-shared` crate. Adding `event` is
        // used for webhooks
        const PATHS_IN_TYPES: &[&str] = &["event"];

        loop {
            let mut required: Vec<ComponentId> = vec![];
            for &component_id in self.api.components.keys() {
                let path = self.api.component_name(component_id);
                let placement = layout.placement(component_id);
                if placement.types_crate() == Crate::SHARED {
                    continue;
                }
                if PATHS_IN_TYPES.contains(&path.as_ref()) {
                    required.push(component_id);
                    continue;
                }
                let my_crate = placement.request_crate();
                let depended_on =
                    graph.neighbors_directed(component_id, Direction::Incoming).collect::<Vec<_>>();
                let depended_crates = depended_on
                    .iter()
                    .map(|id| layout.placement(*id).types_crate())
                    .filter(|c| *c != my_crate)
                    .collect::<IndexSet<_>>();
                if !depended_crates.is_empty() {
                    required.push(component_id);
                }
            }

            let done = required.is_empty();
            if done {
                break;
            }
            for req in required {
                layout.share_types(req);
            }
        }
    }
}

fn crate_from_what_references_it(
    owners: &PartialOwners,
    component: ComponentId,
    graph: &ComponentReferenceGraph,
) -> Option<Crate> {
    common_crate(owners, graph.neighbors_directed(component, Direction::Incoming))
}

fn crate_from_what_it_references(
    owners: &PartialOwners,
    component: ComponentId,
    graph: &ComponentReferenceGraph,
) -> Option<Crate> {
    common_crate(owners, graph.neighbors(component))
}

/// The crate that owns all of `components`, if they are all in the same one.
fn common_crate(
    owners: &PartialOwners,
    mut components: impl Iterator<Item = ComponentId>,
) -> Option<Crate> {
    let first = owners[&components.next()?]?;
    components.all(|component| owners[&component] == Some(first)).then_some(first)
}

fn infer_crates_using_references(
    model: &Model,
    owners: &mut PartialOwners,
    graph: &ComponentReferenceGraph,
    infer_test: fn(&PartialOwners, ComponentId, &ComponentReferenceGraph) -> Option<Crate>,
) {
    loop {
        let mut new_assignments: IndexMap<ComponentId, Crate> = IndexMap::new();
        for &component in model.api.components.keys() {
            if owners[&component].is_some() {
                continue;
            }
            if let Some(assignment) = infer_test(owners, component, graph) {
                new_assignments.insert(component, assignment);
            }
        }
        let no_new_assignments = new_assignments.is_empty();

        trace!("Inferred {new_assignments:#?}");
        for (component, krate) in new_assignments {
            owners.insert(component, Some(krate));
        }
        if no_new_assignments {
            break;
        }
    }
}
