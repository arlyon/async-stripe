use stripe_client_core::{
    RequestBuilder, StripeBlockingClient, StripeClient, StripeMethod, StripeRequest,
};

#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ListTerminalDeployPlanBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    device_deploy_group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ending_before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    starting_after: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<Vec<stripe_terminal::TerminalDeployPlanStatus>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeployPlanBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalDeployPlanBuilder").finish_non_exhaustive()
    }
}
impl ListTerminalDeployPlanBuilder {
    fn new() -> Self {
        Self {
            device_deploy_group: None,
            ending_before: None,
            expand: None,
            limit: None,
            starting_after: None,
            status: None,
        }
    }
}
/// Returns a list of `DeployPlan` objects.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ListTerminalDeployPlan {
    inner: ListTerminalDeployPlanBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeployPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalDeployPlan").finish_non_exhaustive()
    }
}
impl ListTerminalDeployPlan {
    /// Construct a new `ListTerminalDeployPlan`.
    pub fn new() -> Self {
        Self { inner: ListTerminalDeployPlanBuilder::new() }
    }
    /// The ID of DeviceDeployGroup that attaches with DeployPlans
    pub fn device_deploy_group(mut self, device_deploy_group: impl Into<String>) -> Self {
        self.inner.device_deploy_group = Some(device_deploy_group.into());
        self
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
    /// One or more current statuses of DeployPlans.
    pub fn status(
        mut self,
        status: impl Into<Vec<stripe_terminal::TerminalDeployPlanStatus>>,
    ) -> Self {
        self.inner.status = Some(status.into());
        self
    }
}
impl Default for ListTerminalDeployPlan {
    fn default() -> Self {
        Self::new()
    }
}
impl ListTerminalDeployPlan {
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
    ) -> stripe_client_core::ListPaginator<stripe_types::List<stripe_terminal::TerminalDeployPlan>>
    {
        stripe_client_core::ListPaginator::new_list("/terminal/deploy_plans", &self.inner)
    }
}

