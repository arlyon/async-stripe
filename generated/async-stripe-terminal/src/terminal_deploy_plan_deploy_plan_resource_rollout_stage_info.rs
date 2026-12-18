/// Rollout state info
#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeployPlanDeployPlanResourceRolloutStageInfo {
    /// Time at which the rollout stage completed. Measured in seconds since the Unix epoch.
    pub completed_at: Option<stripe_types::Timestamp>,
    /// Total number of devices in deploy group checking for updates since this stage was activated
    pub connected_device_count: u64,
    /// Total number of devices served for this deploy plan
    pub cumulative_served_device_count: u64,
    /// Percent value of stage from rollout plan
    pub rollout_percent: i64,
    /// Total number of devices in deploy group served updates from this deploy plan since the stage was activated.
    pub served_device_count: u64,
    /// Time at which the rollout stage started. Measured in seconds since the Unix epoch.
    pub started_at: stripe_types::Timestamp,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlanDeployPlanResourceRolloutStageInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeployPlanDeployPlanResourceRolloutStageInfo")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeployPlanDeployPlanResourceRolloutStageInfoBuilder {
    completed_at: Option<Option<stripe_types::Timestamp>>,
    connected_device_count: Option<u64>,
    cumulative_served_device_count: Option<u64>,
    rollout_percent: Option<i64>,
    served_device_count: Option<u64>,
    started_at: Option<stripe_types::Timestamp>,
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

    impl Deserialize for TerminalDeployPlanDeployPlanResourceRolloutStageInfo {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeployPlanDeployPlanResourceRolloutStageInfo>,
        builder: TerminalDeployPlanDeployPlanResourceRolloutStageInfoBuilder,
    }

    impl Visitor for Place<TerminalDeployPlanDeployPlanResourceRolloutStageInfo> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalDeployPlanDeployPlanResourceRolloutStageInfoBuilder::deser_default(
                ),
            }))
        }
    }

    impl MapBuilder for TerminalDeployPlanDeployPlanResourceRolloutStageInfoBuilder {
        type Out = TerminalDeployPlanDeployPlanResourceRolloutStageInfo;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "completed_at" => Deserialize::begin(&mut self.completed_at),
                "connected_device_count" => Deserialize::begin(&mut self.connected_device_count),
                "cumulative_served_device_count" => {
                    Deserialize::begin(&mut self.cumulative_served_device_count)
                }
                "rollout_percent" => Deserialize::begin(&mut self.rollout_percent),
                "served_device_count" => Deserialize::begin(&mut self.served_device_count),
                "started_at" => Deserialize::begin(&mut self.started_at),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                completed_at: Some(None),
                connected_device_count: None,
                cumulative_served_device_count: None,
                rollout_percent: None,
                served_device_count: None,
                started_at: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    completed_at: Some(completed_at),
                    connected_device_count: Some(connected_device_count),
                    cumulative_served_device_count: Some(cumulative_served_device_count),
                    rollout_percent: Some(rollout_percent),
                    served_device_count: Some(served_device_count),
                    started_at: Some(started_at),
                } => Some(Self::Out {
                    completed_at,
                    connected_device_count,
                    cumulative_served_device_count,
                    rollout_percent,
                    served_device_count,
                    started_at,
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

    impl ObjectDeser for TerminalDeployPlanDeployPlanResourceRolloutStageInfo {
        type Builder = TerminalDeployPlanDeployPlanResourceRolloutStageInfoBuilder;
    }

    impl FromValueOpt for TerminalDeployPlanDeployPlanResourceRolloutStageInfo {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
