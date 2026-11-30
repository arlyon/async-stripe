/// Details about the request forwarded to the destination endpoint.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct ForwardedRequestDetails {
    /// The body payload to send to the destination endpoint.
    pub body: String,
    /// The headers to include in the forwarded request.
    /// Can be omitted if no additional headers (excluding Stripe-generated ones such as the Content-Type header) should be included.
    pub headers: Vec<stripe_misc::ForwardedRequestHeader>,
    /// The HTTP method used to call the destination endpoint.
    pub http_method: ForwardedRequestDetailsHttpMethod,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ForwardedRequestDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ForwardedRequestDetails").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct ForwardedRequestDetailsBuilder {
    body: Option<String>,
    headers: Option<Vec<stripe_misc::ForwardedRequestHeader>>,
    http_method: Option<ForwardedRequestDetailsHttpMethod>,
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

    impl Deserialize for ForwardedRequestDetails {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<ForwardedRequestDetails>,
        builder: ForwardedRequestDetailsBuilder,
    }

    impl Visitor for Place<ForwardedRequestDetails> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: ForwardedRequestDetailsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for ForwardedRequestDetailsBuilder {
        type Out = ForwardedRequestDetails;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "body" => Deserialize::begin(&mut self.body),
                "headers" => Deserialize::begin(&mut self.headers),
                "http_method" => Deserialize::begin(&mut self.http_method),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { body: None, headers: None, http_method: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    body: Some(body),
                    headers: Some(headers),
                    http_method: Some(http_method),
                } => Some(Self::Out { body, headers, http_method }),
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

    impl ObjectDeser for ForwardedRequestDetails {
        type Builder = ForwardedRequestDetailsBuilder;
    }

    impl FromValueOpt for ForwardedRequestDetails {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = ForwardedRequestDetailsBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "body" => b.body = FromValueOpt::from_value(v),
                    "headers" => b.headers = FromValueOpt::from_value(v),
                    "http_method" => b.http_method = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
/// The HTTP method used to call the destination endpoint.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum ForwardedRequestDetailsHttpMethod {
    Post,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl ForwardedRequestDetailsHttpMethod {
    pub fn as_str(&self) -> &str {
        use ForwardedRequestDetailsHttpMethod::*;
        match self {
            Post => "POST",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for ForwardedRequestDetailsHttpMethod {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use ForwardedRequestDetailsHttpMethod::*;
        match s {
            "POST" => Ok(Post),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "ForwardedRequestDetailsHttpMethod"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for ForwardedRequestDetailsHttpMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for ForwardedRequestDetailsHttpMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ForwardedRequestDetailsHttpMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(ForwardedRequestDetailsHttpMethod)).finish_non_exhaustive()
    }
}
#[cfg(feature = "serialize")]
impl serde::Serialize for ForwardedRequestDetailsHttpMethod {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
impl miniserde::Deserialize for ForwardedRequestDetailsHttpMethod {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        crate::Place::new(out)
    }
}

impl miniserde::de::Visitor for crate::Place<ForwardedRequestDetailsHttpMethod> {
    fn string(&mut self, s: &str) -> miniserde::Result<()> {
        use std::str::FromStr;
        self.out = Some(ForwardedRequestDetailsHttpMethod::from_str(s).expect("infallible"));
        Ok(())
    }
}

stripe_types::impl_from_val_with_from_str!(ForwardedRequestDetailsHttpMethod);
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for ForwardedRequestDetailsHttpMethod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
