/// Installation status for an asset version in the deploy plan.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeployPlanDeployPlanResourceInstallationStatus {
    /// Device asset version id this status associated to
    pub device_asset_version: String,
    pub progress: stripe_terminal::TerminalDeployPlanDeployPlanResourceProgress,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlanDeployPlanResourceInstallationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeployPlanDeployPlanResourceInstallationStatus")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeployPlanDeployPlanResourceInstallationStatusBuilder {
    device_asset_version: Option<String>,
    progress: Option<stripe_terminal::TerminalDeployPlanDeployPlanResourceProgress>,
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

    impl Deserialize for TerminalDeployPlanDeployPlanResourceInstallationStatus {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeployPlanDeployPlanResourceInstallationStatus>,
        builder: TerminalDeployPlanDeployPlanResourceInstallationStatusBuilder,
    }

    impl Visitor for Place<TerminalDeployPlanDeployPlanResourceInstallationStatus> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder:
                    TerminalDeployPlanDeployPlanResourceInstallationStatusBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalDeployPlanDeployPlanResourceInstallationStatusBuilder {
        type Out = TerminalDeployPlanDeployPlanResourceInstallationStatus;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "device_asset_version" => Deserialize::begin(&mut self.device_asset_version),
                "progress" => Deserialize::begin(&mut self.progress),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { device_asset_version: None, progress: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    device_asset_version: Some(device_asset_version),
                    progress: Some(progress),
                } => Some(Self::Out { device_asset_version, progress }),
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

    impl ObjectDeser for TerminalDeployPlanDeployPlanResourceInstallationStatus {
        type Builder = TerminalDeployPlanDeployPlanResourceInstallationStatusBuilder;
    }

    impl FromValueOpt for TerminalDeployPlanDeployPlanResourceInstallationStatus {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
