#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview {
    /// Optional instructions and test credentials for the app reviewer to complete review
    pub instructions: Option<String>,
    /// Current P2PE compliance status.
    pub p2pe_compliance_status:
        TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewBuilder {
    instructions: Option<Option<String>>,
    p2pe_compliance_status:
        Option<TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus>,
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

    impl Deserialize for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview>,
        builder: TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewBuilder,
    }

    impl Visitor for Place<TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewBuilder {
        type Out = TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "instructions" => Deserialize::begin(&mut self.instructions),
                "p2pe_compliance_status" => Deserialize::begin(&mut self.p2pe_compliance_status),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { instructions: Some(None), p2pe_compliance_status: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    instructions: Some(instructions),
                    p2pe_compliance_status: Some(p2pe_compliance_status),
                } => Some(Self::Out { instructions, p2pe_compliance_status }),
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

    impl ObjectDeser for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview {
        type Builder = TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewBuilder;
    }

    impl FromValueOpt for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
/// Current P2PE compliance status.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus {
    Compliant,
    NonCompliant,
    Unverified,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus {
    pub fn as_str(&self) -> &str {
        use TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus::*;
        match self {
            Compliant => "compliant",
            NonCompliant => "non_compliant",
            Unverified => "unverified",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr
    for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
{
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus::*;
        match s {
            "compliant" => Ok(Compliant),
            "non_compliant" => Ok(NonCompliant),
            "unverified" => Ok(Unverified),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display
    for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug
    for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug
    for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(
            TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
        ))
        .finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize
    for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize
    for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
{
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor
    for crate::Place<
        TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus,
    >
{
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(
    TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de>
    for TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReviewP2peComplianceStatus
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
