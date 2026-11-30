/// Configures how this subscription behaves during the trial period.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct SubscriptionsResourceTrialSettingsTrialSettings {
    pub end_behavior: stripe_shared::SubscriptionsResourceTrialSettingsEndBehavior,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for SubscriptionsResourceTrialSettingsTrialSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("SubscriptionsResourceTrialSettingsTrialSettings").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct SubscriptionsResourceTrialSettingsTrialSettingsBuilder {
    end_behavior: Option<stripe_shared::SubscriptionsResourceTrialSettingsEndBehavior>,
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

    impl Deserialize for SubscriptionsResourceTrialSettingsTrialSettings {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<SubscriptionsResourceTrialSettingsTrialSettings>,
        builder: SubscriptionsResourceTrialSettingsTrialSettingsBuilder,
    }

    impl Visitor for Place<SubscriptionsResourceTrialSettingsTrialSettings> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: SubscriptionsResourceTrialSettingsTrialSettingsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for SubscriptionsResourceTrialSettingsTrialSettingsBuilder {
        type Out = SubscriptionsResourceTrialSettingsTrialSettings;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "end_behavior" => Deserialize::begin(&mut self.end_behavior),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { end_behavior: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { end_behavior: Some(end_behavior) } => Some(Self::Out { end_behavior }),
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

    impl ObjectDeser for SubscriptionsResourceTrialSettingsTrialSettings {
        type Builder = SubscriptionsResourceTrialSettingsTrialSettingsBuilder;
    }

    impl FromValueOpt for SubscriptionsResourceTrialSettingsTrialSettings {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = SubscriptionsResourceTrialSettingsTrialSettingsBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "end_behavior" => b.end_behavior = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
