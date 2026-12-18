/// The invoice whose finalization failed and when it failed.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct SubscriptionsResourceFailedInvoiceFinalization {
    /// Unix timestamp in seconds when the invoice failed finalization.
    pub failed_at: stripe_types::Timestamp,
    /// ID of the invoice that failed finalization.
    pub invoice: stripe_types::Expandable<stripe_shared::Invoice>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for SubscriptionsResourceFailedInvoiceFinalization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("SubscriptionsResourceFailedInvoiceFinalization").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct SubscriptionsResourceFailedInvoiceFinalizationBuilder {
    failed_at: Option<stripe_types::Timestamp>,
    invoice: Option<stripe_types::Expandable<stripe_shared::Invoice>>,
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

    impl Deserialize for SubscriptionsResourceFailedInvoiceFinalization {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<SubscriptionsResourceFailedInvoiceFinalization>,
        builder: SubscriptionsResourceFailedInvoiceFinalizationBuilder,
    }

    impl Visitor for Place<SubscriptionsResourceFailedInvoiceFinalization> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: SubscriptionsResourceFailedInvoiceFinalizationBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for SubscriptionsResourceFailedInvoiceFinalizationBuilder {
        type Out = SubscriptionsResourceFailedInvoiceFinalization;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "failed_at" => Deserialize::begin(&mut self.failed_at),
                "invoice" => Deserialize::begin(&mut self.invoice),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { failed_at: None, invoice: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { failed_at: Some(failed_at), invoice: Some(invoice) } => {
                    Some(Self::Out { failed_at, invoice })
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

    impl ObjectDeser for SubscriptionsResourceFailedInvoiceFinalization {
        type Builder = SubscriptionsResourceFailedInvoiceFinalizationBuilder;
    }

    impl FromValueOpt for SubscriptionsResourceFailedInvoiceFinalization {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
