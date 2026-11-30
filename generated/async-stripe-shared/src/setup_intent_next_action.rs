#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct SetupIntentNextAction {
    pub blik_authorize: Option<stripe_shared::PaymentIntentNextActionBlikAuthorize>,
    pub cashapp_handle_redirect_or_display_qr_code:
        Option<stripe_shared::PaymentIntentNextActionCashappHandleRedirectOrDisplayQrCode>,
    pub pix_display_qr_code: Option<stripe_shared::SetupIntentNextActionPixDisplayQrCode>,
    pub redirect_to_url: Option<stripe_shared::SetupIntentNextActionRedirectToUrl>,
    /// Type of the next action to perform.
    /// Refer to the other child attributes under `next_action` for available values.
    /// Examples include: `redirect_to_url`, `use_stripe_sdk`, `alipay_handle_redirect`, `oxxo_display_details`, or `verify_with_microdeposits`.
    #[cfg_attr(any(feature = "deserialize", feature = "serialize"), serde(rename = "type"))]
    pub type_: String,
    pub upi_handle_redirect_or_display_qr_code:
        Option<stripe_shared::PaymentIntentNextActionUpiHandleRedirectOrDisplayQrCode>,
    /// When confirming a SetupIntent with Stripe.js, Stripe.js depends on the contents of this dictionary to invoke authentication flows.
    /// The shape of the contents is subject to change and is only intended to be used by Stripe.js.
    #[cfg_attr(
        any(feature = "deserialize", feature = "serialize"),
        serde(default, with = "stripe_types::with_serde_json_opt")
    )]
    pub use_stripe_sdk: Option<miniserde::json::Value>,
    pub verify_with_microdeposits:
        Option<stripe_shared::SetupIntentNextActionVerifyWithMicrodeposits>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for SetupIntentNextAction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("SetupIntentNextAction").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct SetupIntentNextActionBuilder {
    blik_authorize: Option<Option<stripe_shared::PaymentIntentNextActionBlikAuthorize>>,
    cashapp_handle_redirect_or_display_qr_code:
        Option<Option<stripe_shared::PaymentIntentNextActionCashappHandleRedirectOrDisplayQrCode>>,
    pix_display_qr_code: Option<Option<stripe_shared::SetupIntentNextActionPixDisplayQrCode>>,
    redirect_to_url: Option<Option<stripe_shared::SetupIntentNextActionRedirectToUrl>>,
    type_: Option<String>,
    upi_handle_redirect_or_display_qr_code:
        Option<Option<stripe_shared::PaymentIntentNextActionUpiHandleRedirectOrDisplayQrCode>>,
    use_stripe_sdk: Option<Option<miniserde::json::Value>>,
    verify_with_microdeposits:
        Option<Option<stripe_shared::SetupIntentNextActionVerifyWithMicrodeposits>>,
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

    impl Deserialize for SetupIntentNextAction {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<SetupIntentNextAction>,
        builder: SetupIntentNextActionBuilder,
    }

    impl Visitor for Place<SetupIntentNextAction> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: SetupIntentNextActionBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for SetupIntentNextActionBuilder {
        type Out = SetupIntentNextAction;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "blik_authorize" => Deserialize::begin(&mut self.blik_authorize),
                "cashapp_handle_redirect_or_display_qr_code" => {
                    Deserialize::begin(&mut self.cashapp_handle_redirect_or_display_qr_code)
                }
                "pix_display_qr_code" => Deserialize::begin(&mut self.pix_display_qr_code),
                "redirect_to_url" => Deserialize::begin(&mut self.redirect_to_url),
                "type" => Deserialize::begin(&mut self.type_),
                "upi_handle_redirect_or_display_qr_code" => {
                    Deserialize::begin(&mut self.upi_handle_redirect_or_display_qr_code)
                }
                "use_stripe_sdk" => Deserialize::begin(&mut self.use_stripe_sdk),
                "verify_with_microdeposits" => {
                    Deserialize::begin(&mut self.verify_with_microdeposits)
                }
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                blik_authorize: Some(None),
                cashapp_handle_redirect_or_display_qr_code: Some(None),
                pix_display_qr_code: Some(None),
                redirect_to_url: Some(None),
                type_: None,
                upi_handle_redirect_or_display_qr_code: Some(None),
                use_stripe_sdk: Some(None),
                verify_with_microdeposits: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    blik_authorize: Some(blik_authorize),
                    cashapp_handle_redirect_or_display_qr_code:
                        Some(cashapp_handle_redirect_or_display_qr_code),
                    pix_display_qr_code: Some(pix_display_qr_code),
                    redirect_to_url: Some(redirect_to_url),
                    type_: Some(type_),
                    upi_handle_redirect_or_display_qr_code:
                        Some(upi_handle_redirect_or_display_qr_code),
                    use_stripe_sdk: Some(use_stripe_sdk),
                    verify_with_microdeposits: Some(verify_with_microdeposits),
                } => Some(Self::Out {
                    blik_authorize,
                    cashapp_handle_redirect_or_display_qr_code,
                    pix_display_qr_code,
                    redirect_to_url,
                    type_,
                    upi_handle_redirect_or_display_qr_code,
                    use_stripe_sdk,
                    verify_with_microdeposits,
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

    impl ObjectDeser for SetupIntentNextAction {
        type Builder = SetupIntentNextActionBuilder;
    }

    impl FromValueOpt for SetupIntentNextAction {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = SetupIntentNextActionBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "blik_authorize" => b.blik_authorize = FromValueOpt::from_value(v),
                    "cashapp_handle_redirect_or_display_qr_code" => {
                        b.cashapp_handle_redirect_or_display_qr_code = FromValueOpt::from_value(v)
                    }
                    "pix_display_qr_code" => b.pix_display_qr_code = FromValueOpt::from_value(v),
                    "redirect_to_url" => b.redirect_to_url = FromValueOpt::from_value(v),
                    "type" => b.type_ = FromValueOpt::from_value(v),
                    "upi_handle_redirect_or_display_qr_code" => {
                        b.upi_handle_redirect_or_display_qr_code = FromValueOpt::from_value(v)
                    }
                    "use_stripe_sdk" => b.use_stripe_sdk = FromValueOpt::from_value(v),
                    "verify_with_microdeposits" => {
                        b.verify_with_microdeposits = FromValueOpt::from_value(v)
                    }
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
