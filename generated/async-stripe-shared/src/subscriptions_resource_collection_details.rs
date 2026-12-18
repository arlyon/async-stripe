/// Details about collection issues on the subscription.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct SubscriptionsResourceCollectionDetails {
    /// Information about a collection issue requiring attention, if any.
    pub requires_attention: Option<stripe_shared::SubscriptionsResourceRequiresAttention>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for SubscriptionsResourceCollectionDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("SubscriptionsResourceCollectionDetails").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct SubscriptionsResourceCollectionDetailsBuilder {
    requires_attention: Option<Option<stripe_shared::SubscriptionsResourceRequiresAttention>>,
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

    impl Deserialize for SubscriptionsResourceCollectionDetails {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<SubscriptionsResourceCollectionDetails>,
        builder: SubscriptionsResourceCollectionDetailsBuilder,
    }

    impl Visitor for Place<SubscriptionsResourceCollectionDetails> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: SubscriptionsResourceCollectionDetailsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for SubscriptionsResourceCollectionDetailsBuilder {
        type Out = SubscriptionsResourceCollectionDetails;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "requires_attention" => Deserialize::begin(&mut self.requires_attention),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { requires_attention: Some(None) }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { requires_attention: Some(requires_attention) } => {
                    Some(Self::Out { requires_attention })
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

    impl ObjectDeser for SubscriptionsResourceCollectionDetails {
        type Builder = SubscriptionsResourceCollectionDetailsBuilder;
    }

    impl FromValueOpt for SubscriptionsResourceCollectionDetails {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
