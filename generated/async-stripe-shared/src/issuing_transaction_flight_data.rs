#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct IssuingTransactionFlightData {
    /// The time that the flight departed.
    pub departure_at: Option<i64>,
    /// The name of the passenger.
    pub passenger_name: Option<String>,
    /// Whether the ticket is refundable.
    pub refundable: Option<bool>,
    /// The legs of the trip.
    pub segments: Option<Vec<stripe_shared::IssuingTransactionFlightDataLeg>>,
    /// The travel agency that issued the ticket.
    pub travel_agency: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for IssuingTransactionFlightData {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("IssuingTransactionFlightData").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct IssuingTransactionFlightDataBuilder {
    departure_at: Option<Option<i64>>,
    passenger_name: Option<Option<String>>,
    refundable: Option<Option<bool>>,
    segments: Option<Option<Vec<stripe_shared::IssuingTransactionFlightDataLeg>>>,
    travel_agency: Option<Option<String>>,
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

    impl Deserialize for IssuingTransactionFlightData {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<IssuingTransactionFlightData>,
        builder: IssuingTransactionFlightDataBuilder,
    }

    impl Visitor for Place<IssuingTransactionFlightData> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: IssuingTransactionFlightDataBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for IssuingTransactionFlightDataBuilder {
        type Out = IssuingTransactionFlightData;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "departure_at" => Deserialize::begin(&mut self.departure_at),
                "passenger_name" => Deserialize::begin(&mut self.passenger_name),
                "refundable" => Deserialize::begin(&mut self.refundable),
                "segments" => Deserialize::begin(&mut self.segments),
                "travel_agency" => Deserialize::begin(&mut self.travel_agency),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                departure_at: Some(None),
                passenger_name: Some(None),
                refundable: Some(None),
                segments: Some(None),
                travel_agency: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    departure_at: Some(departure_at),
                    passenger_name: Some(passenger_name),
                    refundable: Some(refundable),
                    segments: Some(segments),
                    travel_agency: Some(travel_agency),
                } => Some(Self::Out {
                    departure_at,
                    passenger_name,
                    refundable,
                    segments,
                    travel_agency,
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

    impl ObjectDeser for IssuingTransactionFlightData {
        type Builder = IssuingTransactionFlightDataBuilder;
    }

    impl FromValueOpt for IssuingTransactionFlightData {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = IssuingTransactionFlightDataBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "departure_at" => b.departure_at = FromValueOpt::from_value(v),
                    "passenger_name" => b.passenger_name = FromValueOpt::from_value(v),
                    "refundable" => b.refundable = FromValueOpt::from_value(v),
                    "segments" => b.segments = FromValueOpt::from_value(v),
                    "travel_agency" => b.travel_agency = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
