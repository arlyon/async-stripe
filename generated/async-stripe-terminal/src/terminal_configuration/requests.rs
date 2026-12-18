use stripe_client_core::{
    RequestBuilder, StripeBlockingClient, StripeClient, StripeMethod, StripeRequest,
};

/// Deletes a `Configuration` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct DeleteTerminalConfiguration {
    configuration: stripe_terminal::TerminalConfigurationId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for DeleteTerminalConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("DeleteTerminalConfiguration").finish_non_exhaustive()
    }
}
impl DeleteTerminalConfiguration {
    /// Construct a new `DeleteTerminalConfiguration`.
    pub fn new(configuration: impl Into<stripe_terminal::TerminalConfigurationId>) -> Self {
        Self { configuration: configuration.into() }
    }
}
impl DeleteTerminalConfiguration {
    /// Send the request and return the deserialized response.
    pub async fn send<C: StripeClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send(client).await
    }

    /// Send the request and return the deserialized response, blocking until completion.
    pub fn send_blocking<C: StripeBlockingClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send_blocking(client)
    }
}

impl StripeRequest for DeleteTerminalConfiguration {
    type Output = stripe_terminal::DeletedTerminalConfiguration;

    fn build(&self) -> RequestBuilder {
        let configuration = &self.configuration;
        RequestBuilder::new(
            StripeMethod::Delete,
            format!("/terminal/configurations/{configuration}"),
        )
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ListTerminalConfigurationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    ending_before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_account_default: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    starting_after: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalConfigurationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalConfigurationBuilder").finish_non_exhaustive()
    }
}
impl ListTerminalConfigurationBuilder {
    fn new() -> Self {
        Self {
            ending_before: None,
            expand: None,
            is_account_default: None,
            limit: None,
            starting_after: None,
        }
    }
}
/// Returns a list of `Configuration` objects.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ListTerminalConfiguration {
    inner: ListTerminalConfigurationBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalConfiguration").finish_non_exhaustive()
    }
}
impl ListTerminalConfiguration {
    /// Construct a new `ListTerminalConfiguration`.
    pub fn new() -> Self {
        Self { inner: ListTerminalConfigurationBuilder::new() }
    }
    /// A cursor for use in pagination.
    /// `ending_before` is an object ID that defines your place in the list.
    /// For instance, if you make a list request and receive 100 objects, starting with `obj_bar`, your subsequent call can include `ending_before=obj_bar` in order to fetch the previous page of the list.
    pub fn ending_before(mut self, ending_before: impl Into<String>) -> Self {
        self.inner.ending_before = Some(ending_before.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// if present, only return the account default or non-default configurations.
    pub fn is_account_default(mut self, is_account_default: impl Into<bool>) -> Self {
        self.inner.is_account_default = Some(is_account_default.into());
        self
    }
    /// A limit on the number of objects to be returned.
    /// Limit can range between 1 and 100, and the default is 10.
    pub fn limit(mut self, limit: impl Into<i64>) -> Self {
        self.inner.limit = Some(limit.into());
        self
    }
    /// A cursor for use in pagination.
    /// `starting_after` is an object ID that defines your place in the list.
    /// For instance, if you make a list request and receive 100 objects, ending with `obj_foo`, your subsequent call can include `starting_after=obj_foo` in order to fetch the next page of the list.
    pub fn starting_after(mut self, starting_after: impl Into<String>) -> Self {
        self.inner.starting_after = Some(starting_after.into());
        self
    }
}
impl Default for ListTerminalConfiguration {
    fn default() -> Self {
        Self::new()
    }
}
impl ListTerminalConfiguration {
    /// Send the request and return the deserialized response.
    pub async fn send<C: StripeClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send(client).await
    }

    /// Send the request and return the deserialized response, blocking until completion.
    pub fn send_blocking<C: StripeBlockingClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send_blocking(client)
    }

    pub fn paginate(
        &self,
    ) -> stripe_client_core::ListPaginator<stripe_types::List<stripe_terminal::TerminalConfiguration>>
    {
        stripe_client_core::ListPaginator::new_list("/terminal/configurations", &self.inner)
    }
}

impl StripeRequest for ListTerminalConfiguration {
    type Output = stripe_types::List<stripe_terminal::TerminalConfiguration>;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Get, "/terminal/configurations").query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct RetrieveTerminalConfigurationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalConfigurationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalConfigurationBuilder").finish_non_exhaustive()
    }
}
impl RetrieveTerminalConfigurationBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Retrieves a `Configuration` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct RetrieveTerminalConfiguration {
    inner: RetrieveTerminalConfigurationBuilder,
    configuration: stripe_terminal::TerminalConfigurationId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalConfiguration").finish_non_exhaustive()
    }
}
impl RetrieveTerminalConfiguration {
    /// Construct a new `RetrieveTerminalConfiguration`.
    pub fn new(configuration: impl Into<stripe_terminal::TerminalConfigurationId>) -> Self {
        Self {
            configuration: configuration.into(),
            inner: RetrieveTerminalConfigurationBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl RetrieveTerminalConfiguration {
    /// Send the request and return the deserialized response.
    pub async fn send<C: StripeClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send(client).await
    }

    /// Send the request and return the deserialized response, blocking until completion.
    pub fn send_blocking<C: StripeBlockingClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send_blocking(client)
    }
}

impl StripeRequest for RetrieveTerminalConfiguration {
    type Output = RetrieveTerminalConfigurationReturned;

