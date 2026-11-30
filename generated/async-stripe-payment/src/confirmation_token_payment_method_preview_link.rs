#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ConfirmationTokenPaymentMethodPreviewLink {
    /// Account owner's email address.
    pub email: Option<String>,
    /// \[Deprecated\] This is a legacy parameter that no longer has any function.
    pub persistent_token: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ConfirmationTokenPaymentMethodPreviewLink {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ConfirmationTokenPaymentMethodPreviewLink").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ConfirmationTokenPaymentMethodPreviewLinkBuilder {
    email: Option<Option<String>>,
    persistent_token: Option<Option<String>>,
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

    impl Deserialize for ConfirmationTokenPaymentMethodPreviewLink {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ConfirmationTokenPaymentMethodPreviewLink>,
        builder: ConfirmationTokenPaymentMethodPreviewLinkBuilder,
    }

    impl Visitor for Place<ConfirmationTokenPaymentMethodPreviewLink> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: ConfirmationTokenPaymentMethodPreviewLinkBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for ConfirmationTokenPaymentMethodPreviewLinkBuilder {
        type Out = ConfirmationTokenPaymentMethodPreviewLink;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "email" => Deserialize::begin(&mut self.email),
                "persistent_token" => Deserialize::begin(&mut self.persistent_token),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { email: Some(None), persistent_token: Some(None) }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { email: Some(email), persistent_token: Some(persistent_token) } => {
                    Some(Self::Out { email, persistent_token })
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

    impl ObjectDeser for ConfirmationTokenPaymentMethodPreviewLink {
        type Builder = ConfirmationTokenPaymentMethodPreviewLinkBuilder;
    }

    impl FromValueOpt for ConfirmationTokenPaymentMethodPreviewLink {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = ConfirmationTokenPaymentMethodPreviewLinkBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "email" => b.email = FromValueOpt::from_value(v),
                    "persistent_token" => b.persistent_token = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
