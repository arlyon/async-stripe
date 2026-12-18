/// Collection of signals for this payment evaluation.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct InsightsResourcesPaymentEvaluationSignals {
    /// The likelihood that a bot, agent, or automated process is responsible for this `PaymentEvaluation`.
    pub bot: Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>,
    /// The likelihood that this `PaymentEvaluation` is part of a card testing attack.
    pub card_testing: Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>,
    /// The likelihood that this `PaymentEvaluation` results in an early fraud warning.
    pub early_fraud_warning: Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>,
    /// The likelihood that this `PaymentEvaluation` results in a dispute with reason code `fraudulent`.
    pub fraudulent_dispute: Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>,
    pub fraudulent_payment: stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for InsightsResourcesPaymentEvaluationSignals {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("InsightsResourcesPaymentEvaluationSignals").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct InsightsResourcesPaymentEvaluationSignalsBuilder {
    bot: Option<Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>>,
    card_testing: Option<Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>>,
    early_fraud_warning: Option<Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>>,
    fraudulent_dispute: Option<Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>>,
    fraudulent_payment: Option<stripe_fraud::InsightsResourcesPaymentEvaluationSignalV2>,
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

    impl Deserialize for InsightsResourcesPaymentEvaluationSignals {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<InsightsResourcesPaymentEvaluationSignals>,
        builder: InsightsResourcesPaymentEvaluationSignalsBuilder,
    }

    impl Visitor for Place<InsightsResourcesPaymentEvaluationSignals> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: InsightsResourcesPaymentEvaluationSignalsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for InsightsResourcesPaymentEvaluationSignalsBuilder {
        type Out = InsightsResourcesPaymentEvaluationSignals;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "bot" => Deserialize::begin(&mut self.bot),
                "card_testing" => Deserialize::begin(&mut self.card_testing),
                "early_fraud_warning" => Deserialize::begin(&mut self.early_fraud_warning),
                "fraudulent_dispute" => Deserialize::begin(&mut self.fraudulent_dispute),
                "fraudulent_payment" => Deserialize::begin(&mut self.fraudulent_payment),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                bot: Some(None),
                card_testing: Some(None),
                early_fraud_warning: Some(None),
                fraudulent_dispute: Some(None),
                fraudulent_payment: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    bot: Some(bot),
                    card_testing: Some(card_testing),
                    early_fraud_warning: Some(early_fraud_warning),
                    fraudulent_dispute: Some(fraudulent_dispute),
                    fraudulent_payment: Some(fraudulent_payment),
                } => Some(Self::Out {
                    bot,
                    card_testing,
                    early_fraud_warning,
                    fraudulent_dispute,
                    fraudulent_payment,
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

    impl ObjectDeser for InsightsResourcesPaymentEvaluationSignals {
        type Builder = InsightsResourcesPaymentEvaluationSignalsBuilder;
    }

    impl FromValueOpt for InsightsResourcesPaymentEvaluationSignals {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
