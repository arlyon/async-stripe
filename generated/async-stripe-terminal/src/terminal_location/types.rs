/// A Location represents a grouping of readers.
///
/// Related guide: [Fleet management](https://docs.stripe.com/terminal/fleet/locations)
///
/// For more details see <<https://stripe.com/docs/api/terminal/locations/object>>.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalLocation {
    pub address: stripe_shared::AddressApiResourceTerminal,
    pub address_kana: Option<stripe_shared::LegalEntityJapanAddress>,
    pub address_kanji: Option<stripe_shared::LegalEntityJapanAddress>,
    /// The ID of a configuration that will be used to customize all readers in this location.
    pub configuration_overrides: Option<String>,
    /// A hash with key as device_type, value as ID of a device deploy group.
    #[cfg_attr(
        feature = "deserialize",
        serde(default, with = "stripe_types::with_serde_json_opt")
    )]
    pub device_deploy_group_details: Option<miniserde::json::Value>,
    /// An array of device deploy groups.
    pub device_deploy_groups: Option<Vec<String>>,
    /// The display name of the location.
    pub display_name: String,
    /// The Kana variation of the display name of the location.
    pub display_name_kana: Option<String>,
    /// The Kanji variation of the display name of the location.
    pub display_name_kanji: Option<String>,
    /// Unique identifier for the object.
    pub id: stripe_terminal::TerminalLocationId,
    /// If the object exists in live mode, the value is `true`.
    /// Otherwise, the value is `false`, including for objects in a sandbox.
    pub livemode: bool,
    /// Set of [key-value pairs](https://docs.stripe.com/api/metadata) that you can attach to an object.
    /// This can be useful for storing additional information about the object in a structured format.
    pub metadata: std::collections::HashMap<String, String>,
    /// The phone number of the location.
    pub phone: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalLocation").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalLocationBuilder {
    address: Option<stripe_shared::AddressApiResourceTerminal>,
    address_kana: Option<Option<stripe_shared::LegalEntityJapanAddress>>,
    address_kanji: Option<Option<stripe_shared::LegalEntityJapanAddress>>,
    configuration_overrides: Option<Option<String>>,
    device_deploy_group_details: Option<Option<miniserde::json::Value>>,
    device_deploy_groups: Option<Option<Vec<String>>>,
    display_name: Option<String>,
    display_name_kana: Option<Option<String>>,
    display_name_kanji: Option<Option<String>>,
    id: Option<stripe_terminal::TerminalLocationId>,
    livemode: Option<bool>,
    metadata: Option<std::collections::HashMap<String, String>>,
    phone: Option<Option<String>>,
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

    impl Deserialize for TerminalLocation {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalLocation>,
        builder: TerminalLocationBuilder,
    }

    impl Visitor for Place<TerminalLocation> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalLocationBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalLocationBuilder {
        type Out = TerminalLocation;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "address" => Deserialize::begin(&mut self.address),
                "address_kana" => Deserialize::begin(&mut self.address_kana),
                "address_kanji" => Deserialize::begin(&mut self.address_kanji),
                "configuration_overrides" => Deserialize::begin(&mut self.configuration_overrides),
                "device_deploy_group_details" => {
                    Deserialize::begin(&mut self.device_deploy_group_details)
                }
                "device_deploy_groups" => Deserialize::begin(&mut self.device_deploy_groups),
                "display_name" => Deserialize::begin(&mut self.display_name),
                "display_name_kana" => Deserialize::begin(&mut self.display_name_kana),
                "display_name_kanji" => Deserialize::begin(&mut self.display_name_kanji),
                "id" => Deserialize::begin(&mut self.id),
                "livemode" => Deserialize::begin(&mut self.livemode),
                "metadata" => Deserialize::begin(&mut self.metadata),
                "phone" => Deserialize::begin(&mut self.phone),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                address: None,
                address_kana: Some(None),
                address_kanji: Some(None),
                configuration_overrides: Some(None),
                device_deploy_group_details: Some(None),
                device_deploy_groups: Some(None),
                display_name: None,
                display_name_kana: Some(None),
                display_name_kanji: Some(None),
                id: None,
                livemode: None,
                metadata: None,
                phone: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    address: Some(address),
                    address_kana: Some(address_kana),
                    address_kanji: Some(address_kanji),
                    configuration_overrides: Some(configuration_overrides),
                    device_deploy_group_details: Some(device_deploy_group_details),
                    device_deploy_groups: Some(device_deploy_groups),
                    display_name: Some(display_name),
                    display_name_kana: Some(display_name_kana),
                    display_name_kanji: Some(display_name_kanji),
                    id: Some(id),
                    livemode: Some(livemode),
                    metadata: Some(metadata),
                    phone: Some(phone),
                } => Some(Self::Out {
                    address,
                    address_kana,
                    address_kanji,
                    configuration_overrides,
                    device_deploy_group_details,
                    device_deploy_groups,
                    display_name,
                    display_name_kana,
                    display_name_kanji,
                    id,
                    livemode,
                    metadata,
                    phone,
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

    impl ObjectDeser for TerminalLocation {
        type Builder = TerminalLocationBuilder;
    }

    impl FromValueOpt for TerminalLocation {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
#[cfg(feature = "serialize")]
impl serde::Serialize for TerminalLocation {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = s.serialize_struct("TerminalLocation", 14)?;
        s.serialize_field("address", &self.address)?;
        s.serialize_field("address_kana", &self.address_kana)?;
        s.serialize_field("address_kanji", &self.address_kanji)?;
        s.serialize_field("configuration_overrides", &self.configuration_overrides)?;
        s.serialize_field("device_deploy_group_details", &self.device_deploy_group_details)?;
        s.serialize_field("device_deploy_groups", &self.device_deploy_groups)?;
        s.serialize_field("display_name", &self.display_name)?;
        s.serialize_field("display_name_kana", &self.display_name_kana)?;
        s.serialize_field("display_name_kanji", &self.display_name_kanji)?;
        s.serialize_field("id", &self.id)?;
        s.serialize_field("livemode", &self.livemode)?;
        s.serialize_field("metadata", &self.metadata)?;
        s.serialize_field("phone", &self.phone)?;

        s.serialize_field("object", "terminal.location")?;
        s.end()
    }
}
impl stripe_types::Object for TerminalLocation {
    type Id = stripe_terminal::TerminalLocationId;
    fn id(&self) -> &Self::Id {
        &self.id
    }

    fn into_id(self) -> Self::Id {
        self.id
    }
}
stripe_types::def_id!(TerminalLocationId);
