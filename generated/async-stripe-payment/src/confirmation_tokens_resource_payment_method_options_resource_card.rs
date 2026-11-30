/// This hash contains the card payment method options.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ConfirmationTokensResourcePaymentMethodOptionsResourceCard {
    /// The `cvc_update` Token collected from the Payment Element.
pub cvc_token: Option<String>,
pub installments: Option<stripe_payment::ConfirmationTokensResourcePaymentMethodOptionsResourceCardResourceInstallment>,

}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ConfirmationTokensResourcePaymentMethodOptionsResourceCard {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ConfirmationTokensResourcePaymentMethodOptionsResourceCard")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ConfirmationTokensResourcePaymentMethodOptionsResourceCardBuilder {
    cvc_token: Option<Option<String>>,
installments: Option<Option<stripe_payment::ConfirmationTokensResourcePaymentMethodOptionsResourceCardResourceInstallment>>,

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

    impl Deserialize for ConfirmationTokensResourcePaymentMethodOptionsResourceCard {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ConfirmationTokensResourcePaymentMethodOptionsResourceCard>,
        builder: ConfirmationTokensResourcePaymentMethodOptionsResourceCardBuilder,
    }

    impl Visitor for Place<ConfirmationTokensResourcePaymentMethodOptionsResourceCard> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder:
                    ConfirmationTokensResourcePaymentMethodOptionsResourceCardBuilder::deser_default(
                    ),
            }))
        }
    }

    impl MapBuilder for ConfirmationTokensResourcePaymentMethodOptionsResourceCardBuilder {
        type Out = ConfirmationTokensResourcePaymentMethodOptionsResourceCard;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "cvc_token" => Deserialize::begin(&mut self.cvc_token),
                "installments" => Deserialize::begin(&mut self.installments),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { cvc_token: Some(None), installments: Some(None) }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { cvc_token: Some(cvc_token), installments: Some(installments) } => {
                    Some(Self::Out { cvc_token, installments })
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

    impl ObjectDeser for ConfirmationTokensResourcePaymentMethodOptionsResourceCard {
        type Builder = ConfirmationTokensResourcePaymentMethodOptionsResourceCardBuilder;
    }

    impl FromValueOpt for ConfirmationTokensResourcePaymentMethodOptionsResourceCard {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b =
                ConfirmationTokensResourcePaymentMethodOptionsResourceCardBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "cvc_token" => b.cvc_token = FromValueOpt::from_value(v),
                    "installments" => b.installments = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