    fn build(&self) -> RequestBuilder {
        let configuration = &self.configuration;
        RequestBuilder::new(StripeMethod::Get, format!("/terminal/configurations/{configuration}"))
            .query(&self.inner)
    }
}
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
#[cfg_attr(any(feature = "deserialize", feature = "serialize"), serde(untagged))]
pub enum RetrieveTerminalConfigurationReturned {
    TerminalConfiguration(stripe_terminal::TerminalConfiguration),
    DeletedTerminalConfiguration(stripe_terminal::DeletedTerminalConfiguration),
}

#[derive(Default)]
pub struct RetrieveTerminalConfigurationReturnedBuilder {
    inner: stripe_types::miniserde_helpers::MaybeDeletedBuilderInner,
}

const _: () = {
    use miniserde::de::{Map, Visitor};
    use miniserde::json::Value;
    use miniserde::{Deserialize, Result, make_place};
    use stripe_types::MapBuilder;
    use stripe_types::miniserde_helpers::FromValueOpt;

    use super::*;

    make_place!(Place);

    struct Builder<'a> {
        out: &'a mut Option<RetrieveTerminalConfigurationReturned>,
        builder: RetrieveTerminalConfigurationReturnedBuilder,
    }

    impl Deserialize for RetrieveTerminalConfigurationReturned {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    impl Visitor for Place<RetrieveTerminalConfigurationReturned> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder { out: &mut self.out, builder: Default::default() }))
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

    impl MapBuilder for RetrieveTerminalConfigurationReturnedBuilder {
        type Out = RetrieveTerminalConfigurationReturned;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            self.inner.key_inner(k)
        }

        fn deser_default() -> Self {
            Self::default()
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            let (deleted, o) = self.inner.finish_inner()?;
            Some(if deleted {
                RetrieveTerminalConfigurationReturned::DeletedTerminalConfiguration(
                    FromValueOpt::from_value(Value::Object(o))?,
                )
            } else {
                RetrieveTerminalConfigurationReturned::TerminalConfiguration(
                    FromValueOpt::from_value(Value::Object(o))?,
                )
            })
        }
    }

    impl stripe_types::ObjectDeser for RetrieveTerminalConfigurationReturned {
        type Builder = RetrieveTerminalConfigurationReturnedBuilder;
    }
};

