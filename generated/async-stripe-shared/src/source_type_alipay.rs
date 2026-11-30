#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct SourceTypeAlipay {
    pub data_string: Option<String>,
    pub native_url: Option<String>,
    pub statement_descriptor: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for SourceTypeAlipay {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("SourceTypeAlipay").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct SourceTypeAlipayBuilder {
    data_string: Option<Option<String>>,
    native_url: Option<Option<String>>,
    statement_descriptor: Option<Option<String>>,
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

    impl Deserialize for SourceTypeAlipay {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<SourceTypeAlipay>,
        builder: SourceTypeAlipayBuilder,
    }

    impl Visitor for Place<SourceTypeAlipay> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: SourceTypeAlipayBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for SourceTypeAlipayBuilder {
        type Out = SourceTypeAlipay;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "data_string" => Deserialize::begin(&mut self.data_string),
                "native_url" => Deserialize::begin(&mut self.native_url),
                "statement_descriptor" => Deserialize::begin(&mut self.statement_descriptor),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                data_string: Some(None),
                native_url: Some(None),
                statement_descriptor: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    data_string: Some(data_string),
                    native_url: Some(native_url),
                    statement_descriptor: Some(statement_descriptor),
                } => Some(Self::Out { data_string, native_url, statement_descriptor }),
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

    impl ObjectDeser for SourceTypeAlipay {
        type Builder = SourceTypeAlipayBuilder;
    }

    impl FromValueOpt for SourceTypeAlipay {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = SourceTypeAlipayBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "data_string" => b.data_string = FromValueOpt::from_value(v),
                    "native_url" => b.native_url = FromValueOpt::from_value(v),
                    "statement_descriptor" => b.statement_descriptor = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
