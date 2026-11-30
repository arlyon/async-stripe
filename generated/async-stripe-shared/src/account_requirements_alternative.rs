#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct AccountRequirementsAlternative {
    /// Fields that can be provided to resolve all fields in `original_fields_due`.
    pub alternative_fields_due: Vec<String>,
    /// Fields that are due and can be resolved by providing all fields in `alternative_fields_due`.
    pub original_fields_due: Vec<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for AccountRequirementsAlternative {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("AccountRequirementsAlternative").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct AccountRequirementsAlternativeBuilder {
    alternative_fields_due: Option<Vec<String>>,
    original_fields_due: Option<Vec<String>>,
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

    impl Deserialize for AccountRequirementsAlternative {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<AccountRequirementsAlternative>,
        builder: AccountRequirementsAlternativeBuilder,
    }

    impl Visitor for Place<AccountRequirementsAlternative> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: AccountRequirementsAlternativeBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for AccountRequirementsAlternativeBuilder {
        type Out = AccountRequirementsAlternative;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "alternative_fields_due" => Deserialize::begin(&mut self.alternative_fields_due),
                "original_fields_due" => Deserialize::begin(&mut self.original_fields_due),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { alternative_fields_due: None, original_fields_due: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    alternative_fields_due: Some(alternative_fields_due),
                    original_fields_due: Some(original_fields_due),
                } => Some(Self::Out { alternative_fields_due, original_fields_due }),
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

    impl ObjectDeser for AccountRequirementsAlternative {
        type Builder = AccountRequirementsAlternativeBuilder;
    }

    impl FromValueOpt for AccountRequirementsAlternative {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = AccountRequirementsAlternativeBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "alternative_fields_due" => {
                        b.alternative_fields_due = FromValueOpt::from_value(v)
                    }
                    "original_fields_due" => b.original_fields_due = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
