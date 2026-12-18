/// A DeviceAssetVersion defines a unique version of a DeviceAsset.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeviceAssetVersion {
    pub android_apk:
        Option<stripe_terminal::TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk>,
    /// List of compatible device types for this object
    pub compatible_device_types:
        Vec<stripe_terminal::TerminalDeviceAssetVersionCompatibleDeviceTypes>,
    /// Time at which the object was created. Measured in seconds since the Unix epoch.
    pub created: stripe_types::Timestamp,
    /// ID of this object's DeviceAsset
    pub device_asset: String,
    /// ID of the File containing the APK used to create this DeviceAssetVersion.
    pub file: String,
    /// Unique identifier for the object.
    pub id: stripe_terminal::TerminalDeviceAssetVersionId,
    /// If the object exists in live mode, the value is `true`.
    /// Otherwise, the value is `false`, including for objects in a sandbox.
    pub livemode: bool,
    /// The status of this device asset version.
    pub status: TerminalDeviceAssetVersionStatus,
    /// The asset type of the File object used when creating this object
    #[cfg_attr(feature = "deserialize", serde(rename = "type"))]
    pub type_: TerminalDeviceAssetVersionType,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAssetVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeviceAssetVersion").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeviceAssetVersionBuilder {
    android_apk: Option<
        Option<stripe_terminal::TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk>,
    >,
    compatible_device_types:
        Option<Vec<stripe_terminal::TerminalDeviceAssetVersionCompatibleDeviceTypes>>,
    created: Option<stripe_types::Timestamp>,
    device_asset: Option<String>,
    file: Option<String>,
    id: Option<stripe_terminal::TerminalDeviceAssetVersionId>,
    livemode: Option<bool>,
    status: Option<TerminalDeviceAssetVersionStatus>,
    type_: Option<TerminalDeviceAssetVersionType>,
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

    impl Deserialize for TerminalDeviceAssetVersion {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeviceAssetVersion>,
        builder: TerminalDeviceAssetVersionBuilder,
    }

    impl Visitor for Place<TerminalDeviceAssetVersion> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalDeviceAssetVersionBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalDeviceAssetVersionBuilder {
        type Out = TerminalDeviceAssetVersion;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "android_apk" => Deserialize::begin(&mut self.android_apk),
                "compatible_device_types" => Deserialize::begin(&mut self.compatible_device_types),
                "created" => Deserialize::begin(&mut self.created),
                "device_asset" => Deserialize::begin(&mut self.device_asset),
                "file" => Deserialize::begin(&mut self.file),
                "id" => Deserialize::begin(&mut self.id),
                "livemode" => Deserialize::begin(&mut self.livemode),
                "status" => Deserialize::begin(&mut self.status),
                "type" => Deserialize::begin(&mut self.type_),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                android_apk: Some(None),
                compatible_device_types: None,
                created: None,
                device_asset: None,
                file: None,
                id: None,
                livemode: None,
                status: None,
                type_: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    android_apk: Some(android_apk),
                    compatible_device_types: Some(compatible_device_types),
                    created: Some(created),
                    device_asset: Some(device_asset),
                    file: Some(file),
                    id: Some(id),
                    livemode: Some(livemode),
                    status: Some(status),
                    type_: Some(type_),
                } => Some(Self::Out {
                    android_apk,
                    compatible_device_types,
                    created,
                    device_asset,
                    file,
                    id,
                    livemode,
                    status,
                    type_,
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

    impl ObjectDeser for TerminalDeviceAssetVersion {
        type Builder = TerminalDeviceAssetVersionBuilder;
    }

    impl FromValueOpt for TerminalDeviceAssetVersion {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeviceAssetVersion {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = s.serialize_struct("TerminalDeviceAssetVersion", 10)?;
        s.serialize_field("android_apk", &self.android_apk)?;
        s.serialize_field("compatible_device_types", &self.compatible_device_types)?;
        s.serialize_field("created", &self.created)?;
        s.serialize_field("device_asset", &self.device_asset)?;
        s.serialize_field("file", &self.file)?;
        s.serialize_field("id", &self.id)?;
        s.serialize_field("livemode", &self.livemode)?;
        s.serialize_field("status", &self.status)?;
        s.serialize_field("type", &self.type_)?;

        s.serialize_field("object", "terminal.device_asset_version")?;
        s.end()
    }
}
/// The status of this device asset version.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeviceAssetVersionStatus {
    Approved,
    Archived,
    AwaitingReview,
    Rejected,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalDeviceAssetVersionStatus {
    pub fn as_str(&self) -> &str {
        use TerminalDeviceAssetVersionStatus::*;
        match self {
            Approved => "approved",
            Archived => "archived",
            AwaitingReview => "awaiting_review",
            Rejected => "rejected",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalDeviceAssetVersionStatus {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeviceAssetVersionStatus::*;
        match s {
            "approved" => Ok(Approved),
            "archived" => Ok(Archived),
            "awaiting_review" => Ok(AwaitingReview),
            "rejected" => Ok(Rejected),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "TerminalDeviceAssetVersionStatus"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalDeviceAssetVersionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalDeviceAssetVersionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAssetVersionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalDeviceAssetVersionStatus)).finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeviceAssetVersionStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalDeviceAssetVersionStatus {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalDeviceAssetVersionStatus> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(TerminalDeviceAssetVersionStatus::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalDeviceAssetVersionStatus);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalDeviceAssetVersionStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The asset type of the File object used when creating this object
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeviceAssetVersionType {
    AndroidApk,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalDeviceAssetVersionType {
    pub fn as_str(&self) -> &str {
        use TerminalDeviceAssetVersionType::*;
        match self {
            AndroidApk => "android_apk",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalDeviceAssetVersionType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeviceAssetVersionType::*;
        match s {
            "android_apk" => Ok(AndroidApk),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "TerminalDeviceAssetVersionType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalDeviceAssetVersionType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalDeviceAssetVersionType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAssetVersionType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalDeviceAssetVersionType)).finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeviceAssetVersionType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalDeviceAssetVersionType {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalDeviceAssetVersionType> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(TerminalDeviceAssetVersionType::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalDeviceAssetVersionType);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalDeviceAssetVersionType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
impl stripe_types::Object for TerminalDeviceAssetVersion {
    type Id = stripe_terminal::TerminalDeviceAssetVersionId;
    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn into_id(self) -> Self::Id {
        self.id
    }
}
stripe_types::def_id!(TerminalDeviceAssetVersionId);
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeviceAssetVersionCompatibleDeviceTypes {
    StripeS700,
    StripeS700Devkit,
    StripeS710,
    StripeS710Devkit,
    StripeT600,
    StripeT600Devkit,
    VerifoneUx700,
    VerifoneUx700Devkit,
    VerifoneV660p,
    VerifoneV660pDevkit,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalDeviceAssetVersionCompatibleDeviceTypes {
    pub fn as_str(&self) -> &str {
        use TerminalDeviceAssetVersionCompatibleDeviceTypes::*;
        match self {
            StripeS700 => "stripe_s700",
            StripeS700Devkit => "stripe_s700_devkit",
            StripeS710 => "stripe_s710",
            StripeS710Devkit => "stripe_s710_devkit",
            StripeT600 => "stripe_t600",
            StripeT600Devkit => "stripe_t600_devkit",
            VerifoneUx700 => "verifone_ux700",
            VerifoneUx700Devkit => "verifone_ux700_devkit",
            VerifoneV660p => "verifone_v660p",
            VerifoneV660pDevkit => "verifone_v660p_devkit",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalDeviceAssetVersionCompatibleDeviceTypes {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeviceAssetVersionCompatibleDeviceTypes::*;
        match s {
            "stripe_s700" => Ok(StripeS700),
            "stripe_s700_devkit" => Ok(StripeS700Devkit),
            "stripe_s710" => Ok(StripeS710),
            "stripe_s710_devkit" => Ok(StripeS710Devkit),
            "stripe_t600" => Ok(StripeT600),
            "stripe_t600_devkit" => Ok(StripeT600Devkit),
            "verifone_ux700" => Ok(VerifoneUx700),
            "verifone_ux700_devkit" => Ok(VerifoneUx700Devkit),
            "verifone_v660p" => Ok(VerifoneV660p),
            "verifone_v660p_devkit" => Ok(VerifoneV660pDevkit),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "TerminalDeviceAssetVersionCompatibleDeviceTypes"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalDeviceAssetVersionCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalDeviceAssetVersionCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAssetVersionCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalDeviceAssetVersionCompatibleDeviceTypes))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for TerminalDeviceAssetVersionCompatibleDeviceTypes {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalDeviceAssetVersionCompatibleDeviceTypes {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalDeviceAssetVersionCompatibleDeviceTypes> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out =
            Some(TerminalDeviceAssetVersionCompatibleDeviceTypes::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalDeviceAssetVersionCompatibleDeviceTypes);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalDeviceAssetVersionCompatibleDeviceTypes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
