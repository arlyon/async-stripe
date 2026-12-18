#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PaymentMethodDetailsPaymentRecordLink {
        /// Two-letter ISO code representing the funding source country beneath the Link payment.
    /// You could use this attribute to get a sense of international fees.
pub country: Option<String>,
        /// The [funding source group code](https://docs.stripe.com/payments/link/link-payment-methods) applied to this Link payment at confirmation time.
pub funding_source_group: Option<String>,
    /// The underlying funding sources used to fund the Link payment.
pub funding_sources: Option<Vec<stripe_shared::PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources>>,

}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentMethodDetailsPaymentRecordLink {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PaymentMethodDetailsPaymentRecordLink").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PaymentMethodDetailsPaymentRecordLinkBuilder {
    country: Option<Option<String>>,
funding_source_group: Option<Option<String>>,
funding_sources: Option<Option<Vec<stripe_shared::PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources>>>,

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

    impl Deserialize for PaymentMethodDetailsPaymentRecordLink {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<PaymentMethodDetailsPaymentRecordLink>,
        builder: PaymentMethodDetailsPaymentRecordLinkBuilder,
    }

    impl Visitor for Place<PaymentMethodDetailsPaymentRecordLink> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: PaymentMethodDetailsPaymentRecordLinkBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for PaymentMethodDetailsPaymentRecordLinkBuilder {
        type Out = PaymentMethodDetailsPaymentRecordLink;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "country" => Deserialize::begin(&mut self.country),
                "funding_source_group" => Deserialize::begin(&mut self.funding_source_group),
                "funding_sources" => Deserialize::begin(&mut self.funding_sources),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                country: Some(None),
                funding_source_group: Some(None),
                funding_sources: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    country: Some(country),
                    funding_source_group: Some(funding_source_group),
                    funding_sources: Some(funding_sources),
                } => Some(Self::Out { country, funding_source_group, funding_sources }),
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

    impl ObjectDeser for PaymentMethodDetailsPaymentRecordLink {
        type Builder = PaymentMethodDetailsPaymentRecordLinkBuilder;
    }

    impl FromValueOpt for PaymentMethodDetailsPaymentRecordLink {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
