#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PortalFlowsFlowSubscriptionUpdateConfirm {
    /// The coupon or promotion code to apply to this subscription update.
    pub discounts: Option<Vec<stripe_billing::PortalFlowsSubscriptionUpdateConfirmDiscount>>,
    /// The [subscription item](https://docs.stripe.com/api/subscription_items) to be updated through this flow.
    /// Currently, only up to one may be specified and subscriptions with multiple items are not updatable.
    pub items: Vec<stripe_billing::PortalFlowsSubscriptionUpdateConfirmItem>,
    /// The ID of the subscription to be updated.
    pub subscription: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PortalFlowsFlowSubscriptionUpdateConfirm {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PortalFlowsFlowSubscriptionUpdateConfirm").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PortalFlowsFlowSubscriptionUpdateConfirmBuilder {
    discounts: Option<Option<Vec<stripe_billing::PortalFlowsSubscriptionUpdateConfirmDiscount>>>,
    items: Option<Vec<stripe_billing::PortalFlowsSubscriptionUpdateConfirmItem>>,
    subscription: Option<String>,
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

    impl Deserialize for PortalFlowsFlowSubscriptionUpdateConfirm {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<PortalFlowsFlowSubscriptionUpdateConfirm>,
        builder: PortalFlowsFlowSubscriptionUpdateConfirmBuilder,
    }

    impl Visitor for Place<PortalFlowsFlowSubscriptionUpdateConfirm> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: PortalFlowsFlowSubscriptionUpdateConfirmBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for PortalFlowsFlowSubscriptionUpdateConfirmBuilder {
        type Out = PortalFlowsFlowSubscriptionUpdateConfirm;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "discounts" => Deserialize::begin(&mut self.discounts),
                "items" => Deserialize::begin(&mut self.items),
                "subscription" => Deserialize::begin(&mut self.subscription),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { discounts: Some(None), items: None, subscription: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    discounts: Some(discounts),
                    items: Some(items),
                    subscription: Some(subscription),
                } => Some(Self::Out { discounts, items, subscription }),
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

    impl ObjectDeser for PortalFlowsFlowSubscriptionUpdateConfirm {
        type Builder = PortalFlowsFlowSubscriptionUpdateConfirmBuilder;
    }

    impl FromValueOpt for PortalFlowsFlowSubscriptionUpdateConfirm {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = PortalFlowsFlowSubscriptionUpdateConfirmBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "discounts" => b.discounts = FromValueOpt::from_value(v),
                    "items" => b.items = FromValueOpt::from_value(v),
                    "subscription" => b.subscription = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
