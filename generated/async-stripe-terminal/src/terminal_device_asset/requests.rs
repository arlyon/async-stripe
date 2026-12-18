use stripe_client_core::{
    RequestBuilder, StripeBlockingClient, StripeClient, StripeMethod, StripeRequest,
};

#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ListTerminalDeviceAssetBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    ending_before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    starting_after: Option<String>,
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    type_: Option<stripe_terminal::TerminalDeviceAssetType>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeviceAssetBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalDeviceAssetBuilder").finish_non_exhaustive()
    }
}
impl ListTerminalDeviceAssetBuilder {
    fn new() -> Self {
        Self { ending_before: None, expand: None, limit: None, starting_after: None, type_: None }
    }
}
/// Returns a list of `DeviceAsset` objects.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ListTerminalDeviceAsset {
    inner: ListTerminalDeviceAssetBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeviceAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalDeviceAsset").finish_non_exhaustive()
    }
}
impl ListTerminalDeviceAsset {
    /// Construct a new `ListTerminalDeviceAsset`.
    pub fn new() -> Self {
        Self { inner: ListTerminalDeviceAssetBuilder::new() }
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
    /// The type of DeviceAssets to list
    pub fn type_(mut self, type_: impl Into<stripe_terminal::TerminalDeviceAssetType>) -> Self {
        self.inner.type_ = Some(type_.into());
        self
    }
}
impl Default for ListTerminalDeviceAsset {
    fn default() -> Self {
        Self::new()
    }
}
impl ListTerminalDeviceAsset {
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
    ) -> stripe_client_core::ListPaginator<stripe_types::List<stripe_terminal::TerminalDeviceAsset>>
    {
        stripe_client_core::ListPaginator::new_list("/terminal/device_assets", &self.inner)
    }
}

