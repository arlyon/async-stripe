use stripe_client_core::{
    RequestBuilder, StripeBlockingClient, StripeClient, StripeMethod, StripeRequest,
};

#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ListTerminalDeviceAssetVersionBuilder {
    device_asset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    ending_before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    starting_after: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeviceAssetVersionBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalDeviceAssetVersionBuilder").finish_non_exhaustive()
    }
}
impl ListTerminalDeviceAssetVersionBuilder {
    fn new(device_asset: impl Into<String>) -> Self {
        Self {
            device_asset: device_asset.into(),
            ending_before: None,
            expand: None,
            limit: None,
            starting_after: None,
        }
    }
}
/// Returns a list of `DeviceAssetVersion` objects.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ListTerminalDeviceAssetVersion {
    inner: ListTerminalDeviceAssetVersionBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeviceAssetVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalDeviceAssetVersion").finish_non_exhaustive()
    }
}
impl ListTerminalDeviceAssetVersion {
    /// Construct a new `ListTerminalDeviceAssetVersion`.
    pub fn new(device_asset: impl Into<String>) -> Self {
        Self { inner: ListTerminalDeviceAssetVersionBuilder::new(device_asset.into()) }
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
}
impl ListTerminalDeviceAssetVersion {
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
    ) -> stripe_client_core::ListPaginator<
        stripe_types::List<stripe_terminal::TerminalDeviceAssetVersion>,
    > {
        stripe_client_core::ListPaginator::new_list("/terminal/device_asset_versions", &self.inner)
    }
}