#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalConfigurationReturned {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalConfigurationReturned").finish_non_exhaustive()
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct CreateTerminalConfigurationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    bbpos_wisepad3: Option<CreateTerminalConfigurationBbposWisepad3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bbpos_wisepos_e: Option<BbposWisePose>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cellular: Option<Cellular>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    offline: Option<Offline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reader_security: Option<ReaderSecurity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reboot_window: Option<RebootWindow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stripe_s700: Option<CreateTerminalConfigurationStripeS700>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stripe_s710: Option<CreateTerminalConfigurationStripeS710>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stripe_t600: Option<CreateTerminalConfigurationStripeT600>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tipping: Option<Tipping>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_m425: Option<CreateTerminalConfigurationVerifoneM425>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_p400: Option<CreateTerminalConfigurationVerifoneP400>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_p630: Option<CreateTerminalConfigurationVerifoneP630>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_ux700: Option<CreateTerminalConfigurationVerifoneUx700>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_v660p: Option<CreateTerminalConfigurationVerifoneV660p>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wifi: Option<CreateTerminalConfigurationWifi>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationBuilder").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationBuilder {
    fn new() -> Self {
        Self {
            bbpos_wisepad3: None,
            bbpos_wisepos_e: None,
            cellular: None,
            expand: None,
            name: None,
            offline: None,
            reader_security: None,
            reboot_window: None,
            stripe_s700: None,
            stripe_s710: None,
            stripe_t600: None,
            tipping: None,
            verifone_m425: None,
            verifone_p400: None,
            verifone_p630: None,
            verifone_ux700: None,
            verifone_v660p: None,
            wifi: None,
        }
    }
}
/// An object containing device type specific settings for BBPOS WisePad 3 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationBbposWisepad3 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationBbposWisepad3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationBbposWisepad3").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationBbposWisepad3 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationBbposWisepad3 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Stripe S700 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationStripeS700 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationStripeS700 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationStripeS700").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationStripeS700 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationStripeS700 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Stripe S710 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationStripeS710 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationStripeS710 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationStripeS710").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationStripeS710 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationStripeS710 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Stripe T600 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationStripeT600 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationStripeT600 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationStripeT600").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationStripeT600 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationStripeT600 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone M425 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationVerifoneM425 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationVerifoneM425 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationVerifoneM425").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationVerifoneM425 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationVerifoneM425 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone P400 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationVerifoneP400 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationVerifoneP400 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationVerifoneP400").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationVerifoneP400 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationVerifoneP400 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone P630 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationVerifoneP630 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationVerifoneP630 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationVerifoneP630").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationVerifoneP630 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationVerifoneP630 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone UX700 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationVerifoneUx700 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationVerifoneUx700 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationVerifoneUx700").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationVerifoneUx700 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationVerifoneUx700 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone V660p readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationVerifoneV660p {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationVerifoneV660p {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationVerifoneV660p").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationVerifoneV660p {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for CreateTerminalConfigurationVerifoneV660p {
    fn default() -> Self {
        Self::new()
    }
}
/// Configurations for connecting to a WiFi network.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfigurationWifi {
    /// Credentials for a WPA-Enterprise WiFi network using the EAP-PEAP authentication method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_eap_peap: Option<EnterprisePeapConfig>,
    /// Credentials for a WPA-Enterprise WiFi network using the EAP-TLS authentication method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_eap_tls: Option<EnterpriseTlsConfig>,
    /// Credentials for a WPA-Personal WiFi network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personal_psk: Option<PersonalPskConfig>,
    /// Security type of the WiFi network.
    /// Fill out the hash with the corresponding name to provide the set of credentials for this security type.
    #[serde(rename = "type")]
    pub type_: CreateTerminalConfigurationWifiType,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationWifi {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfigurationWifi").finish_non_exhaustive()
    }
}
impl CreateTerminalConfigurationWifi {
    pub fn new(type_: impl Into<CreateTerminalConfigurationWifiType>) -> Self {
        Self {
            enterprise_eap_peap: None,
            enterprise_eap_tls: None,
            personal_psk: None,
            type_: type_.into(),
        }
    }
}
/// Security type of the WiFi network.
/// Fill out the hash with the corresponding name to provide the set of credentials for this security type.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateTerminalConfigurationWifiType {
    EnterpriseEapPeap,
    EnterpriseEapTls,
    PersonalPsk,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateTerminalConfigurationWifiType {
    pub fn as_str(&self) -> &str {
        use CreateTerminalConfigurationWifiType::*;
        match self {
            EnterpriseEapPeap => "enterprise_eap_peap",
            EnterpriseEapTls => "enterprise_eap_tls",
            PersonalPsk => "personal_psk",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateTerminalConfigurationWifiType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateTerminalConfigurationWifiType::*;
        match s {
            "enterprise_eap_peap" => Ok(EnterpriseEapPeap),
            "enterprise_eap_tls" => Ok(EnterpriseEapTls),
            "personal_psk" => Ok(PersonalPsk),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateTerminalConfigurationWifiType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateTerminalConfigurationWifiType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateTerminalConfigurationWifiType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfigurationWifiType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateTerminalConfigurationWifiType)).finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateTerminalConfigurationWifiType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateTerminalConfigurationWifiType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Creates a new `Configuration` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalConfiguration {
    inner: CreateTerminalConfigurationBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalConfiguration").finish_non_exhaustive()
    }
}
impl CreateTerminalConfiguration {
    /// Construct a new `CreateTerminalConfiguration`.
    pub fn new() -> Self {
        Self { inner: CreateTerminalConfigurationBuilder::new() }
    }
    /// An object containing device type specific settings for BBPOS WisePad 3 readers.
    pub fn bbpos_wisepad3(
        mut self,
        bbpos_wisepad3: impl Into<CreateTerminalConfigurationBbposWisepad3>,
    ) -> Self {
        self.inner.bbpos_wisepad3 = Some(bbpos_wisepad3.into());
        self
    }
    /// An object containing device type specific settings for BBPOS WisePOS E readers.
    pub fn bbpos_wisepos_e(mut self, bbpos_wisepos_e: impl Into<BbposWisePose>) -> Self {
        self.inner.bbpos_wisepos_e = Some(bbpos_wisepos_e.into());
        self
    }
    /// Configuration for cellular connectivity.
    pub fn cellular(mut self, cellular: impl Into<Cellular>) -> Self {
        self.inner.cellular = Some(cellular.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Name of the configuration
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.inner.name = Some(name.into());
        self
    }
    /// Configurations for collecting transactions offline.
    pub fn offline(mut self, offline: impl Into<Offline>) -> Self {
        self.inner.offline = Some(offline.into());
        self
    }
    /// Configurations for reader security settings.
    pub fn reader_security(mut self, reader_security: impl Into<ReaderSecurity>) -> Self {
        self.inner.reader_security = Some(reader_security.into());
        self
    }
    /// Reboot time settings for readers. that support customized reboot time configuration.
    pub fn reboot_window(mut self, reboot_window: impl Into<RebootWindow>) -> Self {
        self.inner.reboot_window = Some(reboot_window.into());
        self
    }
    /// An object containing device type specific settings for Stripe S700 readers.
    pub fn stripe_s700(
        mut self,
        stripe_s700: impl Into<CreateTerminalConfigurationStripeS700>,
    ) -> Self {
        self.inner.stripe_s700 = Some(stripe_s700.into());
        self
    }
    /// An object containing device type specific settings for Stripe S710 readers.
    pub fn stripe_s710(
        mut self,
        stripe_s710: impl Into<CreateTerminalConfigurationStripeS710>,
    ) -> Self {
        self.inner.stripe_s710 = Some(stripe_s710.into());
        self
    }
    /// An object containing device type specific settings for Stripe T600 readers.
    pub fn stripe_t600(
        mut self,
        stripe_t600: impl Into<CreateTerminalConfigurationStripeT600>,
    ) -> Self {
        self.inner.stripe_t600 = Some(stripe_t600.into());
        self
    }
    /// Tipping configurations for readers that support on-reader tips.
    pub fn tipping(mut self, tipping: impl Into<Tipping>) -> Self {
        self.inner.tipping = Some(tipping.into());
        self
    }
    /// An object containing device type specific settings for Verifone M425 readers.
    pub fn verifone_m425(
        mut self,
        verifone_m425: impl Into<CreateTerminalConfigurationVerifoneM425>,
    ) -> Self {
        self.inner.verifone_m425 = Some(verifone_m425.into());
        self
    }
    /// An object containing device type specific settings for Verifone P400 readers.
    pub fn verifone_p400(
        mut self,
        verifone_p400: impl Into<CreateTerminalConfigurationVerifoneP400>,
    ) -> Self {
        self.inner.verifone_p400 = Some(verifone_p400.into());
        self
    }
    /// An object containing device type specific settings for Verifone P630 readers.
    pub fn verifone_p630(
        mut self,
        verifone_p630: impl Into<CreateTerminalConfigurationVerifoneP630>,
    ) -> Self {
        self.inner.verifone_p630 = Some(verifone_p630.into());
        self
    }
    /// An object containing device type specific settings for Verifone UX700 readers.
    pub fn verifone_ux700(
        mut self,
        verifone_ux700: impl Into<CreateTerminalConfigurationVerifoneUx700>,
    ) -> Self {
        self.inner.verifone_ux700 = Some(verifone_ux700.into());
        self
    }
    /// An object containing device type specific settings for Verifone V660p readers.
    pub fn verifone_v660p(
        mut self,
        verifone_v660p: impl Into<CreateTerminalConfigurationVerifoneV660p>,
    ) -> Self {
        self.inner.verifone_v660p = Some(verifone_v660p.into());
        self
    }
    /// Configurations for connecting to a WiFi network.
    pub fn wifi(mut self, wifi: impl Into<CreateTerminalConfigurationWifi>) -> Self {
        self.inner.wifi = Some(wifi.into());
        self
    }
}
impl Default for CreateTerminalConfiguration {
    fn default() -> Self {
        Self::new()
    }
}
impl CreateTerminalConfiguration {
    /// Send the request and return the deserialized response.
    pub async fn send<C: StripeClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send(client).await
    }

    /// Send the request and return the deserialized response, blocking until completion.
    pub fn send_blocking<C: StripeBlockingClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send_blocking(client)
    }
}

