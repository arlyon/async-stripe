#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs {
    pub tax:
        Option<stripe_shared::PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputsResourceTax>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputsBuilder {
    tax: Option<
        Option<stripe_shared::PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputsResourceTax>,
    >,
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

    impl Deserialize for PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs>,
        builder: PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputsBuilder,
    }

    impl Visitor for Place<PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder:
                    PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputsBuilder {
        type Out = PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "tax" => Deserialize::begin(&mut self.tax),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { tax: Some(None) }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { tax: Some(tax) } => Some(Self::Out { tax }),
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

    impl ObjectDeser for PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs {
        type Builder = PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputsBuilder;
    }

    impl FromValueOpt for PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputs {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b =
                PaymentFlowsPaymentIntentAsyncWorkflowsResourceInputsBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "tax" => b.tax = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
