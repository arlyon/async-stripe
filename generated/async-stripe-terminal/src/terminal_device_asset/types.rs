/// A DeviceAsset includes metadata to define an asset class for a device.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeviceAsset {
    pub android_apk: Option<stripe_terminal::TerminalDeviceAssetDeviceAssetResourceAndroidApk>,
    /// Time at which the object was created. Measured in seconds since the Unix epoch.
    pub created: stripe_types::Timestamp,
    /// Unique identifier for the object.
    pub id: stripe_terminal::TerminalDeviceAssetId,
    /// If the object exists in live mode, the value is `true`.
    /// Otherwise, the value is `false`, including for objects in a sandbox.
    pub livemode: bool,
    /// Name of this device asset
    pub name: String,
    /// Status of this device asset
    pub status: TerminalDeviceAssetStatus,
    /// Type of this device asset
    #[cfg_attr(feature = "deserialize", serde(rename = "type"))]
    pub type_: stripe_terminal::TerminalDeviceAssetType,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeviceAsset").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeviceAssetBuilder {
    android_apk: Option<Option<stripe_terminal::TerminalDeviceAssetDeviceAssetResourceAndroidApk>>,
    created: Option<stripe_types::Timestamp>,
    id: Option<stripe_terminal::TerminalDeviceAssetId>,
    livemode: Option<bool>,
    name: Option<String>,
    status: Option<TerminalDeviceAssetStatus>,
    type_: Option<stripe_terminal::TerminalDeviceAssetType>,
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

    impl Deserialize for TerminalDeviceAsset {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeviceAsset>,
        builder: TerminalDeviceAssetBuilder,
    }

    impl Visitor for Place<TerminalDeviceAsset> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalDeviceAssetBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalDeviceAssetBuilder {
        type Out = TerminalDeviceAsset;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "android_apk" => Deserialize::begin(&mut self.android_apk),
                "created" => Deserialize::begin(&mut self.created),
                "id" => Deserialize::begin(&mut self.id),
                "livemode" => Deserialize::begin(&mut self.livemode),
                "name" => Deserialize::begin(&mut self.name),
                "status" => Deserialize::begin(&mut self.status),
                "type" => Deserialize::begin(&mut self.type_),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                android_apk: Some(None),
                created: None,
                id: None,
                livemode: None,
                name: None,
                status: None,
                type_: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    android_apk: Some(android_apk),
                    created: Some(created),
                    id: Some(id),
                    livemode: Some(livemode),
                    name: Some(name),
                    status: Some(status),
                    type_: Some(type_),
                } => Some(Self::Out { android_apk, created, id, livemode, name, status, type_ }),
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

    impl ObjectDeser for TerminalDeviceAsset {
        type Builder = TerminalDeviceAssetBuilder;
    }

    impl FromValueOpt for TerminalDeviceAsset {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeviceAsset {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = s.serialize_struct("TerminalDeviceAsset", 8)?;
        s.serialize_field("android_apk", &self.android_apk)?;
        s.serialize_field("created", &self.created)?;
        s.serialize_field("id", &self.id)?;
        s.serialize_field("livemode", &self.livemode)?;
        s.serialize_field("name", &self.name)?;
        s.serialize_field("status", &self.status)?;
        s.serialize_field("type", &self.type_)?;

        s.serialize_field("object", "terminal.device_asset")?;
        s.end()
    }
}
/// Status of this device asset
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeviceAssetStatus {
    Active,
    Archived,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalDeviceAssetStatus {
    pub fn as_str(&self) -> &str {
        use TerminalDeviceAssetStatus::*;
        match self {
            Active => "active",
            Archived => "archived",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalDeviceAssetStatus {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeviceAssetStatus::*;
        match s {
            "active" => Ok(Active),
            "archived" => Ok(Archived),
            v => {
                tracing::warn!("Unknown value '{}' for enum '{}'", v, "TerminalDeviceAssetStatus");
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalDeviceAssetStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalDeviceAssetStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAssetStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalDeviceAssetStatus)).finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeviceAssetStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalDeviceAssetStatus {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalDeviceAssetStatus> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(TerminalDeviceAssetStatus::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalDeviceAssetStatus);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalDeviceAssetStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
impl stripe_types::Object for TerminalDeviceAsset {
    type Id = stripe_terminal::TerminalDeviceAssetId;
    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn into_id(self) -> Self::Id {
        self.id
    }
}
stripe_types::def_id!(TerminalDeviceAssetId);
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeviceAssetType {
    AndroidApk,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl TerminalDeviceAssetType {
    pub fn as_str(&self) -> &str {
        use TerminalDeviceAssetType::*;
        match self {
            AndroidApk => "android_apk",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for TerminalDeviceAssetType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeviceAssetType::*;
        match s {
            "android_apk" => Ok(AndroidApk),
            v => {
                tracing::warn!("Unknown value '{}' for enum '{}'", v, "TerminalDeviceAssetType");
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalDeviceAssetType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalDeviceAssetType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAssetType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalDeviceAssetType)).finish_non_exhaustive()
    }
}
impl serde::Serialize for TerminalDeviceAssetType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalDeviceAssetType {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalDeviceAssetType> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(TerminalDeviceAssetType::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalDeviceAssetType);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalDeviceAssetType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
