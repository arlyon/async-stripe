/// Mandatory update configuration for a deploy plan.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2 {
    pub deferred: Option<
        stripe_terminal::TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration,
    >,
    /// Configuration for updates that become mandatory immediately.
    #[cfg_attr(
        any(feature = "deserialize", feature = "serialize"),
        serde(default, with = "stripe_types::with_serde_json_opt")
    )]
    pub immediate: Option<miniserde::json::Value>,
    /// Configuration for updates that never become mandatory.
    #[cfg_attr(
        any(feature = "deserialize", feature = "serialize"),
        serde(default, with = "stripe_types::with_serde_json_opt")
    )]
    pub never: Option<miniserde::json::Value>,
    /// The type of mandatory update configuration.
    #[cfg_attr(any(feature = "deserialize", feature = "serialize"), serde(rename = "type"))]
    pub type_: TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Builder {
    deferred: Option<Option<stripe_terminal::TerminalDeployPlanDeployPlanResourceDeferredMandatoryUpdateConfiguration>>,
immediate: Option<Option<miniserde::json::Value>>,
never: Option<Option<miniserde::json::Value>>,
type_: Option<TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type>,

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

    impl Deserialize for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2 {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2>,
        builder: TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Builder,
    }

    impl Visitor for Place<TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Builder::deser_default(),
        }))
        }
    }

    impl MapBuilder for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Builder {
        type Out = TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "deferred" => Deserialize::begin(&mut self.deferred),
                "immediate" => Deserialize::begin(&mut self.immediate),
                "never" => Deserialize::begin(&mut self.never),
                "type" => Deserialize::begin(&mut self.type_),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { deferred: Some(None), immediate: Some(None), never: Some(None), type_: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    deferred: Some(deferred),
                    immediate: Some(immediate),
                    never: Some(never),
                    type_: Some(type_),
                } => Some(Self::Out { deferred, immediate, never, type_ }),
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

    impl ObjectDeser for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2 {
        type Builder = TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Builder;
    }

    impl FromValueOpt for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2 {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
/// The type of mandatory update configuration.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type {
    Deferred,
    Immediate,
    Never,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type {
    pub fn as_str(&self) -> &str {
        use TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type::*;
        match self {
            Deferred => "deferred",
            Immediate => "immediate",
            Never => "never",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type::*;
        match s {
            "deferred" => Ok(Deferred),
            "immediate" => Ok(Immediate),
            "never" => Ok(Never),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(
            TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type
        ))
        .finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize
    for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type
{
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor
    for crate::Place<TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type>
{
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(
            TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type::from_str(s)
                .expect("infallible"),
        );
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(
    TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type
);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de>
    for TerminalDeployPlanDeployPlanResourceMandatoryUpdateConfigurationV2Type
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
