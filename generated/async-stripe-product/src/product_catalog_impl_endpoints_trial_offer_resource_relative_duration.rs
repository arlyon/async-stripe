#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration {
    /// The number of iterations of the price's interval for this trial offer.
    pub iterations: i64,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ProductCatalogImplEndpointsTrialOfferResourceRelativeDurationBuilder {
    iterations: Option<i64>,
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

    impl Deserialize for ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration>,
        builder: ProductCatalogImplEndpointsTrialOfferResourceRelativeDurationBuilder,
    }

    impl Visitor for Place<ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: ProductCatalogImplEndpointsTrialOfferResourceRelativeDurationBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder for ProductCatalogImplEndpointsTrialOfferResourceRelativeDurationBuilder {
        type Out = ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "iterations" => Deserialize::begin(&mut self.iterations),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { iterations: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { iterations: Some(iterations) } => Some(Self::Out { iterations }),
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

    impl ObjectDeser for ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration {
        type Builder = ProductCatalogImplEndpointsTrialOfferResourceRelativeDurationBuilder;
    }

    impl FromValueOpt for ProductCatalogImplEndpointsTrialOfferResourceRelativeDuration {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b =
                ProductCatalogImplEndpointsTrialOfferResourceRelativeDurationBuilder::deser_default(
                );
            for (k, v) in obj {
                match k.as_str() {
                    "iterations" => b.iterations = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
