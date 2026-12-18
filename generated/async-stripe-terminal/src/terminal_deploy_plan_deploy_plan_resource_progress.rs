#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeployPlanDeployPlanResourceProgress {
    /// The number of devices on which the asset version was successfully installed.
    pub applied: i64,
    /// The number of devices on which the asset version failed to install.
    pub error: i64,
    /// The number of devices that have not yet checked the Terminal backend for updates.
    pub pending: i64,
    /// The number of devices to which the asset version has been served.
    pub served: i64,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlanDeployPlanResourceProgress {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeployPlanDeployPlanResourceProgress").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeployPlanDeployPlanResourceProgressBuilder {
    applied: Option<i64>,
    error: Option<i64>,
    pending: Option<i64>,
    served: Option<i64>,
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

    impl Deserialize for TerminalDeployPlanDeployPlanResourceProgress {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeployPlanDeployPlanResourceProgress>,
        builder: TerminalDeployPlanDeployPlanResourceProgressBuilder,
    }

    impl Visitor for Place<TerminalDeployPlanDeployPlanResourceProgress> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalDeployPlanDeployPlanResourceProgressBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalDeployPlanDeployPlanResourceProgressBuilder {
        type Out = TerminalDeployPlanDeployPlanResourceProgress;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "applied" => Deserialize::begin(&mut self.applied),
                "error" => Deserialize::begin(&mut self.error),
                "pending" => Deserialize::begin(&mut self.pending),
                "served" => Deserialize::begin(&mut self.served),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { applied: None, error: None, pending: None, served: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    applied: Some(applied),
                    error: Some(error),
                    pending: Some(pending),
                    served: Some(served),
                } => Some(Self::Out { applied, error, pending, served }),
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

    impl ObjectDeser for TerminalDeployPlanDeployPlanResourceProgress {
        type Builder = TerminalDeployPlanDeployPlanResourceProgressBuilder;
    }

    impl FromValueOpt for TerminalDeployPlanDeployPlanResourceProgress {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
