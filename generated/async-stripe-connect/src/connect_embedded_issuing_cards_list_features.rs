#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ConnectEmbeddedIssuingCardsListFeatures {
    /// Whether to allow card management features.
    pub card_management: bool,
    /// Whether to allow card spend dispute management features.
    pub card_spend_dispute_management: bool,
    /// Whether to allow cardholder management features.
    pub cardholder_management: bool,
    /// Whether Stripe user authentication is disabled.
    /// This value can only be `true` for accounts where `controller.requirement_collection` is `application` for the account.
    /// The default value is the opposite of the `external_account_collection` value.
    /// For example, if you don't set `external_account_collection`, it defaults to `true` and `disable_stripe_user_authentication` defaults to `false`.
    pub disable_stripe_user_authentication: bool,
    /// Whether to allow spend control management features.
    pub spend_control_management: bool,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ConnectEmbeddedIssuingCardsListFeatures {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ConnectEmbeddedIssuingCardsListFeatures").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ConnectEmbeddedIssuingCardsListFeaturesBuilder {
    card_management: Option<bool>,
    card_spend_dispute_management: Option<bool>,
    cardholder_management: Option<bool>,
    disable_stripe_user_authentication: Option<bool>,
    spend_control_management: Option<bool>,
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

    impl Deserialize for ConnectEmbeddedIssuingCardsListFeatures {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ConnectEmbeddedIssuingCardsListFeatures>,
        builder: ConnectEmbeddedIssuingCardsListFeaturesBuilder,
    }

    impl Visitor for Place<ConnectEmbeddedIssuingCardsListFeatures> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: ConnectEmbeddedIssuingCardsListFeaturesBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for ConnectEmbeddedIssuingCardsListFeaturesBuilder {
        type Out = ConnectEmbeddedIssuingCardsListFeatures;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "card_management" => Deserialize::begin(&mut self.card_management),
                "card_spend_dispute_management" => {
                    Deserialize::begin(&mut self.card_spend_dispute_management)
                }
                "cardholder_management" => Deserialize::begin(&mut self.cardholder_management),
                "disable_stripe_user_authentication" => {
                    Deserialize::begin(&mut self.disable_stripe_user_authentication)
                }
                "spend_control_management" => {
                    Deserialize::begin(&mut self.spend_control_management)
                }
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                card_management: None,
                card_spend_dispute_management: None,
                cardholder_management: None,
                disable_stripe_user_authentication: None,
                spend_control_management: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    card_management: Some(card_management),
                    card_spend_dispute_management: Some(card_spend_dispute_management),
                    cardholder_management: Some(cardholder_management),
                    disable_stripe_user_authentication: Some(disable_stripe_user_authentication),
                    spend_control_management: Some(spend_control_management),
                } => Some(Self::Out {
                    card_management,
                    card_spend_dispute_management,
                    cardholder_management,
                    disable_stripe_user_authentication,
                    spend_control_management,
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

    impl ObjectDeser for ConnectEmbeddedIssuingCardsListFeatures {
        type Builder = ConnectEmbeddedIssuingCardsListFeaturesBuilder;
    }

    impl FromValueOpt for ConnectEmbeddedIssuingCardsListFeatures {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = ConnectEmbeddedIssuingCardsListFeaturesBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "card_management" => b.card_management = FromValueOpt::from_value(v),
                    "card_spend_dispute_management" => {
                        b.card_spend_dispute_management = FromValueOpt::from_value(v)
                    }
                    "cardholder_management" => {
                        b.cardholder_management = FromValueOpt::from_value(v)
                    }
                    "disable_stripe_user_authentication" => {
                        b.disable_stripe_user_authentication = FromValueOpt::from_value(v)
                    }
                    "spend_control_management" => {
                        b.spend_control_management = FromValueOpt::from_value(v)
                    }
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