impl StripeRequest for CreateTerminalConfiguration {
    type Output = stripe_terminal::TerminalConfiguration;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Post, "/terminal/configurations").form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct UpdateTerminalConfigurationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    bbpos_wisepad3: Option<UpdateTerminalConfigurationBbposWisepad3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bbpos_wisepos_e: Option<BbposWisePose>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cellular: Option<Cellular>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    offline: Option<Offline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reader_security: Option<ReaderSecurity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reboot_window: Option<RebootWindow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stripe_s700: Option<UpdateTerminalConfigurationStripeS700>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stripe_s710: Option<UpdateTerminalConfigurationStripeS710>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stripe_t600: Option<UpdateTerminalConfigurationStripeT600>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tipping: Option<Tipping>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_m425: Option<UpdateTerminalConfigurationVerifoneM425>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_p400: Option<UpdateTerminalConfigurationVerifoneP400>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_p630: Option<UpdateTerminalConfigurationVerifoneP630>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_ux700: Option<UpdateTerminalConfigurationVerifoneUx700>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifone_v660p: Option<UpdateTerminalConfigurationVerifoneV660p>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wifi: Option<UpdateTerminalConfigurationWifi>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationBuilder").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationBuilder {
    fn new() -> Self {
        Self {
            bbpos_wisepad3: None,
            bbpos_wisepos_e: None,
            cellular: None,
            expand: None,
            name: None,
            offline: None,
            reader_security: None,
            reboot_window: None,
            stripe_s700: None,
            stripe_s710: None,
            stripe_t600: None,
            tipping: None,
            verifone_m425: None,
            verifone_p400: None,
            verifone_p630: None,
            verifone_ux700: None,
            verifone_v660p: None,
            wifi: None,
        }
    }
}
/// An object containing device type specific settings for BBPOS WisePad 3 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationBbposWisepad3 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationBbposWisepad3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationBbposWisepad3").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationBbposWisepad3 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationBbposWisepad3 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Stripe S700 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationStripeS700 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationStripeS700 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationStripeS700").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationStripeS700 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationStripeS700 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Stripe S710 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationStripeS710 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationStripeS710 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationStripeS710").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationStripeS710 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationStripeS710 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Stripe T600 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationStripeT600 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationStripeT600 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationStripeT600").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationStripeT600 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationStripeT600 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone M425 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationVerifoneM425 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationVerifoneM425 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationVerifoneM425").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationVerifoneM425 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationVerifoneM425 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone P400 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationVerifoneP400 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationVerifoneP400 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationVerifoneP400").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationVerifoneP400 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationVerifoneP400 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone P630 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationVerifoneP630 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationVerifoneP630 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationVerifoneP630").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationVerifoneP630 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationVerifoneP630 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone UX700 readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationVerifoneUx700 {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationVerifoneUx700 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationVerifoneUx700").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationVerifoneUx700 {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationVerifoneUx700 {
    fn default() -> Self {
        Self::new()
    }
}
/// An object containing device type specific settings for Verifone V660p readers.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationVerifoneV660p {
    /// A File ID representing an image you want to display on the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationVerifoneV660p {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationVerifoneV660p").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationVerifoneV660p {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for UpdateTerminalConfigurationVerifoneV660p {
    fn default() -> Self {
        Self::new()
    }
}
/// Configurations for connecting to a WiFi network.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfigurationWifi {
    /// Credentials for a WPA-Enterprise WiFi network using the EAP-PEAP authentication method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_eap_peap: Option<EnterprisePeapConfig>,
    /// Credentials for a WPA-Enterprise WiFi network using the EAP-TLS authentication method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enterprise_eap_tls: Option<EnterpriseTlsConfig>,
    /// Credentials for a WPA-Personal WiFi network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personal_psk: Option<PersonalPskConfig>,
    /// Security type of the WiFi network.
    /// Fill out the hash with the corresponding name to provide the set of credentials for this security type.
    #[serde(rename = "type")]
    pub type_: UpdateTerminalConfigurationWifiType,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationWifi {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationWifi").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfigurationWifi {
    pub fn new(type_: impl Into<UpdateTerminalConfigurationWifiType>) -> Self {
        Self {
            enterprise_eap_peap: None,
            enterprise_eap_tls: None,
            personal_psk: None,
            type_: type_.into(),
        }
    }
}
/// Security type of the WiFi network.
/// Fill out the hash with the corresponding name to provide the set of credentials for this security type.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum UpdateTerminalConfigurationWifiType {
    EnterpriseEapPeap,
    EnterpriseEapTls,
    PersonalPsk,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl UpdateTerminalConfigurationWifiType {
    pub fn as_str(&self) -> &str {
        use UpdateTerminalConfigurationWifiType::*;
        match self {
            EnterpriseEapPeap => "enterprise_eap_peap",
            EnterpriseEapTls => "enterprise_eap_tls",
            PersonalPsk => "personal_psk",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for UpdateTerminalConfigurationWifiType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use UpdateTerminalConfigurationWifiType::*;
        match s {
            "enterprise_eap_peap" => Ok(EnterpriseEapPeap),
            "enterprise_eap_tls" => Ok(EnterpriseEapTls),
            "personal_psk" => Ok(PersonalPsk),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "UpdateTerminalConfigurationWifiType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for UpdateTerminalConfigurationWifiType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for UpdateTerminalConfigurationWifiType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationWifiType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(UpdateTerminalConfigurationWifiType)).finish_non_exhaustive()
    }
}
impl serde::Serialize for UpdateTerminalConfigurationWifiType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for UpdateTerminalConfigurationWifiType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Updates a new `Configuration` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalConfiguration {
    inner: UpdateTerminalConfigurationBuilder,
    configuration: stripe_terminal::TerminalConfigurationId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfiguration").finish_non_exhaustive()
    }
}
impl UpdateTerminalConfiguration {
    /// Construct a new `UpdateTerminalConfiguration`.
    pub fn new(configuration: impl Into<stripe_terminal::TerminalConfigurationId>) -> Self {
        Self {
            configuration: configuration.into(),
            inner: UpdateTerminalConfigurationBuilder::new(),
        }
    }
    /// An object containing device type specific settings for BBPOS WisePad 3 readers.
    pub fn bbpos_wisepad3(
        mut self,
        bbpos_wisepad3: impl Into<UpdateTerminalConfigurationBbposWisepad3>,
    ) -> Self {
        self.inner.bbpos_wisepad3 = Some(bbpos_wisepad3.into());
        self
    }
    /// An object containing device type specific settings for BBPOS WisePOS E readers.
    pub fn bbpos_wisepos_e(mut self, bbpos_wisepos_e: impl Into<BbposWisePose>) -> Self {
        self.inner.bbpos_wisepos_e = Some(bbpos_wisepos_e.into());
        self
    }
    /// Configuration for cellular connectivity.
    pub fn cellular(mut self, cellular: impl Into<Cellular>) -> Self {
        self.inner.cellular = Some(cellular.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Name of the configuration
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.inner.name = Some(name.into());
        self
    }
    /// Configurations for collecting transactions offline.
    pub fn offline(mut self, offline: impl Into<Offline>) -> Self {
        self.inner.offline = Some(offline.into());
        self
    }
    /// Configurations for reader security settings.
    pub fn reader_security(mut self, reader_security: impl Into<ReaderSecurity>) -> Self {
        self.inner.reader_security = Some(reader_security.into());
        self
    }
    /// Reboot time settings for readers. that support customized reboot time configuration.
    pub fn reboot_window(mut self, reboot_window: impl Into<RebootWindow>) -> Self {
        self.inner.reboot_window = Some(reboot_window.into());
        self
    }
    /// An object containing device type specific settings for Stripe S700 readers.
    pub fn stripe_s700(
        mut self,
        stripe_s700: impl Into<UpdateTerminalConfigurationStripeS700>,
    ) -> Self {
        self.inner.stripe_s700 = Some(stripe_s700.into());
        self
    }
    /// An object containing device type specific settings for Stripe S710 readers.
    pub fn stripe_s710(
        mut self,
        stripe_s710: impl Into<UpdateTerminalConfigurationStripeS710>,
    ) -> Self {
        self.inner.stripe_s710 = Some(stripe_s710.into());
        self
    }
    /// An object containing device type specific settings for Stripe T600 readers.
    pub fn stripe_t600(
        mut self,
        stripe_t600: impl Into<UpdateTerminalConfigurationStripeT600>,
    ) -> Self {
        self.inner.stripe_t600 = Some(stripe_t600.into());
        self
    }
    /// Tipping configurations for readers that support on-reader tips.
    pub fn tipping(mut self, tipping: impl Into<Tipping>) -> Self {
        self.inner.tipping = Some(tipping.into());
        self
    }
    /// An object containing device type specific settings for Verifone M425 readers.
    pub fn verifone_m425(
        mut self,
        verifone_m425: impl Into<UpdateTerminalConfigurationVerifoneM425>,
    ) -> Self {
        self.inner.verifone_m425 = Some(verifone_m425.into());
        self
    }
    /// An object containing device type specific settings for Verifone P400 readers.
    pub fn verifone_p400(
        mut self,
        verifone_p400: impl Into<UpdateTerminalConfigurationVerifoneP400>,
    ) -> Self {
        self.inner.verifone_p400 = Some(verifone_p400.into());
        self
    }
    /// An object containing device type specific settings for Verifone P630 readers.
    pub fn verifone_p630(
        mut self,
        verifone_p630: impl Into<UpdateTerminalConfigurationVerifoneP630>,
    ) -> Self {
        self.inner.verifone_p630 = Some(verifone_p630.into());
        self
    }
    /// An object containing device type specific settings for Verifone UX700 readers.
    pub fn verifone_ux700(
        mut self,
        verifone_ux700: impl Into<UpdateTerminalConfigurationVerifoneUx700>,
    ) -> Self {
        self.inner.verifone_ux700 = Some(verifone_ux700.into());
        self
    }
    /// An object containing device type specific settings for Verifone V660p readers.
    pub fn verifone_v660p(
        mut self,
        verifone_v660p: impl Into<UpdateTerminalConfigurationVerifoneV660p>,
    ) -> Self {
        self.inner.verifone_v660p = Some(verifone_v660p.into());
        self
    }
    /// Configurations for connecting to a WiFi network.
    pub fn wifi(mut self, wifi: impl Into<UpdateTerminalConfigurationWifi>) -> Self {
        self.inner.wifi = Some(wifi.into());
        self
    }
}
impl UpdateTerminalConfiguration {
    /// Send the request and return the deserialized response.
    pub async fn send<C: StripeClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send(client).await
    }

    /// Send the request and return the deserialized response, blocking until completion.
    pub fn send_blocking<C: StripeBlockingClient>(
        &self,
        client: &C,
    ) -> Result<<Self as StripeRequest>::Output, C::Err> {
        self.customize().send_blocking(client)
    }
}

impl StripeRequest for UpdateTerminalConfiguration {
    type Output = UpdateTerminalConfigurationReturned;

    fn build(&self) -> RequestBuilder {
        let configuration = &self.configuration;
        RequestBuilder::new(StripeMethod::Post, format!("/terminal/configurations/{configuration}"))
            .form(&self.inner)
    }
}
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
#[cfg_attr(any(feature = "deserialize", feature = "serialize"), serde(untagged))]
pub enum UpdateTerminalConfigurationReturned {
    TerminalConfiguration(stripe_terminal::TerminalConfiguration),
    DeletedTerminalConfiguration(stripe_terminal::DeletedTerminalConfiguration),
}

#[derive(Default)]
pub struct UpdateTerminalConfigurationReturnedBuilder {
    inner: stripe_types::miniserde_helpers::MaybeDeletedBuilderInner,
}

const _: () = {
    use miniserde::de::{Map, Visitor};
    use miniserde::json::Value;
    use miniserde::{Deserialize, Result, make_place};
    use stripe_types::MapBuilder;
    use stripe_types::miniserde_helpers::FromValueOpt;

    use super::*;

    make_place!(Place);

    struct Builder<'a> {
        out: &'a mut Option<UpdateTerminalConfigurationReturned>,
        builder: UpdateTerminalConfigurationReturnedBuilder,
    }

    impl Deserialize for UpdateTerminalConfigurationReturned {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    impl Visitor for Place<UpdateTerminalConfigurationReturned> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder { out: &mut self.out, builder: Default::default() }))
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

    impl MapBuilder for UpdateTerminalConfigurationReturnedBuilder {
        type Out = UpdateTerminalConfigurationReturned;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            self.inner.key_inner(k)
        }

        fn deser_default() -> Self {
            Self::default()
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            let (deleted, o) = self.inner.finish_inner()?;
            Some(if deleted {
                UpdateTerminalConfigurationReturned::DeletedTerminalConfiguration(
                    FromValueOpt::from_value(Value::Object(o))?,
                )
            } else {
                UpdateTerminalConfigurationReturned::TerminalConfiguration(
                    FromValueOpt::from_value(Value::Object(o))?,
                )
            })
        }
    }

    impl stripe_types::ObjectDeser for UpdateTerminalConfigurationReturned {
        type Builder = UpdateTerminalConfigurationReturnedBuilder;
    }
};

