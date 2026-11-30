#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PromotionCodesResourceRestrictions {
    /// Promotion code restrictions defined in each available currency option.
    /// Each key must be a three-letter [ISO currency code](https://www.iso.org/iso-4217-currency-codes.html) and a [supported currency](https://stripe.com/docs/currencies).
    pub currency_options: Option<
        std::collections::HashMap<
            stripe_types::Currency,
            stripe_shared::PromotionCodeCurrencyOption,
        >,
    >,
    /// A Boolean indicating if the Promotion Code should only be redeemed for Customers without any successful payments or invoices.
    pub first_time_transaction: bool,
    /// Minimum amount required to redeem this Promotion Code into a Coupon (e.g., a purchase must be $100 or more to work).
    pub minimum_amount: Option<i64>,
    /// Three-letter [ISO code](https://stripe.com/docs/currencies) for minimum_amount
    pub minimum_amount_currency: Option<stripe_types::Currency>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PromotionCodesResourceRestrictions {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PromotionCodesResourceRestrictions").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PromotionCodesResourceRestrictionsBuilder {
    currency_options: Option<
        Option<
            std::collections::HashMap<
                stripe_types::Currency,
                stripe_shared::PromotionCodeCurrencyOption,
            >,
        >,
    >,
    first_time_transaction: Option<bool>,
    minimum_amount: Option<Option<i64>>,
    minimum_amount_currency: Option<Option<stripe_types::Currency>>,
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

    impl Deserialize for PromotionCodesResourceRestrictions {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<PromotionCodesResourceRestrictions>,
        builder: PromotionCodesResourceRestrictionsBuilder,
    }

    impl Visitor for Place<PromotionCodesResourceRestrictions> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: PromotionCodesResourceRestrictionsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for PromotionCodesResourceRestrictionsBuilder {
        type Out = PromotionCodesResourceRestrictions;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "currency_options" => Deserialize::begin(&mut self.currency_options),
                "first_time_transaction" => Deserialize::begin(&mut self.first_time_transaction),
                "minimum_amount" => Deserialize::begin(&mut self.minimum_amount),
                "minimum_amount_currency" => Deserialize::begin(&mut self.minimum_amount_currency),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                currency_options: Some(None),
                first_time_transaction: None,
                minimum_amount: Some(None),
                minimum_amount_currency: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    currency_options: Some(currency_options),
                    first_time_transaction: Some(first_time_transaction),
                    minimum_amount: Some(minimum_amount),
                    minimum_amount_currency: Some(minimum_amount_currency),
                } => Some(Self::Out {
                    currency_options,
                    first_time_transaction,
                    minimum_amount,
                    minimum_amount_currency,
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

    impl ObjectDeser for PromotionCodesResourceRestrictions {
        type Builder = PromotionCodesResourceRestrictionsBuilder;
    }

    impl FromValueOpt for PromotionCodesResourceRestrictions {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = PromotionCodesResourceRestrictionsBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "currency_options" => b.currency_options = FromValueOpt::from_value(v),
                    "first_time_transaction" => {
                        b.first_time_transaction = FromValueOpt::from_value(v)
                    }
                    "minimum_amount" => b.minimum_amount = FromValueOpt::from_value(v),
                    "minimum_amount_currency" => {
                        b.minimum_amount_currency = FromValueOpt::from_value(v)
                    }
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
