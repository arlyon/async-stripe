#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources {
pub card: Option<stripe_shared::PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesCard>,
    /// The type of the underlying funding source.
#[cfg_attr(any(feature = "deserialize", feature = "serialize"), serde(rename = "type"))]
pub type_: Option<PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType>,

}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug
    for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesBuilder {
    card: Option<Option<stripe_shared::PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesCard>>,
type_: Option<Option<PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType>>,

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

    impl Deserialize for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources {
    fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
       Place::new(out)
    }
}

    struct Builder<'a> {
    out: &'a mut Option<PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources>,
    builder: PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesBuilder,
}

    impl Visitor for Place<PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources> {
    fn map(&mut self) -> Result<Box<dyn Map + '_>> {
        Ok(Box::new(Builder {
            out: &mut self.out,
            builder: PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesBuilder::deser_default(),
        }))
    }
}

    impl MapBuilder for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesBuilder {
    type Out = PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources;
    fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
        Ok(match k {
            "card" => Deserialize::begin(&mut self.card),
            "type" => Deserialize::begin(&mut self.type_),
            _ => <dyn Visitor>::ignore(),
        })
    }

    fn deser_default() -> Self {
        Self { card: Some(None),
type_: Some(None),
 }
    }

    fn take_out(&mut self) -> Option<Self::Out> {
        match core::mem::replace(self, Self::deser_default()) {
                Self { card: Some(card),
type_: Some(type_),
 } => Some(Self::Out { card,type_ }),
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

    impl ObjectDeser for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources {
    type Builder = PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesBuilder;
}

    impl FromValueOpt for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSources {
    fn from_value(v: Value) -> Option<Self> {
        stripe_types::miniserde_helpers::from_value_via_deserialize(v)
    }
}
};
/// The type of the underlying funding source.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType
{
    Card,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType {
    pub fn as_str(&self) -> &str {
        use PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType::*;
        match self {
            Card => "card",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType::*;
        match s {
    "card" => Ok(Card),
v => { tracing::warn!("Unknown value '{}' for enum '{}'", v, "PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType"); Ok(Unknown(v.to_owned())) }

        }
    }
}
impl std::fmt::Display for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType)).finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: serde::Serializer {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(
    PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType
);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for PaymentsPrimitivesPaymentRecordsApiResourcePaymentMethodLinkDetailsResourceFundingSourcesType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
