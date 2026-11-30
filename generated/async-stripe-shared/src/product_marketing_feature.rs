#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ProductMarketingFeature {
    /// Optional text that describes what a customer loses by canceling, shown for this marketing feature in the Customer Portal cancellation flow.
    /// Up to 80 characters long.
    /// If you omit it when you update `marketing_features`, Stripe keeps the message stored for the feature with the same name.
    /// Duplicate names are matched in order.
    /// Set it to an empty string to remove the override.
    /// When no override is stored, eligible cancellation flows use the marketing feature name.
    /// A renamed feature is treated as a new feature, so send the message again to keep it.
    pub loss_message: Option<String>,
    /// The marketing feature name. Up to 80 characters long.
    pub name: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ProductMarketingFeature {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ProductMarketingFeature").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ProductMarketingFeatureBuilder {
    loss_message: Option<Option<String>>,
    name: Option<Option<String>>,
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

    impl Deserialize for ProductMarketingFeature {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ProductMarketingFeature>,
        builder: ProductMarketingFeatureBuilder,
    }

    impl Visitor for Place<ProductMarketingFeature> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: ProductMarketingFeatureBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for ProductMarketingFeatureBuilder {
        type Out = ProductMarketingFeature;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "loss_message" => Deserialize::begin(&mut self.loss_message),
                "name" => Deserialize::begin(&mut self.name),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { loss_message: Some(None), name: Some(None) }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { loss_message: Some(loss_message), name: Some(name) } => {
                    Some(Self::Out { loss_message, name })
                }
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

    impl ObjectDeser for ProductMarketingFeature {
        type Builder = ProductMarketingFeatureBuilder;
    }

    impl FromValueOpt for ProductMarketingFeature {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = ProductMarketingFeatureBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "loss_message" => b.loss_message = FromValueOpt::from_value(v),
                    "name" => b.name = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