impl StripeRequest for ListTerminalDeviceAsset {
    type Output = stripe_types::List<stripe_terminal::TerminalDeviceAsset>;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Get, "/terminal/device_assets").query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct RetrieveTerminalDeviceAssetBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalDeviceAssetBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalDeviceAssetBuilder").finish_non_exhaustive()
    }
}
impl RetrieveTerminalDeviceAssetBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Retrieve a `DeviceAsset` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct RetrieveTerminalDeviceAsset {
    inner: RetrieveTerminalDeviceAssetBuilder,
    device_asset: stripe_terminal::TerminalDeviceAssetId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalDeviceAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalDeviceAsset").finish_non_exhaustive()
    }
}
impl RetrieveTerminalDeviceAsset {
    /// Construct a new `RetrieveTerminalDeviceAsset`.
    pub fn new(device_asset: impl Into<stripe_terminal::TerminalDeviceAssetId>) -> Self {
        Self { device_asset: device_asset.into(), inner: RetrieveTerminalDeviceAssetBuilder::new() }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl RetrieveTerminalDeviceAsset {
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

impl StripeRequest for RetrieveTerminalDeviceAsset {
    type Output = stripe_terminal::TerminalDeviceAsset;

    fn build(&self) -> RequestBuilder {
        let device_asset = &self.device_asset;
        RequestBuilder::new(StripeMethod::Get, format!("/terminal/device_assets/{device_asset}"))
            .query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct CreateTerminalDeviceAssetBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    android_apk: Option<CreateTerminalDeviceAssetAndroidApk>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    name: String,
    #[serde(rename = "type")]
    type_: stripe_terminal::TerminalDeviceAssetType,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeviceAssetBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeviceAssetBuilder").finish_non_exhaustive()
    }
}
impl CreateTerminalDeviceAssetBuilder {
    fn new(
        name: impl Into<String>,
        type_: impl Into<stripe_terminal::TerminalDeviceAssetType>,
    ) -> Self {
        Self { android_apk: None, expand: None, name: name.into(), type_: type_.into() }
    }
}
/// Metadata about the DeviceAsset if the type is android_apk
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeviceAssetAndroidApk {
    /// The app's Android application ID.
    /// Must contain at least two dot-separated segments, each starting with an ASCII letter and containing only ASCII letters, digits, or underscores.
    /// Must be 95 characters or fewer.
    pub package_name: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeviceAssetAndroidApk {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeviceAssetAndroidApk").finish_non_exhaustive()
    }
}
impl CreateTerminalDeviceAssetAndroidApk {
    pub fn new(package_name: impl Into<String>) -> Self {
        Self { package_name: package_name.into() }
    }
}
/// Creates a new `DeviceAsset` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeviceAsset {
    inner: CreateTerminalDeviceAssetBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeviceAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeviceAsset").finish_non_exhaustive()
    }
}
impl CreateTerminalDeviceAsset {
    /// Construct a new `CreateTerminalDeviceAsset`.
    pub fn new(
        name: impl Into<String>,
        type_: impl Into<stripe_terminal::TerminalDeviceAssetType>,
    ) -> Self {
        Self { inner: CreateTerminalDeviceAssetBuilder::new(name.into(), type_.into()) }
    }
    /// Metadata about the DeviceAsset if the type is android_apk
    pub fn android_apk(
        mut self,
        android_apk: impl Into<CreateTerminalDeviceAssetAndroidApk>,
    ) -> Self {
        self.inner.android_apk = Some(android_apk.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl CreateTerminalDeviceAsset {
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

impl StripeRequest for CreateTerminalDeviceAsset {
    type Output = stripe_terminal::TerminalDeviceAsset;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Post, "/terminal/device_assets").form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ArchiveTerminalDeviceAssetBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ArchiveTerminalDeviceAssetBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ArchiveTerminalDeviceAssetBuilder").finish_non_exhaustive()
    }
}
impl ArchiveTerminalDeviceAssetBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Archives a `DeviceAsset` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ArchiveTerminalDeviceAsset {
    inner: ArchiveTerminalDeviceAssetBuilder,
    device_asset: stripe_terminal::TerminalDeviceAssetId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ArchiveTerminalDeviceAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ArchiveTerminalDeviceAsset").finish_non_exhaustive()
    }
}
impl ArchiveTerminalDeviceAsset {
    /// Construct a new `ArchiveTerminalDeviceAsset`.
    pub fn new(device_asset: impl Into<stripe_terminal::TerminalDeviceAssetId>) -> Self {
        Self { device_asset: device_asset.into(), inner: ArchiveTerminalDeviceAssetBuilder::new() }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl ArchiveTerminalDeviceAsset {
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

impl StripeRequest for ArchiveTerminalDeviceAsset {
    type Output = stripe_terminal::TerminalDeviceAsset;

    fn build(&self) -> RequestBuilder {
        let device_asset = &self.device_asset;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/device_assets/{device_asset}/archive"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct UnarchiveTerminalDeviceAssetBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UnarchiveTerminalDeviceAssetBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UnarchiveTerminalDeviceAssetBuilder").finish_non_exhaustive()
    }
}
impl UnarchiveTerminalDeviceAssetBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Unarchives a `DeviceAsset` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UnarchiveTerminalDeviceAsset {
    inner: UnarchiveTerminalDeviceAssetBuilder,
    device_asset: stripe_terminal::TerminalDeviceAssetId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UnarchiveTerminalDeviceAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UnarchiveTerminalDeviceAsset").finish_non_exhaustive()
    }
}
impl UnarchiveTerminalDeviceAsset {
    /// Construct a new `UnarchiveTerminalDeviceAsset`.
    pub fn new(device_asset: impl Into<stripe_terminal::TerminalDeviceAssetId>) -> Self {
        Self {
            device_asset: device_asset.into(),
            inner: UnarchiveTerminalDeviceAssetBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl UnarchiveTerminalDeviceAsset {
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

impl StripeRequest for UnarchiveTerminalDeviceAsset {
    type Output = stripe_terminal::TerminalDeviceAsset;

    fn build(&self) -> RequestBuilder {
        let device_asset = &self.device_asset;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/device_assets/{device_asset}/unarchive"),
        )
        .form(&self.inner)
    }
}
