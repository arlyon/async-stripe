#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PaymentIntentNextActionKonbiniStores {
    /// FamilyMart instruction details.
    pub familymart: Option<stripe_shared::PaymentIntentNextActionKonbiniFamilymart>,
    /// Lawson instruction details.
    pub lawson: Option<stripe_shared::PaymentIntentNextActionKonbiniLawson>,
    /// Ministop instruction details.
    pub ministop: Option<stripe_shared::PaymentIntentNextActionKonbiniMinistop>,
    /// Seicomart instruction details.
    pub seicomart: Option<stripe_shared::PaymentIntentNextActionKonbiniSeicomart>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentIntentNextActionKonbiniStores {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PaymentIntentNextActionKonbiniStores").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PaymentIntentNextActionKonbiniStoresBuilder {
    familymart: Option<Option<stripe_shared::PaymentIntentNextActionKonbiniFamilymart>>,
    lawson: Option<Option<stripe_shared::PaymentIntentNextActionKonbiniLawson>>,
    ministop: Option<Option<stripe_shared::PaymentIntentNextActionKonbiniMinistop>>,
    seicomart: Option<Option<stripe_shared::PaymentIntentNextActionKonbiniSeicomart>>,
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

    impl Deserialize for PaymentIntentNextActionKonbiniStores {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<PaymentIntentNextActionKonbiniStores>,
        builder: PaymentIntentNextActionKonbiniStoresBuilder,
    }

    impl Visitor for Place<PaymentIntentNextActionKonbiniStores> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: PaymentIntentNextActionKonbiniStoresBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for PaymentIntentNextActionKonbiniStoresBuilder {
        type Out = PaymentIntentNextActionKonbiniStores;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "familymart" => Deserialize::begin(&mut self.familymart),
                "lawson" => Deserialize::begin(&mut self.lawson),
                "ministop" => Deserialize::begin(&mut self.ministop),
                "seicomart" => Deserialize::begin(&mut self.seicomart),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                familymart: Some(None),
                lawson: Some(None),
                ministop: Some(None),
                seicomart: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    familymart: Some(familymart),
                    lawson: Some(lawson),
                    ministop: Some(ministop),
                    seicomart: Some(seicomart),
                } => Some(Self::Out { familymart, lawson, ministop, seicomart }),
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

    impl ObjectDeser for PaymentIntentNextActionKonbiniStores {
        type Builder = PaymentIntentNextActionKonbiniStoresBuilder;
    }

    impl FromValueOpt for PaymentIntentNextActionKonbiniStores {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = PaymentIntentNextActionKonbiniStoresBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "familymart" => b.familymart = FromValueOpt::from_value(v),
                    "lawson" => b.lawson = FromValueOpt::from_value(v),
                    "ministop" => b.ministop = FromValueOpt::from_value(v),
                    "seicomart" => b.seicomart = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
