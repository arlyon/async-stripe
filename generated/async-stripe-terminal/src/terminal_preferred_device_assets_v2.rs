/// Preferred device assets to use for the deployment
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalPreferredDeviceAssetsV2 {
    pub android_apk: stripe_terminal::TerminalPreferredDeviceAssetsV2ResourceAndroidApk,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalPreferredDeviceAssetsV2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalPreferredDeviceAssetsV2").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalPreferredDeviceAssetsV2Builder {
    android_apk: Option<stripe_terminal::TerminalPreferredDeviceAssetsV2ResourceAndroidApk>,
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

    impl Deserialize for TerminalPreferredDeviceAssetsV2 {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalPreferredDeviceAssetsV2>,
        builder: TerminalPreferredDeviceAssetsV2Builder,
    }

    impl Visitor for Place<TerminalPreferredDeviceAssetsV2> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: TerminalPreferredDeviceAssetsV2Builder::deser_default(),
            }))
        }
    }

    impl MapBuilder for TerminalPreferredDeviceAssetsV2Builder {
        type Out = TerminalPreferredDeviceAssetsV2;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "android_apk" => Deserialize::begin(&mut self.android_apk),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { android_apk: None }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self { android_apk: Some(android_apk) } => Some(Self::Out { android_apk }),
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

    impl ObjectDeser for TerminalPreferredDeviceAssetsV2 {
        type Builder = TerminalPreferredDeviceAssetsV2Builder;
    }

    impl FromValueOpt for TerminalPreferredDeviceAssetsV2 {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
