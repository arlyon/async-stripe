/// A device deploy group represents the deployable device assets for a set of readers with the same device type at a particular location.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeviceDeployGroup {
    /// List of compatible device types for this deploy group
    pub compatible_device_types: Vec<TerminalDeviceDeployGroupCompatibleDeviceTypes>,
    /// Number of devices served assets from this device deploy group within the last 24 hours.
    pub connected_devices_last_24_hours_count: u64,
    /// Time at which the object was created. Measured in seconds since the Unix epoch.
    pub created: stripe_types::Timestamp,
    /// A list of device asset versions currently in this device deploy group
    pub current_device_asset_versions:
        Vec<stripe_types::Expandable<stripe_terminal::TerminalDeviceAssetVersion>>,
    /// Unique identifier for the object.
    pub id: stripe_terminal::TerminalDeviceDeployGroupId,
    /// Whether or not this is the default device deploy group
    pub is_default: bool,
    /// If the object exists in live mode, the value is `true`.
    /// Otherwise, the value is `false`, including for objects in a sandbox.
    pub livemode: bool,
    /// Name of this device deploy group
    pub name: String,
    pub preferred_device_assets: stripe_terminal::TerminalPreferredDeviceAssetsV2,
    /// Number of devices assigned to this device deploy group.
    pub total_device_count: u64,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceDeployGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeviceDeployGroup").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeviceDeployGroupBuilder {
    compatible_device_types: Option<Vec<TerminalDeviceDeployGroupCompatibleDeviceTypes>>,
    connected_devices_last_24_hours_count: Option<u64>,
    created: Option<stripe_types::Timestamp>,
    current_device_asset_versions:
        Option<Vec<stripe_types::Expandable<stripe_terminal::TerminalDeviceAssetVersion>>>,
    id: Option<stripe_terminal::TerminalDeviceDeployGroupId>,
    is_default: Option<bool>,
    livemode: Option<bool>,
    name: Option<String>,
    preferred_device_assets: Option<stripe_terminal::TerminalPreferredDeviceAssetsV2>,
    total_device_count: Option<u64>,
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

    impl Deserialize for TerminalDeviceDeployGroup {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeviceDeployGroup>,
        builder: TerminalDeviceDeployGroupBuilder,
    }

    impl Visitor for Place<TerminalDeviceDeployGroup> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalDeviceDeployGroupBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalDeviceDeployGroupBuilder {
        type Out = TerminalDeviceDeployGroup;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "compatible_device_types" => Deserialize::begin(&mut self.compatible_device_types),
                "connected_devices_last_24_hours_count" => {
                    Deserialize::begin(&mut self.connected_devices_last_24_hours_count)
                }
                "created" => Deserialize::begin(&mut self.created),
                "current_device_asset_versions" => {
                    Deserialize::begin(&mut self.current_device_asset_versions)
                }
                "id" => Deserialize::begin(&mut self.id),
                "is_default" => Deserialize::begin(&mut self.is_default),
                "livemode" => Deserialize::begin(&mut self.livemode),
                "name" => Deserialize::begin(&mut self.name),
                "preferred_device_assets" => Deserialize::begin(&mut self.preferred_device_assets),
                "total_device_count" => Deserialize::begin(&mut self.total_device_count),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                compatible_device_types: None,
                connected_devices_last_24_hours_count: None,
                created: None,
                current_device_asset_versions: None,
                id: None,
                is_default: None,
                livemode: None,
                name: None,
                preferred_device_assets: None,
                total_device_count: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    compatible_device_types: Some(compatible_device_types),
                    connected_devices_last_24_hours_count:
                        Some(connected_devices_last_24_hours_count),
                    created: Some(created),
                    current_device_asset_versions: Some(current_device_asset_versions),
                    id: Some(id),
                    is_default: Some(is_default),
                    livemode: Some(livemode),
                    name: Some(name),
                    preferred_device_assets: Some(preferred_device_assets),
                    total_device_count: Some(total_device_count),
                } => Some(Self::Out {
                    compatible_device_types,
                    connected_devices_last_24_hours_count,
                    created,
                    current_device_asset_versions,
                    id,
                    is_default,
                    livemode,
                    name,
                    preferred_device_assets,
                    total_device_count,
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

    impl ObjectDeser for TerminalDeviceDeployGroup {
        type Builder = TerminalDeviceDeployGroupBuilder;
    }

    impl FromValueOpt for TerminalDeviceDeployGroup {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeviceDeployGroup {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = s.serialize_struct("TerminalDeviceDeployGroup", 11)?;
        s.serialize_field("compatible_device_types", &self.compatible_device_types)?;
        s.serialize_field(
            "connected_devices_last_24_hours_count",
            &self.connected_devices_last_24_hours_count,
        )?;
        s.serialize_field("created", &self.created)?;
        s.serialize_field("current_device_asset_versions", &self.current_device_asset_versions)?;
        s.serialize_field("id", &self.id)?;
        s.serialize_field("is_default", &self.is_default)?;
        s.serialize_field("livemode", &self.livemode)?;
        s.serialize_field("name", &self.name)?;
        s.serialize_field("preferred_device_assets", &self.preferred_device_assets)?;
        s.serialize_field("total_device_count", &self.total_device_count)?;

        s.serialize_field("object", "terminal.device_deploy_group")?;
        s.end()
    }
}
/// List of compatible device types for this deploy group
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalDeviceDeployGroupCompatibleDeviceTypes {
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
impl TerminalDeviceDeployGroupCompatibleDeviceTypes {
    pub fn as_str(&self) -> &str {
        use TerminalDeviceDeployGroupCompatibleDeviceTypes::*;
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

impl std::str::FromStr for TerminalDeviceDeployGroupCompatibleDeviceTypes {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use TerminalDeviceDeployGroupCompatibleDeviceTypes::*;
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
                    "TerminalDeviceDeployGroupCompatibleDeviceTypes"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for TerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for TerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(TerminalDeviceDeployGroupCompatibleDeviceTypes))
            .finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for TerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<TerminalDeviceDeployGroupCompatibleDeviceTypes> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out =
            Some(TerminalDeviceDeployGroupCompatibleDeviceTypes::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(TerminalDeviceDeployGroupCompatibleDeviceTypes);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for TerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
impl stripe_types::Object for TerminalDeviceDeployGroup {
    type Id = stripe_terminal::TerminalDeviceDeployGroupId;
    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn into_id(self) -> Self::Id {
        self.id
    }
}
stripe_types::def_id!(TerminalDeviceDeployGroupId);
