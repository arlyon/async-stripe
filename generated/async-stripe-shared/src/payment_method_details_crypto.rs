#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PaymentMethodDetailsCrypto {
    /// The wallet address of the customer.
    pub buyer_address: Option<String>,
    /// The blockchain network that the transaction was sent on.
    pub network: Option<PaymentMethodDetailsCryptoNetwork>,
    /// The token currency that the transaction was sent with.
    pub token_currency: Option<PaymentMethodDetailsCryptoTokenCurrency>,
    /// The blockchain transaction hash of the crypto payment.
    pub transaction_hash: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentMethodDetailsCrypto {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PaymentMethodDetailsCrypto").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PaymentMethodDetailsCryptoBuilder {
    buyer_address: Option<Option<String>>,
    network: Option<Option<PaymentMethodDetailsCryptoNetwork>>,
    token_currency: Option<Option<PaymentMethodDetailsCryptoTokenCurrency>>,
    transaction_hash: Option<Option<String>>,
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

    impl Deserialize for PaymentMethodDetailsCrypto {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<PaymentMethodDetailsCrypto>,
        builder: PaymentMethodDetailsCryptoBuilder,
    }

    impl Visitor for Place<PaymentMethodDetailsCrypto> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: PaymentMethodDetailsCryptoBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for PaymentMethodDetailsCryptoBuilder {
        type Out = PaymentMethodDetailsCrypto;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "buyer_address" => Deserialize::begin(&mut self.buyer_address),
                "network" => Deserialize::begin(&mut self.network),
                "token_currency" => Deserialize::begin(&mut self.token_currency),
                "transaction_hash" => Deserialize::begin(&mut self.transaction_hash),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                buyer_address: Some(None),
                network: Some(None),
                token_currency: Some(None),
                transaction_hash: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    buyer_address: Some(buyer_address),
                    network: Some(network),
                    token_currency: Some(token_currency),
                    transaction_hash: Some(transaction_hash),
                } => Some(Self::Out { buyer_address, network, token_currency, transaction_hash }),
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

    impl ObjectDeser for PaymentMethodDetailsCrypto {
        type Builder = PaymentMethodDetailsCryptoBuilder;
    }

    impl FromValueOpt for PaymentMethodDetailsCrypto {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = PaymentMethodDetailsCryptoBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "buyer_address" => b.buyer_address = FromValueOpt::from_value(v),
                    "network" => b.network = FromValueOpt::from_value(v),
                    "token_currency" => b.token_currency = FromValueOpt::from_value(v),
                    "transaction_hash" => b.transaction_hash = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
/// The blockchain network that the transaction was sent on.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum PaymentMethodDetailsCryptoNetwork {
    Base,
    Ethereum,
    Polygon,
    Solana,
    Sui,
    Tempo,
    Tron,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl PaymentMethodDetailsCryptoNetwork {
    pub fn as_str(&self) -> &str {
        use PaymentMethodDetailsCryptoNetwork::*;
        match self {
            Base => "base",
            Ethereum => "ethereum",
            Polygon => "polygon",
            Solana => "solana",
            Sui => "sui",
            Tempo => "tempo",
            Tron => "tron",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for PaymentMethodDetailsCryptoNetwork {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use PaymentMethodDetailsCryptoNetwork::*;
        match s {
            "base" => Ok(Base),
            "ethereum" => Ok(Ethereum),
            "polygon" => Ok(Polygon),
            "solana" => Ok(Solana),
            "sui" => Ok(Sui),
            "tempo" => Ok(Tempo),
            "tron" => Ok(Tron),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "PaymentMethodDetailsCryptoNetwork"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for PaymentMethodDetailsCryptoNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for PaymentMethodDetailsCryptoNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentMethodDetailsCryptoNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(PaymentMethodDetailsCryptoNetwork)).finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for PaymentMethodDetailsCryptoNetwork {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for PaymentMethodDetailsCryptoNetwork {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<PaymentMethodDetailsCryptoNetwork> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(PaymentMethodDetailsCryptoNetwork::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(PaymentMethodDetailsCryptoNetwork);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for PaymentMethodDetailsCryptoNetwork {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The token currency that the transaction was sent with.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum PaymentMethodDetailsCryptoTokenCurrency {
    Ousd,
    PhantomCash,
    Usdc,
    Usdg,
    Usdp,
    Usdsui,
    Usdt,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl PaymentMethodDetailsCryptoTokenCurrency {
    pub fn as_str(&self) -> &str {
        use PaymentMethodDetailsCryptoTokenCurrency::*;
        match self {
            Ousd => "ousd",
            PhantomCash => "phantom_cash",
            Usdc => "usdc",
            Usdg => "usdg",
            Usdp => "usdp",
            Usdsui => "usdsui",
            Usdt => "usdt",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for PaymentMethodDetailsCryptoTokenCurrency {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use PaymentMethodDetailsCryptoTokenCurrency::*;
        match s {
            "ousd" => Ok(Ousd),
            "phantom_cash" => Ok(PhantomCash),
            "usdc" => Ok(Usdc),
            "usdg" => Ok(Usdg),
            "usdp" => Ok(Usdp),
            "usdsui" => Ok(Usdsui),
            "usdt" => Ok(Usdt),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "PaymentMethodDetailsCryptoTokenCurrency"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for PaymentMethodDetailsCryptoTokenCurrency {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for PaymentMethodDetailsCryptoTokenCurrency {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentMethodDetailsCryptoTokenCurrency {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(PaymentMethodDetailsCryptoTokenCurrency)).finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for PaymentMethodDetailsCryptoTokenCurrency {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for PaymentMethodDetailsCryptoTokenCurrency {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<PaymentMethodDetailsCryptoTokenCurrency> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(PaymentMethodDetailsCryptoTokenCurrency::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(PaymentMethodDetailsCryptoTokenCurrency);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for PaymentMethodDetailsCryptoTokenCurrency {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
