#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails {
    /// ACH return details.
    pub ach: Option<stripe_treasury::TreasurySharedResourceFailureDetailsAch>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetailsBuilder {
    ach: Option<Option<stripe_treasury::TreasurySharedResourceFailureDetailsAch>>,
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

    impl Deserialize for TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails>,
        builder: TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetailsBuilder,
    }

    impl Visitor for Place<TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetailsBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder for TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetailsBuilder {
        type Out = TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "ach" => Deserialize::begin(&mut self.ach),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { ach: Some(None) }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { ach: Some(ach) } => Some(Self::Out { ach }),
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

    impl ObjectDeser for TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails {
        type Builder = TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetailsBuilder;
    }

    impl FromValueOpt for TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetails {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = TreasuryInboundTransfersResourceFailureDetailsResourceNetworkDetailsBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "ach" => b.ach = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
