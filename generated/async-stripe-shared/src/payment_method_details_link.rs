#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PaymentMethodDetailsLink {
    /// Two-letter ISO code representing the funding source country beneath the Link payment.
    /// You could use this attribute to get a sense of international fees.
    pub country: Option<String>,
    /// The [funding source group code](https://docs.stripe.com/payments/link/link-payment-methods) applied to this Link payment at confirmation time.
    pub funding_source_group: Option<String>,
    /// Details about the funding sources used for this Link payment.
    pub funding_sources: Option<Vec<stripe_shared::PaymentMethodDetailsLinkFundingSource>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentMethodDetailsLink {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PaymentMethodDetailsLink").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PaymentMethodDetailsLinkBuilder {
    country: Option<Option<String>>,
    funding_source_group: Option<Option<String>>,
    funding_sources: Option<Option<Vec<stripe_shared::PaymentMethodDetailsLinkFundingSource>>>,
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

    impl Deserialize for PaymentMethodDetailsLink {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<PaymentMethodDetailsLink>,
        builder: PaymentMethodDetailsLinkBuilder,
    }

    impl Visitor for Place<PaymentMethodDetailsLink> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: PaymentMethodDetailsLinkBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for PaymentMethodDetailsLinkBuilder {
        type Out = PaymentMethodDetailsLink;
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

    impl ObjectDeser for PaymentMethodDetailsLink {
        type Builder = PaymentMethodDetailsLinkBuilder;
    }

    impl FromValueOpt for PaymentMethodDetailsLink {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = PaymentMethodDetailsLinkBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "country" => b.country = FromValueOpt::from_value(v),
                    "funding_source_group" => b.funding_source_group = FromValueOpt::from_value(v),
                    "funding_sources" => b.funding_sources = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
