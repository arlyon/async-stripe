/// A DeployPlan includes deployment instructions and to-be-deployed assets for a given deploy group.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeployPlan {
    /// List of activated rollout stages and device counts.
    /// For non-progressive plans, `rollout_percent` defaults to `100` and device counts default to `0`.
    /// `0` means the count is unavailable, not that no devices checked for or received updates.
    /// To see device counts by stage for your next deployment, create a new plan with progressive rollout.
    pub activated_rollout_stages:
        Vec<stripe_terminal::TerminalDeployPlanDeployPlanResourceRolloutStageInfo>,
    /// Time at which the object was created. Measured in seconds since the Unix epoch.
    pub created: stripe_types::Timestamp,
    pub current_rollout_stage:
        stripe_terminal::TerminalDeployPlanDeployPlanResourceRolloutStageInfo,
    /// Detailed explanation about changes brought by this deploy plan
    pub description: Option<String>,
    /// A list of IDs of DeviceAssetVersion objects to install.
    pub device_asset_versions_to_install: Vec<String>,
    /// A list of IDs of DeviceAsset objects to uninstall. Any version of this asset will be uninstalled.
    pub device_assets_to_uninstall: Vec<String>,
    /// The ID of DeviceDeployGroup this deploy plan points to
    pub device_deploy_group: String,
    /// Unique identifier for the object.
    pub id: stripe_terminal::TerminalDeployPlanId,
    /// Aggregate installation status for each DeviceAssetVersion in this deploy plan.
    /// Defaults to an empty array when stats are unavailable.
    pub install_deploy_statuses:
        Vec<stripe_terminal::TerminalDeployPlanDeployPlanResourceInstallationStatus>,
    /// If the object exists in live mode, the value is `true`.
    /// Otherwise, the value is `false`, including for objects in a sandbox.
    pub livemode: bool,
    pub mandatory_update_configuration:
        stripe_terminal::TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2,
    /// Brief explanation about changes brought by this deploy plan
    pub name: String,
    pub preferred_device_assets: stripe_terminal::TerminalPreferredDeviceAssetsV2,
    /// List of stages in percentages which deploy plan should follow
    pub rollout_percentages: Vec<i64>,
    /// The current status of the deploy plan.
    pub status: stripe_terminal::TerminalDeployPlanStatus,
    /// Total device count affected by this deploy plan. Defaults to 0 when stats are unavailable.
    pub total_device_count: u64,
    /// Aggregate uninstallation status for each DeviceAsset in this deploy plan.
    /// Defaults to an empty array when stats are unavailable.
    pub uninstall_deploy_statuses:
        Vec<stripe_terminal::TerminalDeployPlanDeployPlanResourceUninstallationStatus>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeployPlan").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeployPlanBuilder {
    activated_rollout_stages:
        Option<Vec<stripe_terminal::TerminalDeployPlanDeployPlanResourceRolloutStageInfo>>,
    created: Option<stripe_types::Timestamp>,
    current_rollout_stage:
        Option<stripe_terminal::TerminalDeployPlanDeployPlanResourceRolloutStageInfo>,
    description: Option<Option<String>>,
    device_asset_versions_to_install: Option<Vec<String>>,
    device_assets_to_uninstall: Option<Vec<String>>,
    device_deploy_group: Option<String>,
    id: Option<stripe_terminal::TerminalDeployPlanId>,
    install_deploy_statuses:
        Option<Vec<stripe_terminal::TerminalDeployPlanDeployPlanResourceInstallationStatus>>,
    livemode: Option<bool>,
    mandatory_update_configuration:
        Option<stripe_terminal::TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2>,
    name: Option<String>,
    preferred_device_assets: Option<stripe_terminal::TerminalPreferredDeviceAssetsV2>,
    rollout_percentages: Option<Vec<i64>>,
    status: Option<stripe_terminal::TerminalDeployPlanStatus>,
    total_device_count: Option<u64>,
    uninstall_deploy_statuses:
        Option<Vec<stripe_terminal::TerminalDeployPlanDeployPlanResourceUninstallationStatus>>,
}