#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalConfigurationReturned {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalConfigurationReturned").finish_non_exhaustive()
    }
}

#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct BbposWisePose {
    /// A File ID representing an image to display on the reader
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splashscreen: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for BbposWisePose {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("BbposWisePose").finish_non_exhaustive()
    }
}
impl BbposWisePose {
    pub fn new() -> Self {
        Self { splashscreen: None }
    }
}
impl Default for BbposWisePose {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct Cellular {
    /// Determines whether to allow the reader to connect to a cellular network.
    pub enabled: bool,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for Cellular {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Cellular").finish_non_exhaustive()
    }
}
impl Cellular {
    pub fn new(enabled: impl Into<bool>) -> Self {
        Self { enabled: enabled.into() }
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct Offline {
    /// Determines whether to allow transactions to be collected while reader is offline.
    pub enabled: bool,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for Offline {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Offline").finish_non_exhaustive()
    }
}
impl Offline {
    pub fn new(enabled: impl Into<bool>) -> Self {
        Self { enabled: enabled.into() }
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ReaderSecurity {
    /// Passcode used to access a reader's admin menu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admin_menu_passcode: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ReaderSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ReaderSecurity").finish_non_exhaustive()
    }
}
impl ReaderSecurity {
    pub fn new() -> Self {
        Self { admin_menu_passcode: None }
    }
}
impl Default for ReaderSecurity {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct RebootWindow {
    /// Integer between 0 to 23 that represents the end hour of the reboot time window.
    /// The value must be different than the start_hour.
    pub end_hour: i64,
    /// Integer between 0 to 23 that represents the start hour of the reboot time window.
    pub start_hour: i64,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RebootWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RebootWindow").finish_non_exhaustive()
    }
}
impl RebootWindow {
    pub fn new(end_hour: impl Into<i64>, start_hour: impl Into<i64>) -> Self {
        Self { end_hour: end_hour.into(), start_hour: start_hour.into() }
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CurrencySpecificConfig {
    /// Fixed amounts displayed when collecting a tip
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixed_amounts: Option<Vec<i64>>,
    /// Percentages displayed when collecting a tip
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentages: Option<Vec<i64>>,
    /// Below this amount, fixed amounts will be displayed; above it, percentages will be displayed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_tip_threshold: Option<i64>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CurrencySpecificConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CurrencySpecificConfig").finish_non_exhaustive()
    }
}
impl CurrencySpecificConfig {
    pub fn new() -> Self {
        Self { fixed_amounts: None, percentages: None, smart_tip_threshold: None }
    }
}
impl Default for CurrencySpecificConfig {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct EnterprisePeapConfig {
    /// A File ID representing a PEM file containing the server certificate.
    /// The certificate is not currently used to validate the identity of the server, but will be used in a future device update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ca_certificate_file: Option<String>,
    /// Password for connecting to the WiFi network
    pub password: String,
    /// Name of the WiFi network
    pub ssid: String,
    /// Username for connecting to the WiFi network
    pub username: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for EnterprisePeapConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("EnterprisePeapConfig").finish_non_exhaustive()
    }
}
impl EnterprisePeapConfig {
    pub fn new(
        password: impl Into<String>,
        ssid: impl Into<String>,
        username: impl Into<String>,
    ) -> Self {
        Self {
            ca_certificate_file: None,
            password: password.into(),
            ssid: ssid.into(),
            username: username.into(),
        }
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct EnterpriseTlsConfig {
    /// A File ID representing a PEM file containing the server certificate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ca_certificate_file: Option<String>,
    /// A File ID representing a PEM file containing the client certificate
    pub client_certificate_file: String,
    /// A File ID representing a PEM file containing the client RSA private key
    pub private_key_file: String,
    /// Password for the private key file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key_file_password: Option<String>,
    /// Name of the WiFi network
    pub ssid: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for EnterpriseTlsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("EnterpriseTlsConfig").finish_non_exhaustive()
    }
}
impl EnterpriseTlsConfig {
    pub fn new(
        client_certificate_file: impl Into<String>,
        private_key_file: impl Into<String>,
        ssid: impl Into<String>,
    ) -> Self {
        Self {
            ca_certificate_file: None,
            client_certificate_file: client_certificate_file.into(),
            private_key_file: private_key_file.into(),
            private_key_file_password: None,
            ssid: ssid.into(),
        }
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct PersonalPskConfig {
    /// Password for connecting to the WiFi network
    pub password: String,
    /// Name of the WiFi network
    pub ssid: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PersonalPskConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PersonalPskConfig").finish_non_exhaustive()
    }
}
impl PersonalPskConfig {
    pub fn new(password: impl Into<String>, ssid: impl Into<String>) -> Self {
        Self { password: password.into(), ssid: ssid.into() }
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct Tipping {
    /// Tipping configuration for AED
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aed: Option<CurrencySpecificConfig>,
    /// Tipping configuration for AUD
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aud: Option<CurrencySpecificConfig>,
    /// Tipping configuration for CAD
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cad: Option<CurrencySpecificConfig>,
    /// Tipping configuration for CHF
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chf: Option<CurrencySpecificConfig>,
    /// Tipping configuration for CZK
    #[serde(skip_serializing_if = "Option::is_none")]
    pub czk: Option<CurrencySpecificConfig>,
    /// Tipping configuration for DKK
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dkk: Option<CurrencySpecificConfig>,
    /// Tipping configuration for EUR
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eur: Option<CurrencySpecificConfig>,
    /// Tipping configuration for GBP
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gbp: Option<CurrencySpecificConfig>,
    /// Tipping configuration for GIP
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gip: Option<CurrencySpecificConfig>,
    /// Tipping configuration for HKD
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hkd: Option<CurrencySpecificConfig>,
    /// Tipping configuration for HUF
    #[serde(skip_serializing_if = "Option::is_none")]
    pub huf: Option<CurrencySpecificConfig>,
    /// Tipping configuration for JPY
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jpy: Option<CurrencySpecificConfig>,
    /// Tipping configuration for MXN
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mxn: Option<CurrencySpecificConfig>,
    /// Tipping configuration for MYR
    #[serde(skip_serializing_if = "Option::is_none")]
    pub myr: Option<CurrencySpecificConfig>,
    /// Tipping configuration for NOK
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nok: Option<CurrencySpecificConfig>,
    /// Tipping configuration for NZD
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nzd: Option<CurrencySpecificConfig>,
    /// Tipping configuration for PLN
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pln: Option<CurrencySpecificConfig>,
    /// Tipping configuration for RON
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ron: Option<CurrencySpecificConfig>,
    /// Tipping configuration for SEK
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sek: Option<CurrencySpecificConfig>,
    /// Tipping configuration for SGD
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sgd: Option<CurrencySpecificConfig>,
    /// Tipping configuration for USD
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usd: Option<CurrencySpecificConfig>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for Tipping {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Tipping").finish_non_exhaustive()
    }
}
impl Tipping {
    pub fn new() -> Self {
        Self {
            aed: None,
            aud: None,
            cad: None,
            chf: None,
            czk: None,
            dkk: None,
            eur: None,
            gbp: None,
            gip: None,
            hkd: None,
            huf: None,
            jpy: None,
            mxn: None,
            myr: None,
            nok: None,
            nzd: None,
            pln: None,
            ron: None,
            sek: None,
            sgd: None,
            usd: None,
        }
    }
}
impl Default for Tipping {
    fn default() -> Self {
        Self::new()
    }
}
