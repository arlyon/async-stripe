use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow, bail, ensure};
use serde::Deserialize;

use crate::component_catalog::{ComponentCatalog, ComponentId};

/// A crate identity scoped to one generator configuration. Names and package
/// metadata live in that configuration, rather than process-global storage.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Crate(u32);

impl Crate {
    pub const SHARED: Self = Self(0);

    pub fn base_name(self, config: &CrateConfig) -> &str {
        &config.get(self).name
    }

    pub fn generated_out_path(self, config: &CrateConfig) -> String {
        format!("crates/{}", self.crate_name(config))
    }

    pub fn lib_name(self, config: &CrateConfig) -> String {
        format!("stripe_{}", self.base_name(config))
    }

    pub fn crate_name(self, config: &CrateConfig) -> String {
        format!("async-stripe-{}", self.base_name(config))
    }

    pub fn get_path(self, config: &CrateConfig) -> PathBuf {
        PathBuf::from(self.generated_out_path(config)).join("src")
    }

    pub fn get_path_to_mod(self, config: &CrateConfig) -> PathBuf {
        self.get_path(config).join("mod.rs")
    }
}

/// Information about an automatically generated crate.
#[derive(Deserialize)]
pub struct CrateGen {
    /// Name of the crate
    pub name: String,
    /// Component paths which should live in this crate
    #[serde(default)]
    pub paths: Vec<String>,
    /// Package names which should live in this crate
    #[serde(default)]
    pub packages: Vec<String>,
    /// Used to generate a top-level comment for the crate.
    pub description: String,
}

#[derive(Deserialize)]
pub struct CrateInfo {
    pub crates: Vec<CrateGen>,
}

/// Owned package configuration for one generation run. Iteration retains the
/// configuration's source order; crate identities have no ordering semantics.
pub struct CrateConfig {
    crates: Vec<(Crate, CrateGen)>,
}

impl CrateConfig {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let contents = read_to_string(path)
            .with_context(|| format!("could not read crate configuration {}", path.display()))?;
        let info = toml::from_str(&contents)
            .with_context(|| format!("could not parse crate configuration {}", path.display()))?;
        Self::new(info).with_context(|| format!("invalid crate configuration {}", path.display()))
    }

    pub fn new(info: CrateInfo) -> anyhow::Result<Self> {
        let mut names = HashSet::new();
        for configured in &info.crates {
            ensure!(!configured.name.is_empty(), "crate configuration contains an empty name");
            ensure!(
                names.insert(configured.name.as_str()),
                "crate `{}` is configured more than once",
                configured.name
            );
        }
        ensure!(
            names.contains("shared"),
            "crate configuration must contain exactly one `shared` crate"
        );
        let crates = info
            .crates
            .into_iter()
            .enumerate()
            .map(|(index, info)| {
                let krate =
                    if info.name == "shared" { Crate::SHARED } else { Crate(index as u32 + 1) };
                (krate, info)
            })
            .collect();
        Ok(Self { crates })
    }

    pub fn all(&self) -> impl ExactSizeIterator<Item = Crate> + '_ {
        self.crates.iter().map(|(krate, _)| *krate)
    }

    fn get(&self, krate: Crate) -> &CrateGen {
        &self.crates.iter().find(|(id, _)| *id == krate).expect("crate is not configured").1
    }

    pub fn doc_comment(&self, krate: Crate) -> &str {
        &self.get(krate).description
    }
}

#[cfg(test)]
pub(crate) fn test_config() -> CrateConfig {
    CrateConfig::new(toml::from_str(include_str!("../gen_crates.toml")).unwrap()).unwrap()
}

/// The crates that `gen_crates.toml` chooses for components and packages.
pub(crate) struct ResolvedCrateConfig {
    by_component: HashMap<ComponentId, Crate>,
    by_package: HashMap<String, Crate>,
}

impl ResolvedCrateConfig {
    pub(crate) fn from_catalog(
        config: &CrateConfig,
        catalog: &ComponentCatalog,
    ) -> anyhow::Result<Self> {
        let mut by_component = HashMap::new();
        let mut by_package = HashMap::new();

        for krate in config.all() {
            let configured = config.get(krate);

            for path in &configured.paths {
                let component =
                    catalog.id(path).with_context(|| format!("unknown component `{path}`"))?;
                if let Some(previous) = by_component.insert(component, krate) {
                    bail!(
                        "component `{path}` is assigned to both crate `{}` and crate `{}`",
                        previous.base_name(config),
                        krate.base_name(config)
                    );
                }
            }

            for package in &configured.packages {
                if let Some(previous) = by_package.insert(package.clone(), krate) {
                    bail!(
                        "package `{package}` is assigned to both crate `{}` and crate `{}`",
                        previous.base_name(config),
                        krate.base_name(config)
                    );
                }
            }
        }

        Ok(Self { by_component, by_package })
    }

    /// Assign the crate a package should live in. Every package is expected to
    /// be specified in `gen_crates.toml`.
    pub(crate) fn crate_for_package(&self, package: &str) -> anyhow::Result<Crate> {
        self.by_package.get(package).copied().ok_or_else(|| {
            let mut configured = self.by_package.keys().map(String::as_str).collect::<Vec<_>>();
            configured.sort_unstable();
            anyhow!(
                "no crate mapping found for package `{package}`; add it to gen_crates.toml (configured packages: {})",
                configured.join(", ")
            )
        })
    }

    pub(crate) fn crate_for_component(&self, component: ComponentId) -> Option<Crate> {
        self.by_component.get(&component).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::{CrateConfig, CrateGen, CrateInfo, ResolvedCrateConfig};
    use crate::component_catalog::ComponentCatalog;
    use crate::types::ComponentName;

    fn catalog() -> ComponentCatalog {
        ComponentCatalog::from_names([
            ComponentName::new("charge".into()),
            ComponentName::new("invoice".into()),
        ])
    }

    fn config(crates: Vec<CrateGen>) -> CrateConfig {
        CrateConfig::new(CrateInfo { crates }).unwrap()
    }

    fn krate(name: &str, paths: &[&str], packages: &[&str]) -> CrateGen {
        CrateGen {
            name: name.into(),
            paths: paths.iter().map(|value| (*value).into()).collect(),
            packages: packages.iter().map(|value| (*value).into()).collect(),
            description: String::new(),
        }
    }

    #[test]
    fn resolves_paths_to_component_ids() {
        let catalog = catalog();
        let info = config(vec![krate("core", &["charge"], &["core"]), krate("shared", &[], &[])]);
        let resolved = ResolvedCrateConfig::from_catalog(&info, &catalog).unwrap();

        let charge = catalog.id("charge").unwrap();
        assert_eq!(resolved.crate_for_component(charge).unwrap().base_name(&info), "core");
        assert_eq!(resolved.crate_for_package("core").unwrap().base_name(&info), "core");
    }

    #[test]
    fn rejects_duplicate_component_owners() {
        let info = config(vec![
            krate("core", &["charge"], &[]),
            krate("payment", &["charge"], &[]),
            krate("shared", &[], &[]),
        ]);
        let error = ResolvedCrateConfig::from_catalog(&info, &catalog()).err().unwrap().to_string();

        assert!(error.contains("assigned to both crate `core` and crate `payment`"));
    }

    #[test]
    fn unknown_components_are_rejected() {
        let info = config(vec![krate("shared", &["charg"], &[])]);
        let error = ResolvedCrateConfig::from_catalog(&info, &catalog()).err().unwrap().to_string();

        assert!(error.contains("unknown component `charg`"));
    }
}