impl StripeRequest for ListTerminalDeployPlan {
    type Output = stripe_types::List<stripe_terminal::TerminalDeployPlan>;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Get, "/terminal/deploy_plans").query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct RetrieveTerminalDeployPlanBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalDeployPlanBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalDeployPlanBuilder").finish_non_exhaustive()
    }
}
impl RetrieveTerminalDeployPlanBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Retrieve a `DeployPlan` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct RetrieveTerminalDeployPlan {
    inner: RetrieveTerminalDeployPlanBuilder,
    deploy_plan: stripe_terminal::TerminalDeployPlanId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalDeployPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalDeployPlan").finish_non_exhaustive()
    }
}
impl RetrieveTerminalDeployPlan {
    /// Construct a new `RetrieveTerminalDeployPlan`.
    pub fn new(deploy_plan: impl Into<stripe_terminal::TerminalDeployPlanId>) -> Self {
        Self { deploy_plan: deploy_plan.into(), inner: RetrieveTerminalDeployPlanBuilder::new() }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl RetrieveTerminalDeployPlan {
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

impl StripeRequest for RetrieveTerminalDeployPlan {
    type Output = stripe_terminal::TerminalDeployPlan;

    fn build(&self) -> RequestBuilder {
        let deploy_plan = &self.deploy_plan;
        RequestBuilder::new(StripeMethod::Get, format!("/terminal/deploy_plans/{deploy_plan}"))
            .query(&self.inner)
    }
}
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct CreateTerminalDeployPlanBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    device_asset_versions_to_install: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    device_assets_to_uninstall: Option<Vec<String>>,
    device_deploy_group: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    mandatory_update_configuration: CreateTerminalDeployPlanMandatoryUpdateConfiguration,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    preferred_device_assets: Option<CreateTerminalDeployPlanPreferredDeviceAssets>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rollout_percentages: Option<Vec<i64>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeployPlanBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeployPlanBuilder").finish_non_exhaustive()
    }
}
impl CreateTerminalDeployPlanBuilder {
    fn new(
        device_deploy_group: impl Into<String>,
        mandatory_update_configuration: impl Into<CreateTerminalDeployPlanMandatoryUpdateConfiguration>,
    ) -> Self {
        Self {
            description: None,
            device_asset_versions_to_install: None,
            device_assets_to_uninstall: None,
            device_deploy_group: device_deploy_group.into(),
            expand: None,
            mandatory_update_configuration: mandatory_update_configuration.into(),
            name: None,
            preferred_device_assets: None,
            rollout_percentages: None,
        }
    }
}
/// An object representing when updates should be enforced.
/// Set `type` to `immediate`, `deferred`, or `never`.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeployPlanMandatoryUpdateConfiguration {
    /// Configuration for updates that become mandatory at a specified future time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred: Option<CreateTerminalDeployPlanMandatoryUpdateConfigurationDeferred>,
    /// Configuration for updates that become mandatory immediately.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default, with = "stripe_types::with_serde_json_opt")]
    pub immediate: Option<miniserde::json::Value>,
    /// Configuration for updates that never become mandatory.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default, with = "stripe_types::with_serde_json_opt")]
    pub never: Option<miniserde::json::Value>,
    /// The type of mandatory update configuration.
    #[serde(rename = "type")]
    pub type_: CreateTerminalDeployPlanMandatoryUpdateConfigurationType,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeployPlanMandatoryUpdateConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeployPlanMandatoryUpdateConfiguration")
            .finish_non_exhaustive()
    }
}
impl CreateTerminalDeployPlanMandatoryUpdateConfiguration {
    pub fn new(type_: impl Into<CreateTerminalDeployPlanMandatoryUpdateConfigurationType>) -> Self {
        Self { deferred: None, immediate: None, never: None, type_: type_.into() }
    }
}
/// Configuration for updates that become mandatory at a specified future time.
#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeployPlanMandatoryUpdateConfigurationDeferred {
    /// A timestamp (measured in seconds since the Unix epoch) representing when the updates should be enforced.
    pub mandatory_at: stripe_types::Timestamp,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeployPlanMandatoryUpdateConfigurationDeferred {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeployPlanMandatoryUpdateConfigurationDeferred")
            .finish_non_exhaustive()
    }
}
impl CreateTerminalDeployPlanMandatoryUpdateConfigurationDeferred {
    pub fn new(mandatory_at: impl Into<stripe_types::Timestamp>) -> Self {
        Self { mandatory_at: mandatory_at.into() }
    }
}
/// The type of mandatory update configuration.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateTerminalDeployPlanMandatoryUpdateConfigurationType {
    Deferred,
    Immediate,
    Never,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateTerminalDeployPlanMandatoryUpdateConfigurationType {
    pub fn as_str(&self) -> &str {
        use CreateTerminalDeployPlanMandatoryUpdateConfigurationType::*;
        match self {
            Deferred => "deferred",
            Immediate => "immediate",
            Never => "never",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateTerminalDeployPlanMandatoryUpdateConfigurationType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateTerminalDeployPlanMandatoryUpdateConfigurationType::*;
        match s {
            "deferred" => Ok(Deferred),
            "immediate" => Ok(Immediate),
            "never" => Ok(Never),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateTerminalDeployPlanMandatoryUpdateConfigurationType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateTerminalDeployPlanMandatoryUpdateConfigurationType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateTerminalDeployPlanMandatoryUpdateConfigurationType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeployPlanMandatoryUpdateConfigurationType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateTerminalDeployPlanMandatoryUpdateConfigurationType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateTerminalDeployPlanMandatoryUpdateConfigurationType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateTerminalDeployPlanMandatoryUpdateConfigurationType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Preferred device assets to use for the deployment
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeployPlanPreferredDeviceAssets {
    /// Preferred Android APK device assets
    pub android_apk: CreateTerminalDeployPlanPreferredDeviceAssetsAndroidApk,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeployPlanPreferredDeviceAssets {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeployPlanPreferredDeviceAssets").finish_non_exhaustive()
    }
}
impl CreateTerminalDeployPlanPreferredDeviceAssets {
    pub fn new(
        android_apk: impl Into<CreateTerminalDeployPlanPreferredDeviceAssetsAndroidApk>,
    ) -> Self {
        Self { android_apk: android_apk.into() }
    }
}
/// Preferred Android APK device assets
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeployPlanPreferredDeviceAssetsAndroidApk {
    /// ID of the DeviceAsset for the app that launches automatically when the device starts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_launch_app: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeployPlanPreferredDeviceAssetsAndroidApk {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeployPlanPreferredDeviceAssetsAndroidApk")
            .finish_non_exhaustive()
    }
}
impl CreateTerminalDeployPlanPreferredDeviceAssetsAndroidApk {
    pub fn new() -> Self {
        Self { default_launch_app: None }
    }
}
impl Default for CreateTerminalDeployPlanPreferredDeviceAssetsAndroidApk {
    fn default() -> Self {
        Self::new()
    }
}
/// Creates a new `DeployPlan` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeployPlan {
    inner: CreateTerminalDeployPlanBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeployPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeployPlan").finish_non_exhaustive()
    }
}
impl CreateTerminalDeployPlan {
    /// Construct a new `CreateTerminalDeployPlan`.
    pub fn new(
        device_deploy_group: impl Into<String>,
        mandatory_update_configuration: impl Into<CreateTerminalDeployPlanMandatoryUpdateConfiguration>,
    ) -> Self {
        Self {
            inner: CreateTerminalDeployPlanBuilder::new(
                device_deploy_group.into(),
                mandatory_update_configuration.into(),
            ),
        }
    }
    /// Detailed explanation about changes introduced in the deploy plan
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.inner.description = Some(description.into());
        self
    }
    /// A list of IDs of DeviceAssetVersion objects to install.
    pub fn device_asset_versions_to_install(
        mut self,
        device_asset_versions_to_install: impl Into<Vec<String>>,
    ) -> Self {
        self.inner.device_asset_versions_to_install = Some(device_asset_versions_to_install.into());
        self
    }
    /// A list of IDs of DeviceAsset objects to uninstall. Any version of this asset will be uninstalled.
    pub fn device_assets_to_uninstall(
        mut self,
        device_assets_to_uninstall: impl Into<Vec<String>>,
    ) -> Self {
        self.inner.device_assets_to_uninstall = Some(device_assets_to_uninstall.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Brief explanation about changes introduced in the deploy plan
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.inner.name = Some(name.into());
        self
    }
    /// Preferred device assets to use for the deployment
    pub fn preferred_device_assets(
        mut self,
        preferred_device_assets: impl Into<CreateTerminalDeployPlanPreferredDeviceAssets>,
    ) -> Self {
        self.inner.preferred_device_assets = Some(preferred_device_assets.into());
        self
    }
    /// Percentages that deploy plan should go through during rollout
    pub fn rollout_percentages(mut self, rollout_percentages: impl Into<Vec<i64>>) -> Self {
        self.inner.rollout_percentages = Some(rollout_percentages.into());
        self
    }
}
impl CreateTerminalDeployPlan {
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

impl StripeRequest for CreateTerminalDeployPlan {
    type Output = stripe_terminal::TerminalDeployPlan;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Post, "/terminal/deploy_plans").form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ActivateTerminalDeployPlanBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ActivateTerminalDeployPlanBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ActivateTerminalDeployPlanBuilder").finish_non_exhaustive()
    }
}
impl ActivateTerminalDeployPlanBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Moving `DeployPlan` to activated state.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ActivateTerminalDeployPlan {
    inner: ActivateTerminalDeployPlanBuilder,
    deploy_plan: stripe_terminal::TerminalDeployPlanId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ActivateTerminalDeployPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ActivateTerminalDeployPlan").finish_non_exhaustive()
    }
}
impl ActivateTerminalDeployPlan {
    /// Construct a new `ActivateTerminalDeployPlan`.
    pub fn new(deploy_plan: impl Into<stripe_terminal::TerminalDeployPlanId>) -> Self {
        Self { deploy_plan: deploy_plan.into(), inner: ActivateTerminalDeployPlanBuilder::new() }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl ActivateTerminalDeployPlan {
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

impl StripeRequest for ActivateTerminalDeployPlan {
    type Output = stripe_terminal::TerminalDeployPlan;

    fn build(&self) -> RequestBuilder {
        let deploy_plan = &self.deploy_plan;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/deploy_plans/{deploy_plan}/activate"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct AdvanceTerminalDeployPlanBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    target_rollout_percentage: i64,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for AdvanceTerminalDeployPlanBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("AdvanceTerminalDeployPlanBuilder").finish_non_exhaustive()
    }
}
impl AdvanceTerminalDeployPlanBuilder {
    fn new(target_rollout_percentage: impl Into<i64>) -> Self {
        Self { expand: None, target_rollout_percentage: target_rollout_percentage.into() }
    }
}
/// Advancing progress `DeployPlan` object to next rollout stage.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct AdvanceTerminalDeployPlan {
    inner: AdvanceTerminalDeployPlanBuilder,
    deploy_plan: stripe_terminal::TerminalDeployPlanId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for AdvanceTerminalDeployPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("AdvanceTerminalDeployPlan").finish_non_exhaustive()
    }
}
impl AdvanceTerminalDeployPlan {
    /// Construct a new `AdvanceTerminalDeployPlan`.
    pub fn new(
        deploy_plan: impl Into<stripe_terminal::TerminalDeployPlanId>,
        target_rollout_percentage: impl Into<i64>,
    ) -> Self {
        Self {
            deploy_plan: deploy_plan.into(),
            inner: AdvanceTerminalDeployPlanBuilder::new(target_rollout_percentage.into()),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl AdvanceTerminalDeployPlan {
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

impl StripeRequest for AdvanceTerminalDeployPlan {
    type Output = stripe_terminal::TerminalDeployPlan;

    fn build(&self) -> RequestBuilder {
        let deploy_plan = &self.deploy_plan;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/deploy_plans/{deploy_plan}/advance"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct PauseTerminalDeployPlanBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PauseTerminalDeployPlanBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PauseTerminalDeployPlanBuilder").finish_non_exhaustive()
    }
}
impl PauseTerminalDeployPlanBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Moving `DeployPlan` to paused state.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct PauseTerminalDeployPlan {
    inner: PauseTerminalDeployPlanBuilder,
    deploy_plan: stripe_terminal::TerminalDeployPlanId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PauseTerminalDeployPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PauseTerminalDeployPlan").finish_non_exhaustive()
    }
}
impl PauseTerminalDeployPlan {
    /// Construct a new `PauseTerminalDeployPlan`.
    pub fn new(deploy_plan: impl Into<stripe_terminal::TerminalDeployPlanId>) -> Self {
        Self { deploy_plan: deploy_plan.into(), inner: PauseTerminalDeployPlanBuilder::new() }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl PauseTerminalDeployPlan {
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

impl StripeRequest for PauseTerminalDeployPlan {
    type Output = stripe_terminal::TerminalDeployPlan;

    fn build(&self) -> RequestBuilder {
        let deploy_plan = &self.deploy_plan;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/deploy_plans/{deploy_plan}/pause"),
        )
        .form(&self.inner)
    }
}
