#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct IssuingPersonalizationDesignCarrierText {
    /// The footer body text of the carrier letter.
    pub footer_body: Option<String>,
    /// The footer title text of the carrier letter.
    pub footer_title: Option<String>,
    /// The header body text of the carrier letter.
    pub header_body: Option<String>,
    /// The header title text of the carrier letter.
    pub header_title: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for IssuingPersonalizationDesignCarrierText {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("IssuingPersonalizationDesignCarrierText").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct IssuingPersonalizationDesignCarrierTextBuilder {
    footer_body: Option<Option<String>>,
    footer_title: Option<Option<String>>,
    header_body: Option<Option<String>>,
    header_title: Option<Option<String>>,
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

    impl Deserialize for IssuingPersonalizationDesignCarrierText {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<IssuingPersonalizationDesignCarrierText>,
        builder: IssuingPersonalizationDesignCarrierTextBuilder,
    }

    impl Visitor for Place<IssuingPersonalizationDesignCarrierText> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: IssuingPersonalizationDesignCarrierTextBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for IssuingPersonalizationDesignCarrierTextBuilder {
        type Out = IssuingPersonalizationDesignCarrierText;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "footer_body" => Deserialize::begin(&mut self.footer_body),
                "footer_title" => Deserialize::begin(&mut self.footer_title),
                "header_body" => Deserialize::begin(&mut self.header_body),
                "header_title" => Deserialize::begin(&mut self.header_title),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                footer_body: Some(None),
                footer_title: Some(None),
                header_body: Some(None),
                header_title: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    footer_body: Some(footer_body),
                    footer_title: Some(footer_title),
                    header_body: Some(header_body),
                    header_title: Some(header_title),
                } => Some(Self::Out { footer_body, footer_title, header_body, header_title }),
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

    impl ObjectDeser for IssuingPersonalizationDesignCarrierText {
        type Builder = IssuingPersonalizationDesignCarrierTextBuilder;
    }

    impl FromValueOpt for IssuingPersonalizationDesignCarrierText {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = IssuingPersonalizationDesignCarrierTextBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "footer_body" => b.footer_body = FromValueOpt::from_value(v),
                    "footer_title" => b.footer_title = FromValueOpt::from_value(v),
                    "header_body" => b.header_body = FromValueOpt::from_value(v),
                    "header_title" => b.header_title = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
