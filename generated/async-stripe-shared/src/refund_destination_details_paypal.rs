#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct RefundDestinationDetailsPaypal {
    /// For refunds declined by the network, a decline code provided by the network which indicates the reason the refund failed.
    pub network_decline_code: Option<String>,
    /// The reference assigned to the refund.
    pub reference: Option<String>,
    /// Status of the reference on the refund. This can be `pending`, `available` or `unavailable`.
    pub reference_status: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RefundDestinationDetailsPaypal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RefundDestinationDetailsPaypal").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct RefundDestinationDetailsPaypalBuilder {
    network_decline_code: Option<Option<String>>,
    reference: Option<Option<String>>,
    reference_status: Option<Option<String>>,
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

    impl Deserialize for RefundDestinationDetailsPaypal {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<RefundDestinationDetailsPaypal>,
        builder: RefundDestinationDetailsPaypalBuilder,
    }

    impl Visitor for Place<RefundDestinationDetailsPaypal> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: RefundDestinationDetailsPaypalBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for RefundDestinationDetailsPaypalBuilder {
        type Out = RefundDestinationDetailsPaypal;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "network_decline_code" => Deserialize::begin(&mut self.network_decline_code),
                "reference" => Deserialize::begin(&mut self.reference),
                "reference_status" => Deserialize::begin(&mut self.reference_status),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                network_decline_code: Some(None),
                reference: Some(None),
                reference_status: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    network_decline_code: Some(network_decline_code),
                    reference: Some(reference),
                    reference_status: Some(reference_status),
                } => Some(Self::Out { network_decline_code, reference, reference_status }),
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

    impl ObjectDeser for RefundDestinationDetailsPaypal {
        type Builder = RefundDestinationDetailsPaypalBuilder;
    }

    impl FromValueOpt for RefundDestinationDetailsPaypal {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = RefundDestinationDetailsPaypalBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "network_decline_code" => b.network_decline_code = FromValueOpt::from_value(v),
                    "reference" => b.reference = FromValueOpt::from_value(v),
                    "reference_status" => b.reference_status = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
