#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct BankConnectionsResourceTransactionResourceStatusTransitions {
    /// Time at which this transaction posted. Measured in seconds since the Unix epoch.
    pub posted_at: Option<stripe_types::Timestamp>,
    /// Time at which this transaction was voided. Measured in seconds since the Unix epoch.
    pub void_at: Option<stripe_types::Timestamp>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for BankConnectionsResourceTransactionResourceStatusTransitions {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("BankConnectionsResourceTransactionResourceStatusTransitions")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct BankConnectionsResourceTransactionResourceStatusTransitionsBuilder {
    posted_at: Option<Option<stripe_types::Timestamp>>,
    void_at: Option<Option<stripe_types::Timestamp>>,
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

    impl Deserialize for BankConnectionsResourceTransactionResourceStatusTransitions {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<BankConnectionsResourceTransactionResourceStatusTransitions>,
        builder: BankConnectionsResourceTransactionResourceStatusTransitionsBuilder,
    }

    impl Visitor for Place<BankConnectionsResourceTransactionResourceStatusTransitions> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: BankConnectionsResourceTransactionResourceStatusTransitionsBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder for BankConnectionsResourceTransactionResourceStatusTransitionsBuilder {
        type Out = BankConnectionsResourceTransactionResourceStatusTransitions;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "posted_at" => Deserialize::begin(&mut self.posted_at),
                "void_at" => Deserialize::begin(&mut self.void_at),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { posted_at: Some(None), void_at: Some(None) }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { posted_at: Some(posted_at), void_at: Some(void_at) } => {
                    Some(Self::Out { posted_at, void_at })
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

    impl ObjectDeser for BankConnectionsResourceTransactionResourceStatusTransitions {
        type Builder = BankConnectionsResourceTransactionResourceStatusTransitionsBuilder;
    }

    impl FromValueOpt for BankConnectionsResourceTransactionResourceStatusTransitions {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b =
                BankConnectionsResourceTransactionResourceStatusTransitionsBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "posted_at" => b.posted_at = FromValueOpt::from_value(v),
                    "void_at" => b.void_at = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
