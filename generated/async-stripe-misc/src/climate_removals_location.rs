#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ClimateRemovalsLocation {
    /// The city where the supplier is located.
    pub city: Option<String>,
    /// Two-letter ISO code representing the country where the supplier is located.
    pub country: String,
    /// The geographic latitude where the supplier is located.
    pub latitude: Option<f64>,
    /// The geographic longitude where the supplier is located.
    pub longitude: Option<f64>,
    /// The state/county/province/region where the supplier is located.
    pub region: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ClimateRemovalsLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ClimateRemovalsLocation").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ClimateRemovalsLocationBuilder {
    city: Option<Option<String>>,
    country: Option<String>,
    latitude: Option<Option<f64>>,
    longitude: Option<Option<f64>>,
    region: Option<Option<String>>,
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

    impl Deserialize for ClimateRemovalsLocation {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ClimateRemovalsLocation>,
        builder: ClimateRemovalsLocationBuilder,
    }

    impl Visitor for Place<ClimateRemovalsLocation> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: ClimateRemovalsLocationBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for ClimateRemovalsLocationBuilder {
        type Out = ClimateRemovalsLocation;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "city" => Deserialize::begin(&mut self.city),
                "country" => Deserialize::begin(&mut self.country),
                "latitude" => Deserialize::begin(&mut self.latitude),
                "longitude" => Deserialize::begin(&mut self.longitude),
                "region" => Deserialize::begin(&mut self.region),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                city: Some(None),
                country: None,
                latitude: Some(None),
                longitude: Some(None),
                region: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    city: Some(city),
                    country: Some(country),
                    latitude: Some(latitude),
                    longitude: Some(longitude),
                    region: Some(region),
                } => Some(Self::Out { city, country, latitude, longitude, region }),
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

    impl ObjectDeser for ClimateRemovalsLocation {
        type Builder = ClimateRemovalsLocationBuilder;
    }

    impl FromValueOpt for ClimateRemovalsLocation {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = ClimateRemovalsLocationBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "city" => b.city = FromValueOpt::from_value(v),
                    "country" => b.country = FromValueOpt::from_value(v),
                    "latitude" => b.latitude = FromValueOpt::from_value(v),
                    "longitude" => b.longitude = FromValueOpt::from_value(v),
                    "region" => b.region = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
