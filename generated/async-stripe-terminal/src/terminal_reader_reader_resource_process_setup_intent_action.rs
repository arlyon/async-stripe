/// Represents a reader action to process a setup intent
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalReaderReaderResourceProcessSetupIntentAction {
    /// ID of a card PaymentMethod generated from the card_present PaymentMethod that may be attached to a Customer for future transactions.
    /// Only present if it was possible to generate a card PaymentMethod.
    pub generated_card: Option<String>,
    pub process_config: Option<stripe_terminal::TerminalReaderReaderResourceProcessSetupConfig>,
    /// Most recent SetupIntent processed by the reader.
    pub setup_intent: stripe_types::Expandable<stripe_shared::SetupIntent>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalReaderReaderResourceProcessSetupIntentAction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalReaderReaderResourceProcessSetupIntentAction")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalReaderReaderResourceProcessSetupIntentActionBuilder {
    generated_card: Option<Option<String>>,
    process_config: Option<Option<stripe_terminal::TerminalReaderReaderResourceProcessSetupConfig>>,
    setup_intent: Option<stripe_types::Expandable<stripe_shared::SetupIntent>>,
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

    impl Deserialize for TerminalReaderReaderResourceProcessSetupIntentAction {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalReaderReaderResourceProcessSetupIntentAction>,
        builder: TerminalReaderReaderResourceProcessSetupIntentActionBuilder,
    }

    impl Visitor for Place<TerminalReaderReaderResourceProcessSetupIntentAction> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalReaderReaderResourceProcessSetupIntentActionBuilder::deser_default(
                ),
            }))
        }
    }

    impl MapBuilder for TerminalReaderReaderResourceProcessSetupIntentActionBuilder {
        type Out = TerminalReaderReaderResourceProcessSetupIntentAction;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "generated_card" => Deserialize::begin(&mut self.generated_card),
                "process_config" => Deserialize::begin(&mut self.process_config),
                "setup_intent" => Deserialize::begin(&mut self.setup_intent),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { generated_card: Some(None), process_config: Some(None), setup_intent: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    generated_card: Some(generated_card),
                    process_config: Some(process_config),
                    setup_intent: Some(setup_intent),
                } => Some(Self::Out { generated_card, process_config, setup_intent }),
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

    impl ObjectDeser for TerminalReaderReaderResourceProcessSetupIntentAction {
        type Builder = TerminalReaderReaderResourceProcessSetupIntentActionBuilder;
    }

    impl FromValueOpt for TerminalReaderReaderResourceProcessSetupIntentAction {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b =
                TerminalReaderReaderResourceProcessSetupIntentActionBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "generated_card" => b.generated_card = FromValueOpt::from_value(v),
                    "process_config" => b.process_config = FromValueOpt::from_value(v),
                    "setup_intent" => b.setup_intent = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
