#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct BalanceSettingsResourcePayments {
    /// A Boolean indicating if Stripe should try to reclaim negative balances from an attached bank account.
    /// See [Understanding Connect account balances](/connect/account-balances) for details.
    /// The default value is `false` when [controller.requirement_collection](/api/accounts/object#account_object-controller-requirement_collection) is `application`, which includes Custom accounts, otherwise `true`.
    pub debit_negative_balances: Option<bool>,
    /// The default settlement currency for the account.
    pub default_settlement_currency: stripe_types::Currency,
    /// Settings specific to the account's payouts.
    pub payouts: Option<stripe_core::BalanceSettingsResourcePayouts>,
    /// A hash of settlement currencies and their states.
    /// Each key is an ISO 4217 currency code, and the value is one of `enabled`, `disabled`, or `restricted_by_application`.
    pub settlement_currencies: Option<
        std::collections::HashMap<String, BalanceSettingsResourcePaymentsSettlementCurrencies>,
    >,
    pub settlement_timing: stripe_core::BalanceSettingsResourceSettlementTiming,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for BalanceSettingsResourcePayments {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("BalanceSettingsResourcePayments").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct BalanceSettingsResourcePaymentsBuilder {
    debit_negative_balances: Option<Option<bool>>,
    default_settlement_currency: Option<stripe_types::Currency>,
    payouts: Option<Option<stripe_core::BalanceSettingsResourcePayouts>>,
    settlement_currencies: Option<
        Option<
            std::collections::HashMap<String, BalanceSettingsResourcePaymentsSettlementCurrencies>,
        >,
    >,
    settlement_timing: Option<stripe_core::BalanceSettingsResourceSettlementTiming>,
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

    impl Deserialize for BalanceSettingsResourcePayments {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<BalanceSettingsResourcePayments>,
        builder: BalanceSettingsResourcePaymentsBuilder,
    }

    impl Visitor for Place<BalanceSettingsResourcePayments> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: BalanceSettingsResourcePaymentsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for BalanceSettingsResourcePaymentsBuilder {
        type Out = BalanceSettingsResourcePayments;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "debit_negative_balances" => Deserialize::begin(&mut self.debit_negative_balances),
                "default_settlement_currency" => {
                    Deserialize::begin(&mut self.default_settlement_currency)
                }
                "payouts" => Deserialize::begin(&mut self.payouts),
                "settlement_currencies" => Deserialize::begin(&mut self.settlement_currencies),
                "settlement_timing" => Deserialize::begin(&mut self.settlement_timing),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                debit_negative_balances: Some(None),
                default_settlement_currency: None,
                payouts: Some(None),
                settlement_currencies: Some(None),
                settlement_timing: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    debit_negative_balances: Some(debit_negative_balances),
                    default_settlement_currency: Some(default_settlement_currency),
                    payouts: Some(payouts),
                    settlement_currencies: Some(settlement_currencies),
                    settlement_timing: Some(settlement_timing),
                } => Some(Self::Out {
                    debit_negative_balances,
                    default_settlement_currency,
                    payouts,
                    settlement_currencies,
                    settlement_timing,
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

    impl ObjectDeser for BalanceSettingsResourcePayments {
        type Builder = BalanceSettingsResourcePaymentsBuilder;
    }

    impl FromValueOpt for BalanceSettingsResourcePayments {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
/// A hash of settlement currencies and their states.
/// Each key is an ISO 4217 currency code, and the value is one of `enabled`, `disabled`, or `restricted_by_application`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum BalanceSettingsResourcePaymentsSettlementCurrencies {
    Disabled,
    Enabled,
    RestrictedByApplication,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl BalanceSettingsResourcePaymentsSettlementCurrencies {
    pub fn as_str(&self) -> &str {
        use BalanceSettingsResourcePaymentsSettlementCurrencies::*;
        match self {
            Disabled => "disabled",
            Enabled => "enabled",
            RestrictedByApplication => "restricted_by_application",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for BalanceSettingsResourcePaymentsSettlementCurrencies {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use BalanceSettingsResourcePaymentsSettlementCurrencies::*;
        match s {
            "disabled" => Ok(Disabled),
            "enabled" => Ok(Enabled),
            "restricted_by_application" => Ok(RestrictedByApplication),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "BalanceSettingsResourcePaymentsSettlementCurrencies"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for BalanceSettingsResourcePaymentsSettlementCurrencies {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for BalanceSettingsResourcePaymentsSettlementCurrencies {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for BalanceSettingsResourcePaymentsSettlementCurrencies {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(BalanceSettingsResourcePaymentsSettlementCurrencies))
            .finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for BalanceSettingsResourcePaymentsSettlementCurrencies {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for BalanceSettingsResourcePaymentsSettlementCurrencies {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<BalanceSettingsResourcePaymentsSettlementCurrencies> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(
            BalanceSettingsResourcePaymentsSettlementCurrencies::from_str(s).expect("infallible"),
        );
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(BalanceSettingsResourcePaymentsSettlementCurrencies);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for BalanceSettingsResourcePaymentsSettlementCurrencies {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
