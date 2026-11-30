#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided {
    /// The invoice to which the reinstated billing credits were originally applied.
    pub invoice: stripe_types::Expandable<stripe_shared::Invoice>,
    /// The invoice line item to which the reinstated billing credits were originally applied.
    pub invoice_line_item: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoidedBuilder {
    invoice: Option<stripe_types::Expandable<stripe_shared::Invoice>>,
    invoice_line_item: Option<String>,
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

    impl Deserialize for BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided>,
        builder: BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoidedBuilder,
    }

    impl Visitor for Place<BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoidedBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder for BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoidedBuilder {
        type Out = BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "invoice" => Deserialize::begin(&mut self.invoice),
                "invoice_line_item" => Deserialize::begin(&mut self.invoice_line_item),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { invoice: None, invoice_line_item: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { invoice: Some(invoice), invoice_line_item: Some(invoice_line_item) } => {
                    Some(Self::Out { invoice, invoice_line_item })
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

    impl ObjectDeser for BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided {
        type Builder = BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoidedBuilder;
    }

    impl FromValueOpt for BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoided {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = BillingCreditGrantsResourceBalanceCreditsApplicationInvoiceVoidedBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "invoice" => b.invoice = FromValueOpt::from_value(v),
                    "invoice_line_item" => b.invoice_line_item = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
