/// Uninstallation status for an asset in the deploy plan.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeployPlanDeployPlanResourceUninstallationStatus {
    /// Device asset id this status associated to
    pub device_asset: String,
    pub progress: stripe_terminal::TerminalDeployPlanDeployPlanResourceUninstallationStatusProgress,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlanDeployPlanResourceUninstallationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeployPlanDeployPlanResourceUninstallationStatus")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeployPlanDeployPlanResourceUninstallationStatusBuilder {
    device_asset: Option<String>,
    progress:
        Option<stripe_terminal::TerminalDeployPlanDeployPlanResourceUninstallationStatusProgress>,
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

    impl Deserialize for TerminalDeployPlanDeployPlanResourceUninstallationStatus {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeployPlanDeployPlanResourceUninstallationStatus>,
        builder: TerminalDeployPlanDeployPlanResourceUninstallationStatusBuilder,
    }

    impl Visitor for Place<TerminalDeployPlanDeployPlanResourceUninstallationStatus> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder:
                    TerminalDeployPlanDeployPlanResourceUninstallationStatusBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalDeployPlanDeployPlanResourceUninstallationStatusBuilder {
        type Out = TerminalDeployPlanDeployPlanResourceUninstallationStatus;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "device_asset" => Deserialize::begin(&mut self.device_asset),
                "progress" => Deserialize::begin(&mut self.progress),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { device_asset: None, progress: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { device_asset: Some(device_asset), progress: Some(progress) } => {
                    Some(Self::Out { device_asset, progress })
                }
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

    impl ObjectDeser for TerminalDeployPlanDeployPlanResourceUninstallationStatus {
        type Builder = TerminalDeployPlanDeployPlanResourceUninstallationStatusBuilder;
    }

    impl FromValueOpt for TerminalDeployPlanDeployPlanResourceUninstallationStatus {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
