#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct BillingAlertTriggered {
    pub alert: stripe_billing::BillingAlert,
    /// Time at which the object was created. Measured in seconds since the Unix epoch.
    pub created: stripe_types::Timestamp,
    /// ID of customer for which the alert triggered
    pub customer: String,
    /// If the object exists in live mode, the value is `true`.
    /// If the object exists in test mode, the value is `false`.
    pub livemode: bool,
    /// The value triggering the alert
    pub value: i64,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for BillingAlertTriggered {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("BillingAlertTriggered").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct BillingAlertTriggeredBuilder {
    alert: Option<stripe_billing::BillingAlert>,
    created: Option<stripe_types::Timestamp>,
    customer: Option<String>,
    livemode: Option<bool>,
    value: Option<i64>,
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

    impl Deserialize for BillingAlertTriggered {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<BillingAlertTriggered>,
        builder: BillingAlertTriggeredBuilder,
    }

    impl Visitor for Place<BillingAlertTriggered> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: BillingAlertTriggeredBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for BillingAlertTriggeredBuilder {
        type Out = BillingAlertTriggered;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "alert" => Deserialize::begin(&mut self.alert),
                "created" => Deserialize::begin(&mut self.created),
                "customer" => Deserialize::begin(&mut self.customer),
                "livemode" => Deserialize::begin(&mut self.livemode),
                "value" => Deserialize::begin(&mut self.value),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { alert: None, created: None, customer: None, livemode: None, value: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    alert: Some(alert),
                    created: Some(created),
                    customer: Some(customer),
                    livemode: Some(livemode),
                    value: Some(value),
                } => Some(Self::Out { alert, created, customer, livemode, value }),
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

    impl ObjectDeser for BillingAlertTriggered {
        type Builder = BillingAlertTriggeredBuilder;
    }

    impl FromValueOpt for BillingAlertTriggered {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = BillingAlertTriggeredBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "alert" => b.alert = FromValueOpt::from_value(v),
                    "created" => b.created = FromValueOpt::from_value(v),
                    "customer" => b.customer = FromValueOpt::from_value(v),
                    "livemode" => b.livemode = FromValueOpt::from_value(v),
                    "value" => b.value = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
#[cfg(feature = "serialize")]
impl serde::Serialize for BillingAlertTriggered {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = s.serialize_struct("BillingAlertTriggered", 6)?;
        s.serialize_field("alert", &self.alert)?;
        s.serialize_field("created", &self.created)?;
        s.serialize_field("customer", &self.customer)?;
        s.serialize_field("livemode", &self.livemode)?;
        s.serialize_field("value", &self.value)?;

        s.serialize_field("object", "billing.alert_triggered")?;
        s.end()
    }
}