impl StripeRequest for ListTerminalDeviceAssetVersion {
    type Output = stripe_types::List<stripe_terminal::TerminalDeviceAssetVersion>;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Get, "/terminal/device_asset_versions").query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct RetrieveTerminalDeviceAssetVersionBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalDeviceAssetVersionBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalDeviceAssetVersionBuilder").finish_non_exhaustive()
    }
}
impl RetrieveTerminalDeviceAssetVersionBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Retrieve a `DeviceAssetVersion` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct RetrieveTerminalDeviceAssetVersion {
    inner: RetrieveTerminalDeviceAssetVersionBuilder,
    device_asset_version: stripe_terminal::TerminalDeviceAssetVersionId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalDeviceAssetVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalDeviceAssetVersion").finish_non_exhaustive()
    }
}
impl RetrieveTerminalDeviceAssetVersion {
    /// Construct a new `RetrieveTerminalDeviceAssetVersion`.
    pub fn new(
        device_asset_version: impl Into<stripe_terminal::TerminalDeviceAssetVersionId>,
    ) -> Self {
        Self {
            device_asset_version: device_asset_version.into(),
            inner: RetrieveTerminalDeviceAssetVersionBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl RetrieveTerminalDeviceAssetVersion {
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

impl StripeRequest for RetrieveTerminalDeviceAssetVersion {
    type Output = stripe_terminal::TerminalDeviceAssetVersion;

    fn build(&self) -> RequestBuilder {
        let device_asset_version = &self.device_asset_version;
        RequestBuilder::new(
            StripeMethod::Get,
            format!("/terminal/device_asset_versions/{device_asset_version}"),
        )
        .query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct CreateTerminalDeviceAssetVersionBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    app_review: Option<AppReview>,
    compatible_device_types: Vec<stripe_terminal::TerminalDeviceAssetVersionCompatibleDeviceTypes>,
    device_asset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    file: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeviceAssetVersionBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeviceAssetVersionBuilder").finish_non_exhaustive()
    }
}
impl CreateTerminalDeviceAssetVersionBuilder {
    fn new(
        compatible_device_types: impl Into<
            Vec<stripe_terminal::TerminalDeviceAssetVersionCompatibleDeviceTypes>,
        >,
        device_asset: impl Into<String>,
        file: impl Into<String>,
    ) -> Self {
        Self {
            app_review: None,
            compatible_device_types: compatible_device_types.into(),
            device_asset: device_asset.into(),
            expand: None,
            file: file.into(),
        }
    }
}
/// Creates a new `DeviceAssetVersion` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeviceAssetVersion {
    inner: CreateTerminalDeviceAssetVersionBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeviceAssetVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeviceAssetVersion").finish_non_exhaustive()
    }
}
impl CreateTerminalDeviceAssetVersion {
    /// Construct a new `CreateTerminalDeviceAssetVersion`.
    pub fn new(
        compatible_device_types: impl Into<
            Vec<stripe_terminal::TerminalDeviceAssetVersionCompatibleDeviceTypes>,
        >,
        device_asset: impl Into<String>,
        file: impl Into<String>,
    ) -> Self {
        Self {
            inner: CreateTerminalDeviceAssetVersionBuilder::new(
                compatible_device_types.into(),
                device_asset.into(),
                file.into(),
            ),
        }
    }
    /// Field that contains app review related data
    pub fn app_review(mut self, app_review: impl Into<AppReview>) -> Self {
        self.inner.app_review = Some(app_review.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl CreateTerminalDeviceAssetVersion {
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

impl StripeRequest for CreateTerminalDeviceAssetVersion {
    type Output = stripe_terminal::TerminalDeviceAssetVersion;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Post, "/terminal/device_asset_versions").form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct UpdateTerminalDeviceAssetVersionBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    app_review: Option<AppReview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalDeviceAssetVersionBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalDeviceAssetVersionBuilder").finish_non_exhaustive()
    }
}
impl UpdateTerminalDeviceAssetVersionBuilder {
    fn new() -> Self {
        Self { app_review: None, expand: None }
    }
}
/// Update a `DeviceAssetVersion` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalDeviceAssetVersion {
    inner: UpdateTerminalDeviceAssetVersionBuilder,
    device_asset_version: stripe_terminal::TerminalDeviceAssetVersionId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalDeviceAssetVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalDeviceAssetVersion").finish_non_exhaustive()
    }
}
impl UpdateTerminalDeviceAssetVersion {
    /// Construct a new `UpdateTerminalDeviceAssetVersion`.
    pub fn new(
        device_asset_version: impl Into<stripe_terminal::TerminalDeviceAssetVersionId>,
    ) -> Self {
        Self {
            device_asset_version: device_asset_version.into(),
            inner: UpdateTerminalDeviceAssetVersionBuilder::new(),
        }
    }
    /// Field that contains app review related data
    pub fn app_review(mut self, app_review: impl Into<AppReview>) -> Self {
        self.inner.app_review = Some(app_review.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl UpdateTerminalDeviceAssetVersion {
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

impl StripeRequest for UpdateTerminalDeviceAssetVersion {
    type Output = stripe_terminal::TerminalDeviceAssetVersion;

    fn build(&self) -> RequestBuilder {
        let device_asset_version = &self.device_asset_version;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/device_asset_versions/{device_asset_version}"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ArchiveTerminalDeviceAssetVersionBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ArchiveTerminalDeviceAssetVersionBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ArchiveTerminalDeviceAssetVersionBuilder").finish_non_exhaustive()
    }
}
impl ArchiveTerminalDeviceAssetVersionBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Archives a `DeviceAssetVersion` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ArchiveTerminalDeviceAssetVersion {
    inner: ArchiveTerminalDeviceAssetVersionBuilder,
    device_asset_version: stripe_terminal::TerminalDeviceAssetVersionId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ArchiveTerminalDeviceAssetVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ArchiveTerminalDeviceAssetVersion").finish_non_exhaustive()
    }
}
impl ArchiveTerminalDeviceAssetVersion {
    /// Construct a new `ArchiveTerminalDeviceAssetVersion`.
    pub fn new(
        device_asset_version: impl Into<stripe_terminal::TerminalDeviceAssetVersionId>,
    ) -> Self {
        Self {
            device_asset_version: device_asset_version.into(),
            inner: ArchiveTerminalDeviceAssetVersionBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl ArchiveTerminalDeviceAssetVersion {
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

impl StripeRequest for ArchiveTerminalDeviceAssetVersion {
    type Output = stripe_terminal::TerminalDeviceAssetVersion;

    fn build(&self) -> RequestBuilder {
        let device_asset_version = &self.device_asset_version;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/device_asset_versions/{device_asset_version}/archive"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct UnarchiveTerminalDeviceAssetVersionBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UnarchiveTerminalDeviceAssetVersionBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UnarchiveTerminalDeviceAssetVersionBuilder").finish_non_exhaustive()
    }
}
impl UnarchiveTerminalDeviceAssetVersionBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Unarchives a `DeviceAssetVersion` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UnarchiveTerminalDeviceAssetVersion {
    inner: UnarchiveTerminalDeviceAssetVersionBuilder,
    device_asset_version: stripe_terminal::TerminalDeviceAssetVersionId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UnarchiveTerminalDeviceAssetVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UnarchiveTerminalDeviceAssetVersion").finish_non_exhaustive()
    }
}
impl UnarchiveTerminalDeviceAssetVersion {
    /// Construct a new `UnarchiveTerminalDeviceAssetVersion`.
    pub fn new(
        device_asset_version: impl Into<stripe_terminal::TerminalDeviceAssetVersionId>,
    ) -> Self {
        Self {
            device_asset_version: device_asset_version.into(),
            inner: UnarchiveTerminalDeviceAssetVersionBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl UnarchiveTerminalDeviceAssetVersion {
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

impl StripeRequest for UnarchiveTerminalDeviceAssetVersion {
    type Output = stripe_terminal::TerminalDeviceAssetVersion;

    fn build(&self) -> RequestBuilder {
        let device_asset_version = &self.device_asset_version;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/device_asset_versions/{device_asset_version}/unarchive"),
        )
        .form(&self.inner)
    }
}

#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct AppReview {
    /// Optional instructions and test credentials for the app reviewer to complete review
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for AppReview {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("AppReview").finish_non_exhaustive()
    }
}
impl AppReview {
    pub fn new() -> Self {
        Self { instructions: None }
    }
}
impl Default for AppReview {
    fn default() -> Self {
        Self::new()
    }
}
