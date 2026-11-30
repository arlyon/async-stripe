#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct IssuingNetworkTokenMastercard {
    /// A unique reference ID from Mastercard to represent the card account number.
    pub card_reference_id: Option<String>,
    /// The network-unique identifier for the token.
    pub token_reference_id: String,
    /// The ID of the entity requesting tokenization, specific to Mastercard.
    pub token_requestor_id: String,
    /// The name of the entity requesting tokenization, if known.
    /// This is directly provided from Mastercard.
    pub token_requestor_name: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for IssuingNetworkTokenMastercard {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("IssuingNetworkTokenMastercard").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct IssuingNetworkTokenMastercardBuilder {
    card_reference_id: Option<Option<String>>,
    token_reference_id: Option<String>,
    token_requestor_id: Option<String>,
    token_requestor_name: Option<Option<String>>,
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

    impl Deserialize for IssuingNetworkTokenMastercard {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<IssuingNetworkTokenMastercard>,
        builder: IssuingNetworkTokenMastercardBuilder,
    }

    impl Visitor for Place<IssuingNetworkTokenMastercard> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: IssuingNetworkTokenMastercardBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for IssuingNetworkTokenMastercardBuilder {
        type Out = IssuingNetworkTokenMastercard;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "card_reference_id" => Deserialize::begin(&mut self.card_reference_id),
                "token_reference_id" => Deserialize::begin(&mut self.token_reference_id),
                "token_requestor_id" => Deserialize::begin(&mut self.token_requestor_id),
                "token_requestor_name" => Deserialize::begin(&mut self.token_requestor_name),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                card_reference_id: Some(None),
                token_reference_id: None,
                token_requestor_id: None,
                token_requestor_name: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    card_reference_id: Some(card_reference_id),
                    token_reference_id: Some(token_reference_id),
                    token_requestor_id: Some(token_requestor_id),
                    token_requestor_name: Some(token_requestor_name),
                } => Some(Self::Out {
                    card_reference_id,
                    token_reference_id,
                    token_requestor_id,
                    token_requestor_name,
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

    impl ObjectDeser for IssuingNetworkTokenMastercard {
        type Builder = IssuingNetworkTokenMastercardBuilder;
    }

    impl FromValueOpt for IssuingNetworkTokenMastercard {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = IssuingNetworkTokenMastercardBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "card_reference_id" => b.card_reference_id = FromValueOpt::from_value(v),
                    "token_reference_id" => b.token_reference_id = FromValueOpt::from_value(v),
                    "token_requestor_id" => b.token_requestor_id = FromValueOpt::from_value(v),
                    "token_requestor_name" => b.token_requestor_name = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
