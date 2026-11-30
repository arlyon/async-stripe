#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent {
    /// The invoice item that generated this line item
    pub invoice_item: Option<String>,
    /// Whether this is a proration
    pub proration: bool,
    /// Additional details for proration line items
    pub proration_details:
        Option<stripe_shared::BillingBillResourceInvoicingLinesCommonProrationDetails>,
    /// The subscription that the subscription item belongs to
    pub subscription: Option<String>,
    /// The subscription item that generated this line item
    pub subscription_item: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug
    for BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(
            "BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent",
        )
        .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParentBuilder {
    invoice_item: Option<Option<String>>,
    proration: Option<bool>,
    proration_details:
        Option<Option<stripe_shared::BillingBillResourceInvoicingLinesCommonProrationDetails>>,
    subscription: Option<Option<String>>,
    subscription_item: Option<String>,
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

    impl Deserialize for BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<
            BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent,
        >,
        builder:
            BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParentBuilder,
    }

    impl Visitor
        for Place<BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent>
    {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParentBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder
        for BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParentBuilder
    {
        type Out = BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "invoice_item" => Deserialize::begin(&mut self.invoice_item),
                "proration" => Deserialize::begin(&mut self.proration),
                "proration_details" => Deserialize::begin(&mut self.proration_details),
                "subscription" => Deserialize::begin(&mut self.subscription),
                "subscription_item" => Deserialize::begin(&mut self.subscription_item),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                invoice_item: Some(None),
                proration: None,
                proration_details: Some(None),
                subscription: Some(None),
                subscription_item: None,
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    invoice_item: Some(invoice_item),
                    proration: Some(proration),
                    proration_details: Some(proration_details),
                    subscription: Some(subscription),
                    subscription_item: Some(subscription_item),
                } => Some(Self::Out {
                    invoice_item,
                    proration,
                    proration_details,
                    subscription,
                    subscription_item,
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

    impl ObjectDeser for BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent {
        type Builder =
            BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParentBuilder;
    }

    impl FromValueOpt
        for BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParent
    {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = BillingBillResourceInvoicingLinesParentsInvoiceLineItemSubscriptionItemParentBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "invoice_item" => b.invoice_item = FromValueOpt::from_value(v),
                    "proration" => b.proration = FromValueOpt::from_value(v),
                    "proration_details" => b.proration_details = FromValueOpt::from_value(v),
                    "subscription" => b.subscription = FromValueOpt::from_value(v),
                    "subscription_item" => b.subscription_item = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
