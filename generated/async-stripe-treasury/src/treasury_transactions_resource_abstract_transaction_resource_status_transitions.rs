#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions {
    /// Timestamp describing when the Transaction changed status to `posted`.
    pub posted_at: Option<stripe_types::Timestamp>,
    /// Timestamp describing when the Transaction changed status to `void`.
    pub void_at: Option<stripe_types::Timestamp>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitionsBuilder {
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

    impl Deserialize for TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<
            TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions,
        >,
        builder: TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitionsBuilder,
    }

    impl Visitor for Place<TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitionsBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder
        for TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitionsBuilder
    {
        type Out = TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions;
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

    impl ObjectDeser for TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions {
        type Builder =
            TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitionsBuilder;
    }

    impl FromValueOpt for TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitions {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = TreasuryTransactionsResourceAbstractTransactionResourceStatusTransitionsBuilder::deser_default();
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
