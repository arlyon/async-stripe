/// Represents a reader action to confirm a payment
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalReaderReaderResourceConfirmPaymentIntentAction {
    pub confirm_config: Option<stripe_terminal::TerminalReaderReaderResourceConfirmConfig>,
    /// Most recent PaymentIntent processed by the reader.
    pub payment_intent: stripe_types::Expandable<stripe_shared::PaymentIntent>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalReaderReaderResourceConfirmPaymentIntentAction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalReaderReaderResourceConfirmPaymentIntentAction")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalReaderReaderResourceConfirmPaymentIntentActionBuilder {
    confirm_config: Option<Option<stripe_terminal::TerminalReaderReaderResourceConfirmConfig>>,
    payment_intent: Option<stripe_types::Expandable<stripe_shared::PaymentIntent>>,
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

    impl Deserialize for TerminalReaderReaderResourceConfirmPaymentIntentAction {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalReaderReaderResourceConfirmPaymentIntentAction>,
        builder: TerminalReaderReaderResourceConfirmPaymentIntentActionBuilder,
    }

    impl Visitor for Place<TerminalReaderReaderResourceConfirmPaymentIntentAction> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder:
                    TerminalReaderReaderResourceConfirmPaymentIntentActionBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalReaderReaderResourceConfirmPaymentIntentActionBuilder {
        type Out = TerminalReaderReaderResourceConfirmPaymentIntentAction;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "confirm_config" => Deserialize::begin(&mut self.confirm_config),
                "payment_intent" => Deserialize::begin(&mut self.payment_intent),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { confirm_config: Some(None), payment_intent: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    confirm_config: Some(confirm_config),
                    payment_intent: Some(payment_intent),
                } => Some(Self::Out { confirm_config, payment_intent }),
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

    impl ObjectDeser for TerminalReaderReaderResourceConfirmPaymentIntentAction {
        type Builder = TerminalReaderReaderResourceConfirmPaymentIntentActionBuilder;
    }

    impl FromValueOpt for TerminalReaderReaderResourceConfirmPaymentIntentAction {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b =
                TerminalReaderReaderResourceConfirmPaymentIntentActionBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "confirm_config" => b.confirm_config = FromValueOpt::from_value(v),
                    "payment_intent" => b.payment_intent = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