#[allow(
    unused_variables,
    irrefutable_let_patterns,
    clippy::let_unit_value,
    clippy::match_single_binding,
    clippy::single_match
)]
const _: () = {
    use miniserde::de::{Map, Visitor};
    use miniserde::json::Value;
    use miniserde::{Deserialize, Result, make_place};
    use stripe_types::miniserde_helpers::FromValueOpt;
    use stripe_types::{MapBuilder, ObjectDeser};

    make_place!(Place);

    impl Deserialize for TerminalDeployPlan {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeployPlan>,
        builder: TerminalDeployPlanBuilder,
    }

    impl Visitor for Place<TerminalDeployPlan> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalDeployPlanBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalDeployPlanBuilder {
        type Out = TerminalDeployPlan;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "activated_rollout_stages" => {
                    Deserialize::begin(&mut self.activated_rollout_stages)
                }
                "created" => Deserialize::begin(&mut self.created),
                "current_rollout_stage" => Deserialize::begin(&mut self.current_rollout_stage),
                "description" => Deserialize::begin(&mut self.description),
                "device_asset_versions_to_install" => {
                    Deserialize::begin(&mut self.device_asset_versions_to_install)
                }
                "device_assets_to_uninstall" => {
                    Deserialize::begin(&mut self.device_assets_to_uninstall)
                }
                "device_deploy_group" => Deserialize::begin(&mut self.device_deploy_group),
                "id" => Deserialize::begin(&mut self.id),
                "install_deploy_statuses" => Deserialize::begin(&mut self.install_deploy_statuses),
                "livemode" => Deserialize::begin(&mut self.livemode),
                "mandatory_update_configuration" => {
                    Deserialize::begin(&mut self.mandatory_update_configuration)
                }
                "name" => Deserialize::begin(&mut self.name),
                "preferred_device_assets" => Deserialize::begin(&mut self.preferred_device_assets),
                "rollout_percentages" => Deserialize::begin(&mut self.rollout_percentages),
                "status" => Deserialize::begin(&mut self.status),
                "total_device_count" => Deserialize::begin(&mut self.total_device_count),
                "uninstall_deploy_statuses" => {
                    Deserialize::begin(&mut self.uninstall_deploy_statuses)
                }
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                activated_rollout_stages: None,
                created: None,
                current_rollout_stage: None,
                description: Some(None),
                device_asset_versions_to_install: None,
                device_assets_to_uninstall: None,
                device_deploy_group: None,
                id: None,
                install_deploy_statuses: None,
                livemode: None,
                mandatory_update_configuration: None,
                name: None,
                preferred_device_assets: None,
                rollout_percentages: None,
                status: None,
                total_device_count: None,
                uninstall_deploy_statuses: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    activated_rollout_stages: Some(activated_rollout_stages),
                    created: Some(created),
                    current_rollout_stage: Some(current_rollout_stage),
                    description: Some(description),
                    device_asset_versions_to_install: Some(device_asset_versions_to_install),
                    device_assets_to_uninstall: Some(device_assets_to_uninstall),
                    device_deploy_group: Some(device_deploy_group),
                    id: Some(id),
                    install_deploy_statuses: Some(install_deploy_statuses),
                    livemode: Some(livemode),
                    mandatory_update_configuration: Some(mandatory_update_configuration),
                    name: Some(name),
                    preferred_device_assets: Some(preferred_device_assets),
                    rollout_percentages: Some(rollout_percentages),
                    status: Some(status),
                    total_device_count: Some(total_device_count),
                    uninstall_deploy_statuses: Some(uninstall_deploy_statuses),
                } => Some(Self::Out {
                    activated_rollout_stages,
                    created,
                    current_rollout_stage,
                    description,
                    device_asset_versions_to_install,
                    device_assets_to_uninstall,
                    device_deploy_group,
                    id,
                    install_deploy_statuses,
                    livemode,
                    mandatory_update_configuration,
                    name,
                    preferred_device_assets,
                    rollout_percentages,
                    status,
                    total_device_count,
                    uninstall_deploy_statuses,
                }),
                builder => {
                    *self = builder;
                    None
                }
            }
        }
    }

    impl Map for Builder<'_> {
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            self.builder.key(k)
        }

        fn finish(&mut self) -> Result<()> {
            *self.out = Some(self.builder.take_out().ok_or(miniserde::Error)?);
            Ok(())
        }
    }

    impl ObjectDeser for TerminalDeployPlan {
        type Builder = TerminalDeployPlanBuilder;
    }

    impl FromValueOpt for TerminalDeployPlan {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeployPlan {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = s.serialize_struct("TerminalDeployPlan", 18)?;
        s.serialize_field("activated_rollout_stages", &self.activated_rollout_stages)?;
        s.serialize_field("created", &self.created)?;
        s.serialize_field("current_rollout_stage", &self.current_rollout_stage)?;
        s.serialize_field("description", &self.description)?;
        s.serialize_field(
            "device_asset_versions_to_install",
            &self.device_asset_versions_to_install,
        )?;
        s.serialize_field("device_assets_to_uninstall", &self.device_assets_to_uninstall)?;
        s.serialize_field("device_deploy_group", &self.device_deploy_group)?;
        s.serialize_field("id", &self.id)?;
        s.serialize_field("install_deploy_statuses", &self.install_deploy_statuses)?;
        s.serialize_field("livemode", &self.livemode)?;
        s.serialize_field("mandatory_update_configuration", &self.mandatory_update_configuration)?;
        s.serialize_field("name", &self.name)?;
        s.serialize_field("preferred_device_assets", &self.preferred_device_assets)?;
        s.serialize_field("rollout_percentages", &self.rollout_percentages)?;
        s.serialize_field("status", &self.status)?;
        s.serialize_field("total_device_count", &self.total_device_count)?;
        s.serialize_field("uninstall_deploy_statuses", &self.uninstall_deploy_statuses)?;

        s.serialize_field("object", "terminal.deploy_plan")?;
        s.end()
    }
}
impl stripe_types::Object for TerminalDeployPlan {
    type Id = stripe_terminal::TerminalDeployPlanId;
    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn into_id(self) -> Self::Id {
        self.id
    }
}
stripe_types::def_id!(TerminalDeployPlanId);
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeployPlanStatus {
    Active,
    Canceled,
    Completed,
    Paused,
    Submitted,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalDeployPlanStatus {
    pub fn as_str(&self) -> &str {
        use TerminalDeployPlanStatus::*;
        match self {
            Active => "active",
            Canceled => "canceled",
            Completed => "completed",
            Paused => "paused",
            Submitted => "submitted",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalDeployPlanStatus {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeployPlanStatus::*;
        match s {
            "active" => Ok(Active),
            "canceled" => Ok(Canceled),
            "completed" => Ok(Completed),
            "paused" => Ok(Paused),
            "submitted" => Ok(Submitted),
            v => {
                tracing::warn!("Unknown value '{}' for enum '{}'", v, "TerminalDeployPlanStatus");
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalDeployPlanStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalDeployPlanStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlanStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalDeployPlanStatus)).finish_non_exhaustive()
    }
}
impl serde::Serialize for TerminalDeployPlanStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalDeployPlanStatus {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalDeployPlanStatus> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(TerminalDeployPlanStatus::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalDeployPlanStatus);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalDeployPlanStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
