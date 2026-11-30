#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth {
    /// Day of birth.
    pub day: Option<i64>,
    /// Month of birth.
    pub month: Option<i64>,
    /// Year of birth.
    pub year: Option<i64>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug
    for PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(
            "PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth",
        )
        .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirthBuilder
{
    day: Option<Option<i64>>,
    month: Option<Option<i64>>,
    year: Option<Option<i64>>,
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

    impl Deserialize
        for PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth
    {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
    out: &'a mut Option<PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth>,
    builder: PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirthBuilder,
}

    impl Visitor
        for Place<
            PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth,
        >
    {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirthBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder for PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirthBuilder {
    type Out = PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth;
    fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
        Ok(match k {
            "day" => Deserialize::begin(&mut self.day),
            "month" => Deserialize::begin(&mut self.month),
            "year" => Deserialize::begin(&mut self.year),
            _ => <dyn Visitor>::ignore(),
        })
    }

    fn deser_default() -> Self {
        Self { day: Some(None),
month: Some(None),
year: Some(None),
 }
    }

    fn take_out(&mut self) -> Option<Self::Out> {
        match core::mem::replace(self, Self::deser_default()) {
                Self { day: Some(day),
month: Some(month),
year: Some(year),
 } => Some(Self::Out { day,month,year }),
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

    impl ObjectDeser
        for PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth
    {
        type Builder = PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirthBuilder;
    }

    impl FromValueOpt
        for PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirth
    {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = PaymentFlowsIndustryMetadataCarRentalDataResourceCarRentalSupplementaryDateOfBirthBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "day" => b.day = FromValueOpt::from_value(v),
                    "month" => b.month = FromValueOpt::from_value(v),
                    "year" => b.year = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
