/// A Reader represents a physical device for accepting payment details.
///
/// Related guide: [Connecting to a reader](https://docs.stripe.com/terminal/payments/connect-reader)
///
/// For more details see <<https://stripe.com/docs/api/terminal/readers/object>>.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalReader {
    /// The most recent action performed by the reader.
    pub action: Option<stripe_terminal::TerminalReaderReaderResourceReaderAction>,
    /// Details about the last deployment for this Reader.
    pub deployment_details: Option<stripe_terminal::TerminalReaderReaderResourceDeploymentDetails>,
    /// The DeviceDeployGroup which this reader belongs to.
    pub device_deploy_group:
        Option<stripe_types::Expandable<stripe_terminal::TerminalDeviceDeployGroup>>,
    /// The current software version of the reader.
    pub device_sw_version: Option<String>,
    /// Device type of the reader.
    pub device_type: stripe_terminal::TerminalReaderDeviceType,
    /// Unique identifier for the object.
    pub id: stripe_terminal::TerminalReaderId,
    /// The local IP address of the reader.
    pub ip_address: Option<String>,
    /// Custom label given to the reader for easier identification.
    pub label: String,
    /// The last time this reader reported to Stripe backend. Measured in seconds since the Unix epoch.
    pub last_reported_at: Option<stripe_types::Timestamp>,
    /// The last time this reader reported to Stripe backend.
    /// Timestamp is measured in milliseconds since the Unix epoch.
    /// Unlike most other Stripe timestamp fields which use seconds, this field uses milliseconds.
    pub last_seen_at: Option<stripe_types::Timestamp>,
    /// If the object exists in live mode, the value is `true`.
    /// Otherwise, the value is `false`, including for objects in a sandbox.
    pub livemode: bool,
    /// The location identifier of the reader.
    pub location: Option<stripe_types::Expandable<stripe_terminal::TerminalLocation>>,
    /// Set of [key-value pairs](https://docs.stripe.com/api/metadata) that you can attach to an object.
    /// This can be useful for storing additional information about the object in a structured format.
    pub metadata: std::collections::HashMap<String, String>,
    /// Serial number of the reader.
    pub serial_number: String,
    /// A description of software versions on this reader.
    pub software: Option<stripe_terminal::TerminalReaderReaderResourceSoftware>,
    /// The networking status of the reader.
    /// This value is `null` for mobile readers.
    /// We do not recommend using this field in flows that may block taking payments.
    pub status: Option<stripe_terminal::TerminalReaderStatus>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalReader {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalReader").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalReaderBuilder {
    action: Option<Option<stripe_terminal::TerminalReaderReaderResourceReaderAction>>,
    deployment_details:
        Option<Option<stripe_terminal::TerminalReaderReaderResourceDeploymentDetails>>,
    device_deploy_group:
        Option<Option<stripe_types::Expandable<stripe_terminal::TerminalDeviceDeployGroup>>>,
    device_sw_version: Option<Option<String>>,
    device_type: Option<stripe_terminal::TerminalReaderDeviceType>,
    id: Option<stripe_terminal::TerminalReaderId>,
    ip_address: Option<Option<String>>,
    label: Option<String>,
    last_reported_at: Option<Option<stripe_types::Timestamp>>,
    last_seen_at: Option<Option<stripe_types::Timestamp>>,
    livemode: Option<bool>,
    location: Option<Option<stripe_types::Expandable<stripe_terminal::TerminalLocation>>>,
    metadata: Option<std::collections::HashMap<String, String>>,
    serial_number: Option<String>,
    software: Option<Option<stripe_terminal::TerminalReaderReaderResourceSoftware>>,
    status: Option<Option<stripe_terminal::TerminalReaderStatus>>,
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

    impl Deserialize for TerminalReader {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalReader>,
        builder: TerminalReaderBuilder,
    }

    impl Visitor for Place<TerminalReader> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalReaderBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalReaderBuilder {
        type Out = TerminalReader;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "action" => Deserialize::begin(&mut self.action),
                "deployment_details" => Deserialize::begin(&mut self.deployment_details),
                "device_deploy_group" => Deserialize::begin(&mut self.device_deploy_group),
                "device_sw_version" => Deserialize::begin(&mut self.device_sw_version),
                "device_type" => Deserialize::begin(&mut self.device_type),
                "id" => Deserialize::begin(&mut self.id),
                "ip_address" => Deserialize::begin(&mut self.ip_address),
                "label" => Deserialize::begin(&mut self.label),
                "last_reported_at" => Deserialize::begin(&mut self.last_reported_at),
                "last_seen_at" => Deserialize::begin(&mut self.last_seen_at),
                "livemode" => Deserialize::begin(&mut self.livemode),
                "location" => Deserialize::begin(&mut self.location),
                "metadata" => Deserialize::begin(&mut self.metadata),
                "serial_number" => Deserialize::begin(&mut self.serial_number),
                "software" => Deserialize::begin(&mut self.software),
                "status" => Deserialize::begin(&mut self.status),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                action: Some(None),
                deployment_details: Some(None),
                device_deploy_group: Some(None),
                device_sw_version: Some(None),
                device_type: None,
                id: None,
                ip_address: Some(None),
                label: None,
                last_reported_at: Some(None),
                last_seen_at: Some(None),
                livemode: None,
                location: Some(None),
                metadata: None,
                serial_number: None,
                software: Some(None),
                status: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    action: Some(action),
                    deployment_details: Some(deployment_details),
                    device_deploy_group: Some(device_deploy_group),
                    device_sw_version: Some(device_sw_version),
                    device_type: Some(device_type),
                    id: Some(id),
                    ip_address: Some(ip_address),
                    label: Some(label),
                    last_reported_at: Some(last_reported_at),
                    last_seen_at: Some(last_seen_at),
                    livemode: Some(livemode),
                    location: Some(location),
                    metadata: Some(metadata),
                    serial_number: Some(serial_number),
                    software: Some(software),
                    status: Some(status),
                } => Some(Self::Out {
                    action,
                    deployment_details,
                    device_deploy_group,
                    device_sw_version,
                    device_type,
                    id,
                    ip_address,
                    label,
                    last_reported_at,
                    last_seen_at,
                    livemode,
                    location,
                    metadata,
                    serial_number,
                    software,
                    status,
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

    impl ObjectDeser for TerminalReader {
        type Builder = TerminalReaderBuilder;
    }

    impl FromValueOpt for TerminalReader {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalReader {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = s.serialize_struct("TerminalReader", 17)?;
        s.serialize_field("action", &self.action)?;
        s.serialize_field("deployment_details", &self.deployment_details)?;
        s.serialize_field("device_deploy_group", &self.device_deploy_group)?;
        s.serialize_field("device_sw_version", &self.device_sw_version)?;
        s.serialize_field("device_type", &self.device_type)?;
        s.serialize_field("id", &self.id)?;
        s.serialize_field("ip_address", &self.ip_address)?;
        s.serialize_field("label", &self.label)?;
        s.serialize_field("last_reported_at", &self.last_reported_at)?;
        s.serialize_field("last_seen_at", &self.last_seen_at)?;
        s.serialize_field("livemode", &self.livemode)?;
        s.serialize_field("location", &self.location)?;
        s.serialize_field("metadata", &self.metadata)?;
        s.serialize_field("serial_number", &self.serial_number)?;
        s.serialize_field("software", &self.software)?;
        s.serialize_field("status", &self.status)?;

        s.serialize_field("object", "terminal.reader")?;
        s.end()
    }
}
impl stripe_types::Object for TerminalReader {
    type Id = stripe_terminal::TerminalReaderId;
    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn into_id(self) -> Self::Id {
        self.id
    }
}
stripe_types::def_id!(TerminalReaderId);
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalReaderDeviceType {
    BbposChipper2x,
    BbposWisepad3,
    BbposWiseposE,
    MobilePhoneReader,
    SimulatedStripeS700,
    SimulatedStripeS710,
    SimulatedStripeT600,
    SimulatedVerifoneM425,
    SimulatedVerifoneP630,
    SimulatedVerifoneUx700,
    SimulatedVerifoneV660p,
    SimulatedWiseposE,
    StripeM2,
    StripeS700,
    StripeS700Devkit,
    StripeS710,
    StripeS710Devkit,
    StripeT600,
    StripeT600Devkit,
    VerifoneP400,
    VerifoneM425,
    VerifoneP630,
    VerifoneUx700,
    VerifoneUx700Devkit,
    VerifoneV660p,
    VerifoneV660pDevkit,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalReaderDeviceType {
    pub fn as_str(&self) -> &str {
        use TerminalReaderDeviceType::*;
        match self {
            BbposChipper2x => "bbpos_chipper2x",
            BbposWisepad3 => "bbpos_wisepad3",
            BbposWiseposE => "bbpos_wisepos_e",
            MobilePhoneReader => "mobile_phone_reader",
            SimulatedStripeS700 => "simulated_stripe_s700",
            SimulatedStripeS710 => "simulated_stripe_s710",
            SimulatedStripeT600 => "simulated_stripe_t600",
            SimulatedVerifoneM425 => "simulated_verifone_m425",
            SimulatedVerifoneP630 => "simulated_verifone_p630",
            SimulatedVerifoneUx700 => "simulated_verifone_ux700",
            SimulatedVerifoneV660p => "simulated_verifone_v660p",
            SimulatedWiseposE => "simulated_wisepos_e",
            StripeM2 => "stripe_m2",
            StripeS700 => "stripe_s700",
            StripeS700Devkit => "stripe_s700_devkit",
            StripeS710 => "stripe_s710",
            StripeS710Devkit => "stripe_s710_devkit",
            StripeT600 => "stripe_t600",
            StripeT600Devkit => "stripe_t600_devkit",
            VerifoneP400 => "verifone_P400",
            VerifoneM425 => "verifone_m425",
            VerifoneP630 => "verifone_p630",
            VerifoneUx700 => "verifone_ux700",
            VerifoneUx700Devkit => "verifone_ux700_devkit",
            VerifoneV660p => "verifone_v660p",
            VerifoneV660pDevkit => "verifone_v660p_devkit",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalReaderDeviceType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalReaderDeviceType::*;
        match s {
            "bbpos_chipper2x" => Ok(BbposChipper2x),
            "bbpos_wisepad3" => Ok(BbposWisepad3),
            "bbpos_wisepos_e" => Ok(BbposWiseposE),
            "mobile_phone_reader" => Ok(MobilePhoneReader),
            "simulated_stripe_s700" => Ok(SimulatedStripeS700),
            "simulated_stripe_s710" => Ok(SimulatedStripeS710),
            "simulated_stripe_t600" => Ok(SimulatedStripeT600),
            "simulated_verifone_m425" => Ok(SimulatedVerifoneM425),
            "simulated_verifone_p630" => Ok(SimulatedVerifoneP630),
            "simulated_verifone_ux700" => Ok(SimulatedVerifoneUx700),
            "simulated_verifone_v660p" => Ok(SimulatedVerifoneV660p),
            "simulated_wisepos_e" => Ok(SimulatedWiseposE),
            "stripe_m2" => Ok(StripeM2),
            "stripe_s700" => Ok(StripeS700),
            "stripe_s700_devkit" => Ok(StripeS700Devkit),
            "stripe_s710" => Ok(StripeS710),
            "stripe_s710_devkit" => Ok(StripeS710Devkit),
            "stripe_t600" => Ok(StripeT600),
            "stripe_t600_devkit" => Ok(StripeT600Devkit),
            "verifone_P400" => Ok(VerifoneP400),
            "verifone_m425" => Ok(VerifoneM425),
            "verifone_p630" => Ok(VerifoneP630),
            "verifone_ux700" => Ok(VerifoneUx700),
            "verifone_ux700_devkit" => Ok(VerifoneUx700Devkit),
            "verifone_v660p" => Ok(VerifoneV660p),
            "verifone_v660p_devkit" => Ok(VerifoneV660pDevkit),
            v => {
                tracing::warn!("Unknown value '{}' for enum '{}'", v, "TerminalReaderDeviceType");
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalReaderDeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalReaderDeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalReaderDeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalReaderDeviceType)).finish_non_exhaustive()
    }
}
impl serde::Serialize for TerminalReaderDeviceType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalReaderDeviceType {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalReaderDeviceType> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(TerminalReaderDeviceType::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalReaderDeviceType);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalReaderDeviceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalReaderStatus {
    Offline,
    Online,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalReaderStatus {
    pub fn as_str(&self) -> &str {
        use TerminalReaderStatus::*;
        match self {
            Offline => "offline",
            Online => "online",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalReaderStatus {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalReaderStatus::*;
        match s {
            "offline" => Ok(Offline),
            "online" => Ok(Online),
            v => {
                tracing::warn!("Unknown value '{}' for enum '{}'", v, "TerminalReaderStatus");
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalReaderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalReaderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalReaderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalReaderStatus)).finish_non_exhaustive()
    }
}
impl serde::Serialize for TerminalReaderStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalReaderStatus {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalReaderStatus> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(TerminalReaderStatus::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalReaderStatus);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalReaderStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
