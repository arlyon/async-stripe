/// Configuration for updates that become mandatory at a specified future time.
#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration {
    /// A timestamp (measured in seconds since the Unix epoch) representing when the updates should be enforced.
    pub mandatory_at: stripe_types::Timestamp,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfigurationBuilder {
    mandatory_at: Option<stripe_types::Timestamp>,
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

    impl Deserialize for TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<
            TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration,
        >,
        builder: TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfigurationBuilder,
    }

    impl Visitor for Place<TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfigurationBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder
        for TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfigurationBuilder
    {
        type Out = TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "mandatory_at" => Deserialize::begin(&mut self.mandatory_at),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { mandatory_at: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { mandatory_at: Some(mandatory_at) } => Some(Self::Out { mandatory_at }),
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

    impl ObjectDeser for TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration {
        type Builder =
            TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfigurationBuilder;
    }

    impl FromValueOpt for TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
