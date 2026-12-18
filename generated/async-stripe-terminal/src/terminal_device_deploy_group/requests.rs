use stripe_client_core::{
    RequestBuilder, StripeBlockingClient, StripeClient, StripeMethod, StripeRequest,
};

/// Deletes a `DeviceDeployGroup` object.
/// Remove all location assignments from the deploy group before deleting it.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct DeleteTerminalDeviceDeployGroup {
    device_deploy_group: stripe_terminal::TerminalDeviceDeployGroupId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for DeleteTerminalDeviceDeployGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("DeleteTerminalDeviceDeployGroup").finish_non_exhaustive()
    }
}
impl DeleteTerminalDeviceDeployGroup {
    /// Construct a new `DeleteTerminalDeviceDeployGroup`.
    pub fn new(
        device_deploy_group: impl Into<stripe_terminal::TerminalDeviceDeployGroupId>,
    ) -> Self {
        Self { device_deploy_group: device_deploy_group.into() }
    }
}
impl DeleteTerminalDeviceDeployGroup {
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

impl StripeRequest for DeleteTerminalDeviceDeployGroup {
    type Output = stripe_terminal::DeletedTerminalDeviceDeployGroup;

    fn build(&self) -> RequestBuilder {
        let device_deploy_group = &self.device_deploy_group;
        RequestBuilder::new(
            StripeMethod::Delete,
            format!("/terminal/device_deploy_groups/{device_deploy_group}"),
        )
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ListTerminalDeviceDeployGroupBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    device_type: Option<ListTerminalDeviceDeployGroupDeviceType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ending_before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_default: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    starting_after: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeviceDeployGroupBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalDeviceDeployGroupBuilder").finish_non_exhaustive()
    }
}
impl ListTerminalDeviceDeployGroupBuilder {
    fn new() -> Self {
        Self {
            device_type: None,
            ending_before: None,
            expand: None,
            is_default: None,
            limit: None,
            starting_after: None,
        }
    }
}
/// Device type that maps to a deploy group
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum ListTerminalDeviceDeployGroupDeviceType {
    StripeS700,
    StripeS700Devkit,
    StripeS710,
    StripeS710Devkit,
    StripeT600,
    StripeT600Devkit,
    VerifoneUx700,
    VerifoneUx700Devkit,
    VerifoneV660p,
    VerifoneV660pDevkit,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl ListTerminalDeviceDeployGroupDeviceType {
    pub fn as_str(&self) -> &str {
        use ListTerminalDeviceDeployGroupDeviceType::*;
        match self {
            StripeS700 => "stripe_s700",
            StripeS700Devkit => "stripe_s700_devkit",
            StripeS710 => "stripe_s710",
            StripeS710Devkit => "stripe_s710_devkit",
            StripeT600 => "stripe_t600",
            StripeT600Devkit => "stripe_t600_devkit",
            VerifoneUx700 => "verifone_ux700",
            VerifoneUx700Devkit => "verifone_ux700_devkit",
            VerifoneV660p => "verifone_v660p",
            VerifoneV660pDevkit => "verifone_v660p_devkit",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for ListTerminalDeviceDeployGroupDeviceType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use ListTerminalDeviceDeployGroupDeviceType::*;
        match s {
            "stripe_s700" => Ok(StripeS700),
            "stripe_s700_devkit" => Ok(StripeS700Devkit),
            "stripe_s710" => Ok(StripeS710),
            "stripe_s710_devkit" => Ok(StripeS710Devkit),
            "stripe_t600" => Ok(StripeT600),
            "stripe_t600_devkit" => Ok(StripeT600Devkit),
            "verifone_ux700" => Ok(VerifoneUx700),
            "verifone_ux700_devkit" => Ok(VerifoneUx700Devkit),
            "verifone_v660p" => Ok(VerifoneV660p),
            "verifone_v660p_devkit" => Ok(VerifoneV660pDevkit),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "ListTerminalDeviceDeployGroupDeviceType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for ListTerminalDeviceDeployGroupDeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for ListTerminalDeviceDeployGroupDeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeviceDeployGroupDeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(ListTerminalDeviceDeployGroupDeviceType)).finish_non_exhaustive()
    }
}
impl serde::Serialize for ListTerminalDeviceDeployGroupDeviceType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for ListTerminalDeviceDeployGroupDeviceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Returns a list of `DeviceDeployGroup` objects.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ListTerminalDeviceDeployGroup {
    inner: ListTerminalDeviceDeployGroupBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListTerminalDeviceDeployGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListTerminalDeviceDeployGroup").finish_non_exhaustive()
    }
}
impl ListTerminalDeviceDeployGroup {
    /// Construct a new `ListTerminalDeviceDeployGroup`.
    pub fn new() -> Self {
        Self { inner: ListTerminalDeviceDeployGroupBuilder::new() }
    }
    /// Device type that maps to a deploy group
    pub fn device_type(
        mut self,
        device_type: impl Into<ListTerminalDeviceDeployGroupDeviceType>,
    ) -> Self {
        self.inner.device_type = Some(device_type.into());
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
    /// Whether or not to return default device deploy groups
    pub fn is_default(mut self, is_default: impl Into<bool>) -> Self {
        self.inner.is_default = Some(is_default.into());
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
impl Default for ListTerminalDeviceDeployGroup {
    fn default() -> Self {
        Self::new()
    }
}
impl ListTerminalDeviceDeployGroup {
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
        stripe_types::List<stripe_terminal::TerminalDeviceDeployGroup>,
    > {
        stripe_client_core::ListPaginator::new_list("/terminal/device_deploy_groups", &self.inner)
    }
}

impl StripeRequest for ListTerminalDeviceDeployGroup {
    type Output = stripe_types::List<stripe_terminal::TerminalDeviceDeployGroup>;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Get, "/terminal/device_deploy_groups").query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct RetrieveTerminalDeviceDeployGroupBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalDeviceDeployGroupBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalDeviceDeployGroupBuilder").finish_non_exhaustive()
    }
}
impl RetrieveTerminalDeviceDeployGroupBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Retrieves a `DeviceDeployGroup` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct RetrieveTerminalDeviceDeployGroup {
    inner: RetrieveTerminalDeviceDeployGroupBuilder,
    device_deploy_group: stripe_terminal::TerminalDeviceDeployGroupId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveTerminalDeviceDeployGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveTerminalDeviceDeployGroup").finish_non_exhaustive()
    }
}
impl RetrieveTerminalDeviceDeployGroup {
    /// Construct a new `RetrieveTerminalDeviceDeployGroup`.
    pub fn new(
        device_deploy_group: impl Into<stripe_terminal::TerminalDeviceDeployGroupId>,
    ) -> Self {
        Self {
            device_deploy_group: device_deploy_group.into(),
            inner: RetrieveTerminalDeviceDeployGroupBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl RetrieveTerminalDeviceDeployGroup {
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

impl StripeRequest for RetrieveTerminalDeviceDeployGroup {
    type Output = stripe_terminal::TerminalDeviceDeployGroup;

    fn build(&self) -> RequestBuilder {
        let device_deploy_group = &self.device_deploy_group;
        RequestBuilder::new(
            StripeMethod::Get,
            format!("/terminal/device_deploy_groups/{device_deploy_group}"),
        )
        .query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct CreateTerminalDeviceDeployGroupBuilder {
    compatible_device_types: Vec<CreateTerminalDeviceDeployGroupCompatibleDeviceTypes>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_default: Option<bool>,
    name: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeviceDeployGroupBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeviceDeployGroupBuilder").finish_non_exhaustive()
    }
}
impl CreateTerminalDeviceDeployGroupBuilder {
    fn new(
        compatible_device_types: impl Into<Vec<CreateTerminalDeviceDeployGroupCompatibleDeviceTypes>>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            compatible_device_types: compatible_device_types.into(),
            expand: None,
            is_default: None,
            name: name.into(),
        }
    }
}
/// List of compatible device types for this device deploy group.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    StripeS700,
    StripeS700Devkit,
    StripeS710,
    StripeS710Devkit,
    StripeT600,
    StripeT600Devkit,
    VerifoneUx700,
    VerifoneUx700Devkit,
    VerifoneV660p,
    VerifoneV660pDevkit,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    pub fn as_str(&self) -> &str {
        use CreateTerminalDeviceDeployGroupCompatibleDeviceTypes::*;
        match self {
            StripeS700 => "stripe_s700",
            StripeS700Devkit => "stripe_s700_devkit",
            StripeS710 => "stripe_s710",
            StripeS710Devkit => "stripe_s710_devkit",
            StripeT600 => "stripe_t600",
            StripeT600Devkit => "stripe_t600_devkit",
            VerifoneUx700 => "verifone_ux700",
            VerifoneUx700Devkit => "verifone_ux700_devkit",
            VerifoneV660p => "verifone_v660p",
            VerifoneV660pDevkit => "verifone_v660p_devkit",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateTerminalDeviceDeployGroupCompatibleDeviceTypes::*;
        match s {
            "stripe_s700" => Ok(StripeS700),
            "stripe_s700_devkit" => Ok(StripeS700Devkit),
            "stripe_s710" => Ok(StripeS710),
            "stripe_s710_devkit" => Ok(StripeS710Devkit),
            "stripe_t600" => Ok(StripeT600),
            "stripe_t600_devkit" => Ok(StripeT600Devkit),
            "verifone_ux700" => Ok(VerifoneUx700),
            "verifone_ux700_devkit" => Ok(VerifoneUx700Devkit),
            "verifone_v660p" => Ok(VerifoneV660p),
            "verifone_v660p_devkit" => Ok(VerifoneV660pDevkit),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateTerminalDeviceDeployGroupCompatibleDeviceTypes"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateTerminalDeviceDeployGroupCompatibleDeviceTypes))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Creates a new `DeviceDeployGroup` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateTerminalDeviceDeployGroup {
    inner: CreateTerminalDeviceDeployGroupBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateTerminalDeviceDeployGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateTerminalDeviceDeployGroup").finish_non_exhaustive()
    }
}
impl CreateTerminalDeviceDeployGroup {
    /// Construct a new `CreateTerminalDeviceDeployGroup`.
    pub fn new(
        compatible_device_types: impl Into<Vec<CreateTerminalDeviceDeployGroupCompatibleDeviceTypes>>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            inner: CreateTerminalDeviceDeployGroupBuilder::new(
                compatible_device_types.into(),
                name.into(),
            ),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Whether or not this is the default device deploy group.
    pub fn is_default(mut self, is_default: impl Into<bool>) -> Self {
        self.inner.is_default = Some(is_default.into());
        self
    }
}
impl CreateTerminalDeviceDeployGroup {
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

impl StripeRequest for CreateTerminalDeviceDeployGroup {
    type Output = stripe_terminal::TerminalDeviceDeployGroup;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Post, "/terminal/device_deploy_groups").form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct UpdateTerminalDeviceDeployGroupBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    compatible_device_types: Option<Vec<UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalDeviceDeployGroupBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalDeviceDeployGroupBuilder").finish_non_exhaustive()
    }
}
impl UpdateTerminalDeviceDeployGroupBuilder {
    fn new() -> Self {
        Self { compatible_device_types: None, expand: None, name: None }
    }
}
/// List of compatible device types for this device deploy group.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    StripeS700,
    StripeS700Devkit,
    StripeS710,
    StripeS710Devkit,
    StripeT600,
    StripeT600Devkit,
    VerifoneUx700,
    VerifoneUx700Devkit,
    VerifoneV660p,
    VerifoneV660pDevkit,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    pub fn as_str(&self) -> &str {
        use UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes::*;
        match self {
            StripeS700 => "stripe_s700",
            StripeS700Devkit => "stripe_s700_devkit",
            StripeS710 => "stripe_s710",
            StripeS710Devkit => "stripe_s710_devkit",
            StripeT600 => "stripe_t600",
            StripeT600Devkit => "stripe_t600_devkit",
            VerifoneUx700 => "verifone_ux700",
            VerifoneUx700Devkit => "verifone_ux700_devkit",
            VerifoneV660p => "verifone_v660p",
            VerifoneV660pDevkit => "verifone_v660p_devkit",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes::*;
        match s {
            "stripe_s700" => Ok(StripeS700),
            "stripe_s700_devkit" => Ok(StripeS700Devkit),
            "stripe_s710" => Ok(StripeS710),
            "stripe_s710_devkit" => Ok(StripeS710Devkit),
            "stripe_t600" => Ok(StripeT600),
            "stripe_t600_devkit" => Ok(StripeT600Devkit),
            "verifone_ux700" => Ok(VerifoneUx700),
            "verifone_ux700_devkit" => Ok(VerifoneUx700Devkit),
            "verifone_v660p" => Ok(VerifoneV660p),
            "verifone_v660p_devkit" => Ok(VerifoneV660pDevkit),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Updates a new `DeviceDeployGroup` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateTerminalDeviceDeployGroup {
    inner: UpdateTerminalDeviceDeployGroupBuilder,
    device_deploy_group: stripe_terminal::TerminalDeviceDeployGroupId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateTerminalDeviceDeployGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateTerminalDeviceDeployGroup").finish_non_exhaustive()
    }
}
impl UpdateTerminalDeviceDeployGroup {
    /// Construct a new `UpdateTerminalDeviceDeployGroup`.
    pub fn new(
        device_deploy_group: impl Into<stripe_terminal::TerminalDeviceDeployGroupId>,
    ) -> Self {
        Self {
            device_deploy_group: device_deploy_group.into(),
            inner: UpdateTerminalDeviceDeployGroupBuilder::new(),
        }
    }
    /// List of compatible device types for this device deploy group.
    pub fn compatible_device_types(
        mut self,
        compatible_device_types: impl Into<Vec<UpdateTerminalDeviceDeployGroupCompatibleDeviceTypes>>,
    ) -> Self {
        self.inner.compatible_device_types = Some(compatible_device_types.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Name of the device deploy group.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.inner.name = Some(name.into());
        self
    }
}
impl UpdateTerminalDeviceDeployGroup {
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

impl StripeRequest for UpdateTerminalDeviceDeployGroup {
    type Output = stripe_terminal::TerminalDeviceDeployGroup;

    fn build(&self) -> RequestBuilder {
        let device_deploy_group = &self.device_deploy_group;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/terminal/device_deploy_groups/{device_deploy_group}"),
        )
        .form(&self.inner)
    }
}
