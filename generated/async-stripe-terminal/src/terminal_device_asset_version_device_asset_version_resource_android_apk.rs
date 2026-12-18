#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk {
    pub app_review: stripe_terminal::TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview,
    /// Positive integer used to determine whether one version is more recent than another, with higher numbers indicating more recent versions.
    pub version_code: Option<i64>,
    /// String version number shown to users
    pub version_name: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk")
            .finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApkBuilder {
    app_review:
        Option<stripe_terminal::TerminalDeviceAssetVersionDeviceAssetVersionResourceAppReview>,
    version_code: Option<Option<i64>>,
    version_name: Option<Option<String>>,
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

    impl Deserialize for TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk>,
        builder: TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApkBuilder,
    }

    impl Visitor for Place<TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
            out: &mut self.out,
            builder: TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApkBuilder::deser_default(),
        }))
        }
    }

    impl MapBuilder for TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApkBuilder {
        type Out = TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "app_review" => Deserialize::begin(&mut self.app_review),
                "version_code" => Deserialize::begin(&mut self.version_code),
                "version_name" => Deserialize::begin(&mut self.version_name),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self { app_review: None, version_code: Some(None), version_name: Some(None) }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    app_review: Some(app_review),
                    version_code: Some(version_code),
                    version_name: Some(version_name),
                } => Some(Self::Out { app_review, version_code, version_name }),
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

    impl ObjectDeser for TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk {
        type Builder = TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApkBuilder;
    }

    impl FromValueOpt for TerminalDeviceAssetVersionDeviceAssetVersionResourceAndroidApk {
        fn from_value(v: Value) -> Option<Self> {
            stripe_types::miniserde_helpers::from_value_via_deserialize(v)
        }
    }
};
