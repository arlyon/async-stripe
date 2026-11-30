#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct InvoicesResourcePretaxCreditAmount {
    /// The amount, in cents (or local equivalent), of the pretax credit amount.
    pub amount: i64,
    /// The credit balance transaction that was applied to get this pretax credit amount.
    pub credit_balance_transaction:
        Option<stripe_types::Expandable<stripe_shared::BillingCreditBalanceTransaction>>,
    /// The discount that was applied to get this pretax credit amount.
    pub discount: Option<stripe_types::Expandable<stripe_shared::Discount>>,
    /// Type of the pretax credit amount referenced.
    #[cfg_attr(any(feature = "deserialize", feature = "serialize"), serde(rename = "type"))]
    pub type_: InvoicesResourcePretaxCreditAmountType,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for InvoicesResourcePretaxCreditAmount {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("InvoicesResourcePretaxCreditAmount").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct InvoicesResourcePretaxCreditAmountBuilder {
    amount: Option<i64>,
    credit_balance_transaction:
        Option<Option<stripe_types::Expandable<stripe_shared::BillingCreditBalanceTransaction>>>,
    discount: Option<Option<stripe_types::Expandable<stripe_shared::Discount>>>,
    type_: Option<InvoicesResourcePretaxCreditAmountType>,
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

    impl Deserialize for InvoicesResourcePretaxCreditAmount {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<InvoicesResourcePretaxCreditAmount>,
        builder: InvoicesResourcePretaxCreditAmountBuilder,
    }

    impl Visitor for Place<InvoicesResourcePretaxCreditAmount> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: InvoicesResourcePretaxCreditAmountBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for InvoicesResourcePretaxCreditAmountBuilder {
        type Out = InvoicesResourcePretaxCreditAmount;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "amount" => Deserialize::begin(&mut self.amount),
                "credit_balance_transaction" => {
                    Deserialize::begin(&mut self.credit_balance_transaction)
                }
                "discount" => Deserialize::begin(&mut self.discount),
                "type" => Deserialize::begin(&mut self.type_),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                amount: None,
                credit_balance_transaction: Some(None),
                discount: Some(None),
                type_: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    amount: Some(amount),
                    credit_balance_transaction: Some(credit_balance_transaction),
                    discount: Some(discount),
                    type_: Some(type_),
                } => Some(Self::Out { amount, credit_balance_transaction, discount, type_ }),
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

    impl ObjectDeser for InvoicesResourcePretaxCreditAmount {
        type Builder = InvoicesResourcePretaxCreditAmountBuilder;
    }

    impl FromValueOpt for InvoicesResourcePretaxCreditAmount {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = InvoicesResourcePretaxCreditAmountBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "amount" => b.amount = FromValueOpt::from_value(v),
                    "credit_balance_transaction" => {
                        b.credit_balance_transaction = FromValueOpt::from_value(v)
                    }
                    "discount" => b.discount = FromValueOpt::from_value(v),
                    "type" => b.type_ = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
/// Type of the pretax credit amount referenced.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum InvoicesResourcePretaxCreditAmountType {
    CreditBalanceTransaction,
    Discount,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl InvoicesResourcePretaxCreditAmountType {
    pub fn as_str(&self) -> &str {
        use InvoicesResourcePretaxCreditAmountType::*;
        match self {
            CreditBalanceTransaction => "credit_balance_transaction",
            Discount => "discount",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for InvoicesResourcePretaxCreditAmountType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use InvoicesResourcePretaxCreditAmountType::*;
        match s {
            "credit_balance_transaction" => Ok(CreditBalanceTransaction),
            "discount" => Ok(Discount),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "InvoicesResourcePretaxCreditAmountType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for InvoicesResourcePretaxCreditAmountType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for InvoicesResourcePretaxCreditAmountType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for InvoicesResourcePretaxCreditAmountType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(InvoicesResourcePretaxCreditAmountType)).finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for InvoicesResourcePretaxCreditAmountType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for InvoicesResourcePretaxCreditAmountType {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<InvoicesResourcePretaxCreditAmountType> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(InvoicesResourcePretaxCreditAmountType::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(InvoicesResourcePretaxCreditAmountType);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for InvoicesResourcePretaxCreditAmountType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
