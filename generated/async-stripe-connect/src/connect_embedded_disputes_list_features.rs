#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ConnectEmbeddedDisputesListFeatures {
    /// Whether to allow capturing and cancelling payment intents. This is `true` by default.
    pub capture_payments: bool,
    /// Whether connected accounts can manage destination charges that are created on behalf of them.
    /// This is `false` by default.
    pub destination_on_behalf_of_charge_management: bool,
    /// Whether responding to disputes is enabled, including submitting evidence and accepting disputes.
    /// This is `true` by default.
    pub dispute_management: bool,
    /// Whether sending refunds is enabled. This is `true` by default.
    pub refund_management: bool,
    /// Whether to allow connected accounts to submit disputes using Smart Disputes.
    /// Defaults to the value of `dispute_management`.
    pub smart_disputes_management: bool,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ConnectEmbeddedDisputesListFeatures {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ConnectEmbeddedDisputesListFeatures").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ConnectEmbeddedDisputesListFeaturesBuilder {
    capture_payments: Option<bool>,
    destination_on_behalf_of_charge_management: Option<bool>,
    dispute_management: Option<bool>,
    refund_management: Option<bool>,
    smart_disputes_management: Option<bool>,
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

    impl Deserialize for ConnectEmbeddedDisputesListFeatures {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ConnectEmbeddedDisputesListFeatures>,
        builder: ConnectEmbeddedDisputesListFeaturesBuilder,
    }

    impl Visitor for Place<ConnectEmbeddedDisputesListFeatures> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: ConnectEmbeddedDisputesListFeaturesBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for ConnectEmbeddedDisputesListFeaturesBuilder {
        type Out = ConnectEmbeddedDisputesListFeatures;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "capture_payments" => Deserialize::begin(&mut self.capture_payments),
                "destination_on_behalf_of_charge_management" => {
                    Deserialize::begin(&mut self.destination_on_behalf_of_charge_management)
                }
                "dispute_management" => Deserialize::begin(&mut self.dispute_management),
                "refund_management" => Deserialize::begin(&mut self.refund_management),
                "smart_disputes_management" => {
                    Deserialize::begin(&mut self.smart_disputes_management)
                }
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                capture_payments: None,
                destination_on_behalf_of_charge_management: None,
                dispute_management: None,
                refund_management: None,
                smart_disputes_management: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    capture_payments: Some(capture_payments),
                    destination_on_behalf_of_charge_management:
                        Some(destination_on_behalf_of_charge_management),
                    dispute_management: Some(dispute_management),
                    refund_management: Some(refund_management),
                    smart_disputes_management: Some(smart_disputes_management),
                } => Some(Self::Out {
                    capture_payments,
                    destination_on_behalf_of_charge_management,
                    dispute_management,
                    refund_management,
                    smart_disputes_management,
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

    impl ObjectDeser for ConnectEmbeddedDisputesListFeatures {
        type Builder = ConnectEmbeddedDisputesListFeaturesBuilder;
    }

    impl FromValueOpt for ConnectEmbeddedDisputesListFeatures {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = ConnectEmbeddedDisputesListFeaturesBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "capture_payments" => b.capture_payments = FromValueOpt::from_value(v),
                    "destination_on_behalf_of_charge_management" => {
                        b.destination_on_behalf_of_charge_management = FromValueOpt::from_value(v)
                    }
                    "dispute_management" => b.dispute_management = FromValueOpt::from_value(v),
                    "refund_management" => b.refund_management = FromValueOpt::from_value(v),
                    "smart_disputes_management" => {
                        b.smart_disputes_management = FromValueOpt::from_value(v)
                    }
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
