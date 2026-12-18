use stripe_client_core::{
    RequestBuilder, StripeBlockingClient, StripeClient, StripeMethod, StripeRequest,
};

#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ListIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    card: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cardholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    created: Option<stripe_types::RangeQueryTs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ending_before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    starting_after: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<stripe_shared::IssuingAuthorizationStatus>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl ListIssuingAuthorizationBuilder {
    fn new() -> Self {
        Self {
            card: None,
            cardholder: None,
            created: None,
            ending_before: None,
            expand: None,
            limit: None,
            starting_after: None,
            status: None,
        }
    }
}
/// Returns a list of Issuing `Authorization` objects.
/// The objects are sorted in descending order by creation date, with the most recently created object appearing first.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ListIssuingAuthorization {
    inner: ListIssuingAuthorizationBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ListIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ListIssuingAuthorization").finish_non_exhaustive()
    }
}
impl ListIssuingAuthorization {
    /// Construct a new `ListIssuingAuthorization`.
    pub fn new() -> Self {
        Self { inner: ListIssuingAuthorizationBuilder::new() }
    }
    /// Only return authorizations that belong to the given card.
    pub fn card(mut self, card: impl Into<String>) -> Self {
        self.inner.card = Some(card.into());
        self
    }
    /// Only return authorizations that belong to the given cardholder.
    pub fn cardholder(mut self, cardholder: impl Into<String>) -> Self {
        self.inner.cardholder = Some(cardholder.into());
        self
    }
    /// Only return authorizations that were created during the given date interval.
    pub fn created(mut self, created: impl Into<stripe_types::RangeQueryTs>) -> Self {
        self.inner.created = Some(created.into());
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
    /// Only return authorizations with the given status. One of `pending`, `closed`, or `reversed`.
    pub fn status(mut self, status: impl Into<stripe_shared::IssuingAuthorizationStatus>) -> Self {
        self.inner.status = Some(status.into());
        self
    }
}
impl Default for ListIssuingAuthorization {
    fn default() -> Self {
        Self::new()
    }
}
impl ListIssuingAuthorization {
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
    ) -> stripe_client_core::ListPaginator<stripe_types::List<stripe_shared::IssuingAuthorization>>
    {
        stripe_client_core::ListPaginator::new_list("/issuing/authorizations", &self.inner)
    }
}

impl StripeRequest for ListIssuingAuthorization {
    type Output = stripe_types::List<stripe_shared::IssuingAuthorization>;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Get, "/issuing/authorizations").query(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct RetrieveIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl RetrieveIssuingAuthorizationBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Retrieves an Issuing `Authorization` object.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct RetrieveIssuingAuthorization {
    inner: RetrieveIssuingAuthorizationBuilder,
    authorization: stripe_shared::IssuingAuthorizationId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RetrieveIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RetrieveIssuingAuthorization").finish_non_exhaustive()
    }
}
impl RetrieveIssuingAuthorization {
    /// Construct a new `RetrieveIssuingAuthorization`.
    pub fn new(authorization: impl Into<stripe_shared::IssuingAuthorizationId>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: RetrieveIssuingAuthorizationBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl RetrieveIssuingAuthorization {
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

impl StripeRequest for RetrieveIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(StripeMethod::Get, format!("/issuing/authorizations/{authorization}"))
            .query(&self.inner)
    }
}
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct UpdateIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<std::collections::HashMap<String, String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl UpdateIssuingAuthorizationBuilder {
    fn new() -> Self {
        Self { expand: None, metadata: None }
    }
}
/// Updates the specified Issuing `Authorization` object by setting the values of the parameters passed.
/// Any parameters not provided will be left unchanged.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct UpdateIssuingAuthorization {
    inner: UpdateIssuingAuthorizationBuilder,
    authorization: stripe_shared::IssuingAuthorizationId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for UpdateIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UpdateIssuingAuthorization").finish_non_exhaustive()
    }
}
impl UpdateIssuingAuthorization {
    /// Construct a new `UpdateIssuingAuthorization`.
    pub fn new(authorization: impl Into<stripe_shared::IssuingAuthorizationId>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: UpdateIssuingAuthorizationBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Set of [key-value pairs](https://docs.stripe.com/api/metadata) that you can attach to an object.
    /// This can be useful for storing additional information about the object in a structured format.
    /// Individual keys can be unset by posting an empty value to them.
    /// All keys can be unset by posting an empty value to `metadata`.
    pub fn metadata(
        mut self,
        metadata: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.inner.metadata = Some(metadata.into());
        self
    }
}
impl UpdateIssuingAuthorization {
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

impl StripeRequest for UpdateIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(StripeMethod::Post, format!("/issuing/authorizations/{authorization}"))
            .form(&self.inner)
    }
}
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ApproveIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<std::collections::HashMap<String, String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ApproveIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ApproveIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl ApproveIssuingAuthorizationBuilder {
    fn new() -> Self {
        Self { amount: None, expand: None, metadata: None }
    }
}
/// \[Deprecated\] Approves a pending Issuing `Authorization` object.
/// This request should be made within the timeout window of the [real-time authorization](https://stripe.com/docs/issuing/controls/real-time-authorizations) flow.
///
/// This method is deprecated.
/// Instead, [respond directly to the webhook request to approve an authorization](https://stripe.com/docs/issuing/controls/real-time-authorizations#authorization-handling).
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ApproveIssuingAuthorization {
    inner: ApproveIssuingAuthorizationBuilder,
    authorization: stripe_shared::IssuingAuthorizationId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ApproveIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ApproveIssuingAuthorization").finish_non_exhaustive()
    }
}
impl ApproveIssuingAuthorization {
    /// Construct a new `ApproveIssuingAuthorization`.
    pub fn new(authorization: impl Into<stripe_shared::IssuingAuthorizationId>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: ApproveIssuingAuthorizationBuilder::new(),
        }
    }
    /// If the authorization's `pending_request.is_amount_controllable` property is `true`, you may provide this value to approve a lower amount than `pending_request.amount`.
    /// Must be positive (use [`decline`](https://docs.stripe.com/api/issuing/authorizations/decline) to decline an authorization request).
    /// If you provide a higher amount, Stripe approves the requested amount, except for [fuel dispenser status checks](https://docs.stripe.com/issuing/purchases/authorizations#fuel-dispenser-authorizations).
    pub fn amount(mut self, amount: impl Into<i64>) -> Self {
        self.inner.amount = Some(amount.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Set of [key-value pairs](https://docs.stripe.com/api/metadata) that you can attach to an object.
    /// This can be useful for storing additional information about the object in a structured format.
    /// Individual keys can be unset by posting an empty value to them.
    /// All keys can be unset by posting an empty value to `metadata`.
    pub fn metadata(
        mut self,
        metadata: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.inner.metadata = Some(metadata.into());
        self
    }
}
impl ApproveIssuingAuthorization {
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

impl StripeRequest for ApproveIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/issuing/authorizations/{authorization}/approve"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct DeclineIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<std::collections::HashMap<String, String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for DeclineIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("DeclineIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl DeclineIssuingAuthorizationBuilder {
    fn new() -> Self {
        Self { expand: None, metadata: None }
    }
}
/// \[Deprecated\] Declines a pending Issuing `Authorization` object.
/// This request should be made within the timeout window of the [real time authorization](https://stripe.com/docs/issuing/controls/real-time-authorizations) flow.
/// This method is deprecated.
/// Instead, [respond directly to the webhook request to decline an authorization](https://stripe.com/docs/issuing/controls/real-time-authorizations#authorization-handling).
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct DeclineIssuingAuthorization {
    inner: DeclineIssuingAuthorizationBuilder,
    authorization: stripe_shared::IssuingAuthorizationId,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for DeclineIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("DeclineIssuingAuthorization").finish_non_exhaustive()
    }
}
impl DeclineIssuingAuthorization {
    /// Construct a new `DeclineIssuingAuthorization`.
    pub fn new(authorization: impl Into<stripe_shared::IssuingAuthorizationId>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: DeclineIssuingAuthorizationBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Set of [key-value pairs](https://docs.stripe.com/api/metadata) that you can attach to an object.
    /// This can be useful for storing additional information about the object in a structured format.
    /// Individual keys can be unset by posting an empty value to them.
    /// All keys can be unset by posting an empty value to `metadata`.
    pub fn metadata(
        mut self,
        metadata: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.inner.metadata = Some(metadata.into());
        self
    }
}
impl DeclineIssuingAuthorization {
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

impl StripeRequest for DeclineIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/issuing/authorizations/{authorization}/decline"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct CreateIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount_details: Option<CreateIssuingAuthorizationAmountDetails>,
    #[serde(skip_serializing_if = "Option::is_none")]
    authorization_method: Option<stripe_shared::IssuingAuthorizationAuthorizationMethod>,
    card: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency: Option<stripe_types::Currency>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fleet: Option<CreateIssuingAuthorizationFleet>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fraud_disputability_likelihood: Option<CreateIssuingAuthorizationFraudDisputabilityLikelihood>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fuel: Option<CreateIssuingAuthorizationFuel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_amount_controllable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    merchant_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    merchant_currency: Option<stripe_types::Currency>,
    #[serde(skip_serializing_if = "Option::is_none")]
    merchant_data: Option<CreateIssuingAuthorizationMerchantData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    network_data: Option<CreateIssuingAuthorizationNetworkData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    risk_assessment: Option<CreateIssuingAuthorizationRiskAssessment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    verification_data: Option<CreateIssuingAuthorizationVerificationData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wallet: Option<CreateIssuingAuthorizationWallet>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationBuilder {
    fn new(card: impl Into<String>) -> Self {
        Self {
            amount: None,
            amount_details: None,
            authorization_method: None,
            card: card.into(),
            currency: None,
            expand: None,
            fleet: None,
            fraud_disputability_likelihood: None,
            fuel: None,
            is_amount_controllable: None,
            merchant_amount: None,
            merchant_currency: None,
            merchant_data: None,
            network_data: None,
            risk_assessment: None,
            verification_data: None,
            wallet: None,
        }
    }
}
/// Detailed breakdown of amount components.
/// These amounts are denominated in `currency` and in the [smallest currency unit](https://docs.stripe.com/currencies#zero-decimal).
#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationAmountDetails {
    /// The ATM withdrawal fee.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atm_fee: Option<i64>,
    /// The amount of cash requested by the cardholder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cashback_amount: Option<i64>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationAmountDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationAmountDetails").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationAmountDetails {
    pub fn new() -> Self {
        Self { atm_fee: None, cashback_amount: None }
    }
}
impl Default for CreateIssuingAuthorizationAmountDetails {
    fn default() -> Self {
        Self::new()
    }
}
/// Fleet-specific information for authorizations using Fleet cards.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationFleet {
    /// Answers to prompts presented to the cardholder at the point of sale.
    /// Prompted fields vary depending on the configuration of your physical fleet cards.
    /// Typical points of sale support only numeric entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cardholder_prompt_data: Option<FleetCardholderPromptDataSpecs>,
    /// The type of purchase. One of `fuel_purchase`, `non_fuel_purchase`, or `fuel_and_non_fuel_purchase`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_type: Option<CreateIssuingAuthorizationFleetPurchaseType>,
    /// More information about the total amount.
    /// This information is not guaranteed to be accurate as some merchants may provide unreliable data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_breakdown: Option<FleetReportedBreakdownSpecs>,
    /// The type of fuel service. One of `non_fuel_transaction`, `full_service`, or `self_service`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_type: Option<CreateIssuingAuthorizationFleetServiceType>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationFleet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationFleet").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationFleet {
    pub fn new() -> Self {
        Self {
            cardholder_prompt_data: None,
            purchase_type: None,
            reported_breakdown: None,
            service_type: None,
        }
    }
}
impl Default for CreateIssuingAuthorizationFleet {
    fn default() -> Self {
        Self::new()
    }
}
/// The type of purchase. One of `fuel_purchase`, `non_fuel_purchase`, or `fuel_and_non_fuel_purchase`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationFleetPurchaseType {
    FuelAndNonFuelPurchase,
    FuelPurchase,
    NonFuelPurchase,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationFleetPurchaseType {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationFleetPurchaseType::*;
        match self {
            FuelAndNonFuelPurchase => "fuel_and_non_fuel_purchase",
            FuelPurchase => "fuel_purchase",
            NonFuelPurchase => "non_fuel_purchase",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationFleetPurchaseType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationFleetPurchaseType::*;
        match s {
            "fuel_and_non_fuel_purchase" => Ok(FuelAndNonFuelPurchase),
            "fuel_purchase" => Ok(FuelPurchase),
            "non_fuel_purchase" => Ok(NonFuelPurchase),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationFleetPurchaseType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationFleetPurchaseType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationFleetPurchaseType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationFleetPurchaseType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The type of fuel service. One of `non_fuel_transaction`, `full_service`, or `self_service`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationFleetServiceType {
    FullService,
    NonFuelTransaction,
    SelfService,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationFleetServiceType {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationFleetServiceType::*;
        match self {
            FullService => "full_service",
            NonFuelTransaction => "non_fuel_transaction",
            SelfService => "self_service",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationFleetServiceType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationFleetServiceType::*;
        match s {
            "full_service" => Ok(FullService),
            "non_fuel_transaction" => Ok(NonFuelTransaction),
            "self_service" => Ok(SelfService),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationFleetServiceType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationFleetServiceType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationFleetServiceType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationFleetServiceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Probability that this transaction can be disputed in the event of fraud.
/// Assessed by comparing the characteristics of the authorization to card network rules.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationFraudDisputabilityLikelihood {
    Neutral,
    Unknown,
    VeryLikely,
    VeryUnlikely,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    /// This variant is prefixed with an underscore to avoid conflicts with Stripe's 'Unknown' variant.
    _Unknown(String),
}
impl CreateIssuingAuthorizationFraudDisputabilityLikelihood {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationFraudDisputabilityLikelihood::*;
        match self {
            Neutral => "neutral",
            Unknown => "unknown",
            VeryLikely => "very_likely",
            VeryUnlikely => "very_unlikely",
            _Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationFraudDisputabilityLikelihood {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationFraudDisputabilityLikelihood::*;
        match s {
            "neutral" => Ok(Neutral),
            "unknown" => Ok(Unknown),
            "very_likely" => Ok(VeryLikely),
            "very_unlikely" => Ok(VeryUnlikely),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationFraudDisputabilityLikelihood"
                );
                Ok(_Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationFraudDisputabilityLikelihood {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationFraudDisputabilityLikelihood {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationFraudDisputabilityLikelihood {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationFraudDisputabilityLikelihood))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationFraudDisputabilityLikelihood {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationFraudDisputabilityLikelihood {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Information about fuel that was purchased with this transaction.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationFuel {
    /// [Conexxus Payment System Product Code](https://www.conexxus.org/conexxus-payment-system-product-codes) identifying the primary fuel product purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_product_code: Option<String>,
    /// The quantity of `unit`s of fuel that was dispensed, represented as a decimal string with at most 12 decimal places.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_decimal: Option<String>,
    /// The type of fuel that was purchased.
    /// One of `diesel`, `unleaded_plus`, `unleaded_regular`, `unleaded_super`, or `other`.
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_: Option<CreateIssuingAuthorizationFuelType>,
    /// The units for `quantity_decimal`.
    /// One of `charging_minute`, `imperial_gallon`, `kilogram`, `kilowatt_hour`, `liter`, `pound`, `us_gallon`, or `other`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<CreateIssuingAuthorizationFuelUnit>,
    /// The cost in cents per each unit of fuel, represented as a decimal string with at most 12 decimal places.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_cost_decimal: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationFuel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationFuel").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationFuel {
    pub fn new() -> Self {
        Self {
            industry_product_code: None,
            quantity_decimal: None,
            type_: None,
            unit: None,
            unit_cost_decimal: None,
        }
    }
}
impl Default for CreateIssuingAuthorizationFuel {
    fn default() -> Self {
        Self::new()
    }
}
/// The type of fuel that was purchased.
/// One of `diesel`, `unleaded_plus`, `unleaded_regular`, `unleaded_super`, or `other`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationFuelType {
    Diesel,
    Other,
    UnleadedPlus,
    UnleadedRegular,
    UnleadedSuper,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationFuelType {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationFuelType::*;
        match self {
            Diesel => "diesel",
            Other => "other",
            UnleadedPlus => "unleaded_plus",
            UnleadedRegular => "unleaded_regular",
            UnleadedSuper => "unleaded_super",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationFuelType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationFuelType::*;
        match s {
            "diesel" => Ok(Diesel),
            "other" => Ok(Other),
            "unleaded_plus" => Ok(UnleadedPlus),
            "unleaded_regular" => Ok(UnleadedRegular),
            "unleaded_super" => Ok(UnleadedSuper),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationFuelType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationFuelType)).finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationFuelType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationFuelType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The units for `quantity_decimal`.
/// One of `charging_minute`, `imperial_gallon`, `kilogram`, `kilowatt_hour`, `liter`, `pound`, `us_gallon`, or `other`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationFuelUnit {
    ChargingMinute,
    ImperialGallon,
    Kilogram,
    KilowattHour,
    Liter,
    Other,
    Pound,
    UsGallon,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationFuelUnit {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationFuelUnit::*;
        match self {
            ChargingMinute => "charging_minute",
            ImperialGallon => "imperial_gallon",
            Kilogram => "kilogram",
            KilowattHour => "kilowatt_hour",
            Liter => "liter",
            Other => "other",
            Pound => "pound",
            UsGallon => "us_gallon",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationFuelUnit {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationFuelUnit::*;
        match s {
            "charging_minute" => Ok(ChargingMinute),
            "imperial_gallon" => Ok(ImperialGallon),
            "kilogram" => Ok(Kilogram),
            "kilowatt_hour" => Ok(KilowattHour),
            "liter" => Ok(Liter),
            "other" => Ok(Other),
            "pound" => Ok(Pound),
            "us_gallon" => Ok(UsGallon),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationFuelUnit"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationFuelUnit)).finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationFuelUnit {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationFuelUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Details about the seller (grocery store, e-commerce website, etc.) where the card authorization happened.
/// Provide `merchant_data.state` and `merchant_data.postal_code` only if `merchant_data.country` is `US` or `CA`, or they will be ignored.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationMerchantData {
    /// A categorization of the seller's type of business.
    /// See our [merchant categories guide](https://docs.stripe.com/issuing/merchant-categories) for a list of possible values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<CreateIssuingAuthorizationMerchantDataCategory>,
    /// City where the seller is located
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Country where the seller is located
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Name of the seller
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identifier assigned to the seller by the card network.
    /// Different card networks may assign different network_id fields to the same merchant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    /// Postal code where the seller is located
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// State where the seller is located
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// An ID assigned by the seller to the location of the sale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_id: Option<String>,
    /// URL provided by the merchant on a 3DS request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationMerchantData {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationMerchantData").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationMerchantData {
    pub fn new() -> Self {
        Self {
            category: None,
            city: None,
            country: None,
            name: None,
            network_id: None,
            postal_code: None,
            state: None,
            terminal_id: None,
            url: None,
        }
    }
}
impl Default for CreateIssuingAuthorizationMerchantData {
    fn default() -> Self {
        Self::new()
    }
}
/// A categorization of the seller's type of business.
/// See our [merchant categories guide](https://docs.stripe.com/issuing/merchant-categories) for a list of possible values.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationMerchantDataCategory {
    AcRefrigerationRepair,
    AccountingBookkeepingServices,
    AdvertisingServices,
    AgriculturalCooperative,
    AirlinesAirCarriers,
    AirportsFlyingFields,
    AmbulanceServices,
    AmusementParksCarnivals,
    AntiqueReproductions,
    AntiqueShops,
    Aquariums,
    ArchitecturalSurveyingServices,
    ArtDealersAndGalleries,
    ArtistsSupplyAndCraftShops,
    AutoAndHomeSupplyStores,
    AutoBodyRepairShops,
    AutoPaintShops,
    AutoServiceShops,
    AutomatedCashDisburse,
    AutomatedFuelDispensers,
    AutomobileAssociations,
    AutomotivePartsAndAccessoriesStores,
    AutomotiveTireStores,
    BailAndBondPayments,
    Bakeries,
    BandsOrchestras,
    BarberAndBeautyShops,
    BettingCasinoGambling,
    BicycleShops,
    BilliardPoolEstablishments,
    BoatDealers,
    BoatRentalsAndLeases,
    BookStores,
    BooksPeriodicalsAndNewspapers,
    BowlingAlleys,
    BusLines,
    BusinessSecretarialSchools,
    BuyingShoppingServices,
    CableSatelliteAndOtherPayTelevisionAndRadio,
    CameraAndPhotographicSupplyStores,
    CandyNutAndConfectioneryStores,
    CarAndTruckDealersNewUsed,
    CarAndTruckDealersUsedOnly,
    CarRentalAgencies,
    CarWashes,
    CarpentryServices,
    CarpetUpholsteryCleaning,
    Caterers,
    CharitableAndSocialServiceOrganizationsFundraising,
    ChemicalsAndAlliedProducts,
    ChildCareServices,
    ChildrensAndInfantsWearStores,
    ChiropodistsPodiatrists,
    Chiropractors,
    CigarStoresAndStands,
    CivicSocialFraternalAssociations,
    CleaningAndMaintenance,
    ClothingRental,
    CollegesUniversities,
    CommercialEquipment,
    CommercialFootwear,
    CommercialPhotographyArtAndGraphics,
    CommuterTransportAndFerries,
    ComputerNetworkServices,
    ComputerProgramming,
    ComputerRepair,
    ComputerSoftwareStores,
    ComputersPeripheralsAndSoftware,
    ConcreteWorkServices,
    ConstructionMaterials,
    ConsultingPublicRelations,
    CorrespondenceSchools,
    CosmeticStores,
    CounselingServices,
    CountryClubs,
    CourierServices,
    CourtCosts,
    CreditReportingAgencies,
    CruiseLines,
    DairyProductsStores,
    DanceHallStudiosSchools,
    DatingEscortServices,
    DentistsOrthodontists,
    DepartmentStores,
    DetectiveAgencies,
    DigitalGoodsApplications,
    DigitalGoodsGames,
    DigitalGoodsLargeVolume,
    DigitalGoodsMedia,
    DirectMarketingCatalogMerchant,
    DirectMarketingCombinationCatalogAndRetailMerchant,
    DirectMarketingInboundTelemarketing,
    DirectMarketingInsuranceServices,
    DirectMarketingOther,
    DirectMarketingOutboundTelemarketing,
    DirectMarketingSubscription,
    DirectMarketingTravel,
    DiscountStores,
    Doctors,
    DoorToDoorSales,
    DraperyWindowCoveringAndUpholsteryStores,
    DrinkingPlaces,
    DrugStoresAndPharmacies,
    DrugsDrugProprietariesAndDruggistSundries,
    DryCleaners,
    DurableGoods,
    DutyFreeStores,
    EatingPlacesRestaurants,
    EducationalServices,
    ElectricRazorStores,
    ElectricVehicleCharging,
    ElectricalPartsAndEquipment,
    ElectricalServices,
    ElectronicsRepairShops,
    ElectronicsStores,
    ElementarySecondarySchools,
    EmergencyServicesGcasVisaUseOnly,
    EmploymentTempAgencies,
    EquipmentRental,
    ExterminatingServices,
    FamilyClothingStores,
    FastFoodRestaurants,
    FinancialInstitutions,
    FinesGovernmentAdministrativeEntities,
    FireplaceFireplaceScreensAndAccessoriesStores,
    FloorCoveringStores,
    Florists,
    FloristsSuppliesNurseryStockAndFlowers,
    FreezerAndLockerMeatProvisioners,
    FuelDealersNonAutomotive,
    FuneralServicesCrematories,
    FurnitureHomeFurnishingsAndEquipmentStoresExceptAppliances,
    FurnitureRepairRefinishing,
    FurriersAndFurShops,
    GeneralServices,
    GiftCardNoveltyAndSouvenirShops,
    GlassPaintAndWallpaperStores,
    GlasswareCrystalStores,
    GolfCoursesPublic,
    GovernmentLicensedHorseDogRacingUsRegionOnly,
    GovernmentLicensedOnlineCasionsOnlineGamblingUsRegionOnly,
    GovernmentOwnedLotteriesNonUsRegion,
    GovernmentOwnedLotteriesUsRegionOnly,
    GovernmentServices,
    GroceryStoresSupermarkets,
    HardwareEquipmentAndSupplies,
    HardwareStores,
    HealthAndBeautySpas,
    HearingAidsSalesAndSupplies,
    HeatingPlumbingAC,
    HobbyToyAndGameShops,
    HomeSupplyWarehouseStores,
    Hospitals,
    HotelsMotelsAndResorts,
    HouseholdApplianceStores,
    IndustrialSupplies,
    InformationRetrievalServices,
    InsuranceDefault,
    InsuranceUnderwritingPremiums,
    IntraCompanyPurchases,
    JewelryStoresWatchesClocksAndSilverwareStores,
    LandscapingServices,
    Laundries,
    LaundryCleaningServices,
    LegalServicesAttorneys,
    LuggageAndLeatherGoodsStores,
    LumberBuildingMaterialsStores,
    ManualCashDisburse,
    MarinasServiceAndSupplies,
    Marketplaces,
    MasonryStoneworkAndPlaster,
    MassageParlors,
    MedicalAndDentalLabs,
    MedicalDentalOphthalmicAndHospitalEquipmentAndSupplies,
    MedicalServices,
    MembershipOrganizations,
    MensAndBoysClothingAndAccessoriesStores,
    MensWomensClothingStores,
    MetalServiceCenters,
    MiscellaneousApparelAndAccessoryShops,
    MiscellaneousAutoDealers,
    MiscellaneousBusinessServices,
    MiscellaneousFoodStores,
    MiscellaneousGeneralMerchandise,
    MiscellaneousGeneralServices,
    MiscellaneousHomeFurnishingSpecialtyStores,
    MiscellaneousPublishingAndPrinting,
    MiscellaneousRecreationServices,
    MiscellaneousRepairShops,
    MiscellaneousSpecialtyRetail,
    MobileHomeDealers,
    MotionPictureTheaters,
    MotorFreightCarriersAndTrucking,
    MotorHomesDealers,
    MotorVehicleSuppliesAndNewParts,
    MotorcycleShopsAndDealers,
    MotorcycleShopsDealers,
    MusicStoresMusicalInstrumentsPianosAndSheetMusic,
    NewsDealersAndNewsstands,
    NonFiMoneyOrders,
    NonFiStoredValueCardPurchaseLoad,
    NondurableGoods,
    NurseriesLawnAndGardenSupplyStores,
    NursingPersonalCare,
    OfficeAndCommercialFurniture,
    OpticiansEyeglasses,
    OptometristsOphthalmologist,
    OrthopedicGoodsProstheticDevices,
    Osteopaths,
    PackageStoresBeerWineAndLiquor,
    PaintsVarnishesAndSupplies,
    ParkingLotsGarages,
    PassengerRailways,
    PawnShops,
    PetShopsPetFoodAndSupplies,
    PetroleumAndPetroleumProducts,
    PhotoDeveloping,
    PhotographicPhotocopyMicrofilmEquipmentAndSupplies,
    PhotographicStudios,
    PictureVideoProduction,
    PieceGoodsNotionsAndOtherDryGoods,
    PlumbingHeatingEquipmentAndSupplies,
    PoliticalOrganizations,
    PostalServicesGovernmentOnly,
    PreciousStonesAndMetalsWatchesAndJewelry,
    ProfessionalServices,
    PublicWarehousingAndStorage,
    QuickCopyReproAndBlueprint,
    Railroads,
    RealEstateAgentsAndManagersRentals,
    RecordStores,
    RecreationalVehicleRentals,
    ReligiousGoodsStores,
    ReligiousOrganizations,
    RoofingSidingSheetMetal,
    SecretarialSupportServices,
    SecurityBrokersDealers,
    ServiceStations,
    SewingNeedleworkFabricAndPieceGoodsStores,
    ShoeRepairHatCleaning,
    ShoeStores,
    SmallApplianceRepair,
    SnowmobileDealers,
    SpecialTradeServices,
    SpecialtyCleaning,
    SportingGoodsStores,
    SportingRecreationCamps,
    SportsAndRidingApparelStores,
    SportsClubsFields,
    StampAndCoinStores,
    StationaryOfficeSuppliesPrintingAndWritingPaper,
    StationeryStoresOfficeAndSchoolSupplyStores,
    SwimmingPoolsSales,
    TUiTravelGermany,
    TailorsAlterations,
    TaxPaymentsGovernmentAgencies,
    TaxPreparationServices,
    TaxicabsLimousines,
    TelecommunicationEquipmentAndTelephoneSales,
    TelecommunicationServices,
    TelegraphServices,
    TentAndAwningShops,
    TestingLaboratories,
    TheatricalTicketAgencies,
    Timeshares,
    TireRetreadingAndRepair,
    TollsBridgeFees,
    TouristAttractionsAndExhibits,
    TowingServices,
    TrailerParksCampgrounds,
    TransportationServices,
    TravelAgenciesTourOperators,
    TruckStopIteration,
    TruckUtilityTrailerRentals,
    TypesettingPlateMakingAndRelatedServices,
    TypewriterStores,
    USFederalGovernmentAgenciesOrDepartments,
    UniformsCommercialClothing,
    UsedMerchandiseAndSecondhandStores,
    Utilities,
    VarietyStores,
    VeterinaryServices,
    VideoAmusementGameSupplies,
    VideoGameArcades,
    VideoTapeRentalStores,
    VocationalTradeSchools,
    WatchJewelryRepair,
    WeldingRepair,
    WholesaleClubs,
    WigAndToupeeStores,
    WiresMoneyOrders,
    WomensAccessoryAndSpecialtyShops,
    WomensReadyToWearStores,
    WreckingAndSalvageYards,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationMerchantDataCategory {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationMerchantDataCategory::*;
        match self {
            AcRefrigerationRepair => "ac_refrigeration_repair",
            AccountingBookkeepingServices => "accounting_bookkeeping_services",
            AdvertisingServices => "advertising_services",
            AgriculturalCooperative => "agricultural_cooperative",
            AirlinesAirCarriers => "airlines_air_carriers",
            AirportsFlyingFields => "airports_flying_fields",
            AmbulanceServices => "ambulance_services",
            AmusementParksCarnivals => "amusement_parks_carnivals",
            AntiqueReproductions => "antique_reproductions",
            AntiqueShops => "antique_shops",
            Aquariums => "aquariums",
            ArchitecturalSurveyingServices => "architectural_surveying_services",
            ArtDealersAndGalleries => "art_dealers_and_galleries",
            ArtistsSupplyAndCraftShops => "artists_supply_and_craft_shops",
            AutoAndHomeSupplyStores => "auto_and_home_supply_stores",
            AutoBodyRepairShops => "auto_body_repair_shops",
            AutoPaintShops => "auto_paint_shops",
            AutoServiceShops => "auto_service_shops",
            AutomatedCashDisburse => "automated_cash_disburse",
            AutomatedFuelDispensers => "automated_fuel_dispensers",
            AutomobileAssociations => "automobile_associations",
            AutomotivePartsAndAccessoriesStores => "automotive_parts_and_accessories_stores",
            AutomotiveTireStores => "automotive_tire_stores",
            BailAndBondPayments => "bail_and_bond_payments",
            Bakeries => "bakeries",
            BandsOrchestras => "bands_orchestras",
            BarberAndBeautyShops => "barber_and_beauty_shops",
            BettingCasinoGambling => "betting_casino_gambling",
            BicycleShops => "bicycle_shops",
            BilliardPoolEstablishments => "billiard_pool_establishments",
            BoatDealers => "boat_dealers",
            BoatRentalsAndLeases => "boat_rentals_and_leases",
            BookStores => "book_stores",
            BooksPeriodicalsAndNewspapers => "books_periodicals_and_newspapers",
            BowlingAlleys => "bowling_alleys",
            BusLines => "bus_lines",
            BusinessSecretarialSchools => "business_secretarial_schools",
            BuyingShoppingServices => "buying_shopping_services",
            CableSatelliteAndOtherPayTelevisionAndRadio => {
                "cable_satellite_and_other_pay_television_and_radio"
            }
            CameraAndPhotographicSupplyStores => "camera_and_photographic_supply_stores",
            CandyNutAndConfectioneryStores => "candy_nut_and_confectionery_stores",
            CarAndTruckDealersNewUsed => "car_and_truck_dealers_new_used",
            CarAndTruckDealersUsedOnly => "car_and_truck_dealers_used_only",
            CarRentalAgencies => "car_rental_agencies",
            CarWashes => "car_washes",
            CarpentryServices => "carpentry_services",
            CarpetUpholsteryCleaning => "carpet_upholstery_cleaning",
            Caterers => "caterers",
            CharitableAndSocialServiceOrganizationsFundraising => {
                "charitable_and_social_service_organizations_fundraising"
            }
            ChemicalsAndAlliedProducts => "chemicals_and_allied_products",
            ChildCareServices => "child_care_services",
            ChildrensAndInfantsWearStores => "childrens_and_infants_wear_stores",
            ChiropodistsPodiatrists => "chiropodists_podiatrists",
            Chiropractors => "chiropractors",
            CigarStoresAndStands => "cigar_stores_and_stands",
            CivicSocialFraternalAssociations => "civic_social_fraternal_associations",
            CleaningAndMaintenance => "cleaning_and_maintenance",
            ClothingRental => "clothing_rental",
            CollegesUniversities => "colleges_universities",
            CommercialEquipment => "commercial_equipment",
            CommercialFootwear => "commercial_footwear",
            CommercialPhotographyArtAndGraphics => "commercial_photography_art_and_graphics",
            CommuterTransportAndFerries => "commuter_transport_and_ferries",
            ComputerNetworkServices => "computer_network_services",
            ComputerProgramming => "computer_programming",
            ComputerRepair => "computer_repair",
            ComputerSoftwareStores => "computer_software_stores",
            ComputersPeripheralsAndSoftware => "computers_peripherals_and_software",
            ConcreteWorkServices => "concrete_work_services",
            ConstructionMaterials => "construction_materials",
            ConsultingPublicRelations => "consulting_public_relations",
            CorrespondenceSchools => "correspondence_schools",
            CosmeticStores => "cosmetic_stores",
            CounselingServices => "counseling_services",
            CountryClubs => "country_clubs",
            CourierServices => "courier_services",
            CourtCosts => "court_costs",
            CreditReportingAgencies => "credit_reporting_agencies",
            CruiseLines => "cruise_lines",
            DairyProductsStores => "dairy_products_stores",
            DanceHallStudiosSchools => "dance_hall_studios_schools",
            DatingEscortServices => "dating_escort_services",
            DentistsOrthodontists => "dentists_orthodontists",
            DepartmentStores => "department_stores",
            DetectiveAgencies => "detective_agencies",
            DigitalGoodsApplications => "digital_goods_applications",
            DigitalGoodsGames => "digital_goods_games",
            DigitalGoodsLargeVolume => "digital_goods_large_volume",
            DigitalGoodsMedia => "digital_goods_media",
            DirectMarketingCatalogMerchant => "direct_marketing_catalog_merchant",
            DirectMarketingCombinationCatalogAndRetailMerchant => {
                "direct_marketing_combination_catalog_and_retail_merchant"
            }
            DirectMarketingInboundTelemarketing => "direct_marketing_inbound_telemarketing",
            DirectMarketingInsuranceServices => "direct_marketing_insurance_services",
            DirectMarketingOther => "direct_marketing_other",
            DirectMarketingOutboundTelemarketing => "direct_marketing_outbound_telemarketing",
            DirectMarketingSubscription => "direct_marketing_subscription",
            DirectMarketingTravel => "direct_marketing_travel",
            DiscountStores => "discount_stores",
            Doctors => "doctors",
            DoorToDoorSales => "door_to_door_sales",
            DraperyWindowCoveringAndUpholsteryStores => {
                "drapery_window_covering_and_upholstery_stores"
            }
            DrinkingPlaces => "drinking_places",
            DrugStoresAndPharmacies => "drug_stores_and_pharmacies",
            DrugsDrugProprietariesAndDruggistSundries => {
                "drugs_drug_proprietaries_and_druggist_sundries"
            }
            DryCleaners => "dry_cleaners",
            DurableGoods => "durable_goods",
            DutyFreeStores => "duty_free_stores",
            EatingPlacesRestaurants => "eating_places_restaurants",
            EducationalServices => "educational_services",
            ElectricRazorStores => "electric_razor_stores",
            ElectricVehicleCharging => "electric_vehicle_charging",
            ElectricalPartsAndEquipment => "electrical_parts_and_equipment",
            ElectricalServices => "electrical_services",
            ElectronicsRepairShops => "electronics_repair_shops",
            ElectronicsStores => "electronics_stores",
            ElementarySecondarySchools => "elementary_secondary_schools",
            EmergencyServicesGcasVisaUseOnly => "emergency_services_gcas_visa_use_only",
            EmploymentTempAgencies => "employment_temp_agencies",
            EquipmentRental => "equipment_rental",
            ExterminatingServices => "exterminating_services",
            FamilyClothingStores => "family_clothing_stores",
            FastFoodRestaurants => "fast_food_restaurants",
            FinancialInstitutions => "financial_institutions",
            FinesGovernmentAdministrativeEntities => "fines_government_administrative_entities",
            FireplaceFireplaceScreensAndAccessoriesStores => {
                "fireplace_fireplace_screens_and_accessories_stores"
            }
            FloorCoveringStores => "floor_covering_stores",
            Florists => "florists",
            FloristsSuppliesNurseryStockAndFlowers => "florists_supplies_nursery_stock_and_flowers",
            FreezerAndLockerMeatProvisioners => "freezer_and_locker_meat_provisioners",
            FuelDealersNonAutomotive => "fuel_dealers_non_automotive",
            FuneralServicesCrematories => "funeral_services_crematories",
            FurnitureHomeFurnishingsAndEquipmentStoresExceptAppliances => {
                "furniture_home_furnishings_and_equipment_stores_except_appliances"
            }
            FurnitureRepairRefinishing => "furniture_repair_refinishing",
            FurriersAndFurShops => "furriers_and_fur_shops",
            GeneralServices => "general_services",
            GiftCardNoveltyAndSouvenirShops => "gift_card_novelty_and_souvenir_shops",
            GlassPaintAndWallpaperStores => "glass_paint_and_wallpaper_stores",
            GlasswareCrystalStores => "glassware_crystal_stores",
            GolfCoursesPublic => "golf_courses_public",
            GovernmentLicensedHorseDogRacingUsRegionOnly => {
                "government_licensed_horse_dog_racing_us_region_only"
            }
            GovernmentLicensedOnlineCasionsOnlineGamblingUsRegionOnly => {
                "government_licensed_online_casions_online_gambling_us_region_only"
            }
            GovernmentOwnedLotteriesNonUsRegion => "government_owned_lotteries_non_us_region",
            GovernmentOwnedLotteriesUsRegionOnly => "government_owned_lotteries_us_region_only",
            GovernmentServices => "government_services",
            GroceryStoresSupermarkets => "grocery_stores_supermarkets",
            HardwareEquipmentAndSupplies => "hardware_equipment_and_supplies",
            HardwareStores => "hardware_stores",
            HealthAndBeautySpas => "health_and_beauty_spas",
            HearingAidsSalesAndSupplies => "hearing_aids_sales_and_supplies",
            HeatingPlumbingAC => "heating_plumbing_a_c",
            HobbyToyAndGameShops => "hobby_toy_and_game_shops",
            HomeSupplyWarehouseStores => "home_supply_warehouse_stores",
            Hospitals => "hospitals",
            HotelsMotelsAndResorts => "hotels_motels_and_resorts",
            HouseholdApplianceStores => "household_appliance_stores",
            IndustrialSupplies => "industrial_supplies",
            InformationRetrievalServices => "information_retrieval_services",
            InsuranceDefault => "insurance_default",
            InsuranceUnderwritingPremiums => "insurance_underwriting_premiums",
            IntraCompanyPurchases => "intra_company_purchases",
            JewelryStoresWatchesClocksAndSilverwareStores => {
                "jewelry_stores_watches_clocks_and_silverware_stores"
            }
            LandscapingServices => "landscaping_services",
            Laundries => "laundries",
            LaundryCleaningServices => "laundry_cleaning_services",
            LegalServicesAttorneys => "legal_services_attorneys",
            LuggageAndLeatherGoodsStores => "luggage_and_leather_goods_stores",
            LumberBuildingMaterialsStores => "lumber_building_materials_stores",
            ManualCashDisburse => "manual_cash_disburse",
            MarinasServiceAndSupplies => "marinas_service_and_supplies",
            Marketplaces => "marketplaces",
            MasonryStoneworkAndPlaster => "masonry_stonework_and_plaster",
            MassageParlors => "massage_parlors",
            MedicalAndDentalLabs => "medical_and_dental_labs",
            MedicalDentalOphthalmicAndHospitalEquipmentAndSupplies => {
                "medical_dental_ophthalmic_and_hospital_equipment_and_supplies"
            }
            MedicalServices => "medical_services",
            MembershipOrganizations => "membership_organizations",
            MensAndBoysClothingAndAccessoriesStores => {
                "mens_and_boys_clothing_and_accessories_stores"
            }
            MensWomensClothingStores => "mens_womens_clothing_stores",
            MetalServiceCenters => "metal_service_centers",
            MiscellaneousApparelAndAccessoryShops => "miscellaneous_apparel_and_accessory_shops",
            MiscellaneousAutoDealers => "miscellaneous_auto_dealers",
            MiscellaneousBusinessServices => "miscellaneous_business_services",
            MiscellaneousFoodStores => "miscellaneous_food_stores",
            MiscellaneousGeneralMerchandise => "miscellaneous_general_merchandise",
            MiscellaneousGeneralServices => "miscellaneous_general_services",
            MiscellaneousHomeFurnishingSpecialtyStores => {
                "miscellaneous_home_furnishing_specialty_stores"
            }
            MiscellaneousPublishingAndPrinting => "miscellaneous_publishing_and_printing",
            MiscellaneousRecreationServices => "miscellaneous_recreation_services",
            MiscellaneousRepairShops => "miscellaneous_repair_shops",
            MiscellaneousSpecialtyRetail => "miscellaneous_specialty_retail",
            MobileHomeDealers => "mobile_home_dealers",
            MotionPictureTheaters => "motion_picture_theaters",
            MotorFreightCarriersAndTrucking => "motor_freight_carriers_and_trucking",
            MotorHomesDealers => "motor_homes_dealers",
            MotorVehicleSuppliesAndNewParts => "motor_vehicle_supplies_and_new_parts",
            MotorcycleShopsAndDealers => "motorcycle_shops_and_dealers",
            MotorcycleShopsDealers => "motorcycle_shops_dealers",
            MusicStoresMusicalInstrumentsPianosAndSheetMusic => {
                "music_stores_musical_instruments_pianos_and_sheet_music"
            }
            NewsDealersAndNewsstands => "news_dealers_and_newsstands",
            NonFiMoneyOrders => "non_fi_money_orders",
            NonFiStoredValueCardPurchaseLoad => "non_fi_stored_value_card_purchase_load",
            NondurableGoods => "nondurable_goods",
            NurseriesLawnAndGardenSupplyStores => "nurseries_lawn_and_garden_supply_stores",
            NursingPersonalCare => "nursing_personal_care",
            OfficeAndCommercialFurniture => "office_and_commercial_furniture",
            OpticiansEyeglasses => "opticians_eyeglasses",
            OptometristsOphthalmologist => "optometrists_ophthalmologist",
            OrthopedicGoodsProstheticDevices => "orthopedic_goods_prosthetic_devices",
            Osteopaths => "osteopaths",
            PackageStoresBeerWineAndLiquor => "package_stores_beer_wine_and_liquor",
            PaintsVarnishesAndSupplies => "paints_varnishes_and_supplies",
            ParkingLotsGarages => "parking_lots_garages",
            PassengerRailways => "passenger_railways",
            PawnShops => "pawn_shops",
            PetShopsPetFoodAndSupplies => "pet_shops_pet_food_and_supplies",
            PetroleumAndPetroleumProducts => "petroleum_and_petroleum_products",
            PhotoDeveloping => "photo_developing",
            PhotographicPhotocopyMicrofilmEquipmentAndSupplies => {
                "photographic_photocopy_microfilm_equipment_and_supplies"
            }
            PhotographicStudios => "photographic_studios",
            PictureVideoProduction => "picture_video_production",
            PieceGoodsNotionsAndOtherDryGoods => "piece_goods_notions_and_other_dry_goods",
            PlumbingHeatingEquipmentAndSupplies => "plumbing_heating_equipment_and_supplies",
            PoliticalOrganizations => "political_organizations",
            PostalServicesGovernmentOnly => "postal_services_government_only",
            PreciousStonesAndMetalsWatchesAndJewelry => {
                "precious_stones_and_metals_watches_and_jewelry"
            }
            ProfessionalServices => "professional_services",
            PublicWarehousingAndStorage => "public_warehousing_and_storage",
            QuickCopyReproAndBlueprint => "quick_copy_repro_and_blueprint",
            Railroads => "railroads",
            RealEstateAgentsAndManagersRentals => "real_estate_agents_and_managers_rentals",
            RecordStores => "record_stores",
            RecreationalVehicleRentals => "recreational_vehicle_rentals",
            ReligiousGoodsStores => "religious_goods_stores",
            ReligiousOrganizations => "religious_organizations",
            RoofingSidingSheetMetal => "roofing_siding_sheet_metal",
            SecretarialSupportServices => "secretarial_support_services",
            SecurityBrokersDealers => "security_brokers_dealers",
            ServiceStations => "service_stations",
            SewingNeedleworkFabricAndPieceGoodsStores => {
                "sewing_needlework_fabric_and_piece_goods_stores"
            }
            ShoeRepairHatCleaning => "shoe_repair_hat_cleaning",
            ShoeStores => "shoe_stores",
            SmallApplianceRepair => "small_appliance_repair",
            SnowmobileDealers => "snowmobile_dealers",
            SpecialTradeServices => "special_trade_services",
            SpecialtyCleaning => "specialty_cleaning",
            SportingGoodsStores => "sporting_goods_stores",
            SportingRecreationCamps => "sporting_recreation_camps",
            SportsAndRidingApparelStores => "sports_and_riding_apparel_stores",
            SportsClubsFields => "sports_clubs_fields",
            StampAndCoinStores => "stamp_and_coin_stores",
            StationaryOfficeSuppliesPrintingAndWritingPaper => {
                "stationary_office_supplies_printing_and_writing_paper"
            }
            StationeryStoresOfficeAndSchoolSupplyStores => {
                "stationery_stores_office_and_school_supply_stores"
            }
            SwimmingPoolsSales => "swimming_pools_sales",
            TUiTravelGermany => "t_ui_travel_germany",
            TailorsAlterations => "tailors_alterations",
            TaxPaymentsGovernmentAgencies => "tax_payments_government_agencies",
            TaxPreparationServices => "tax_preparation_services",
            TaxicabsLimousines => "taxicabs_limousines",
            TelecommunicationEquipmentAndTelephoneSales => {
                "telecommunication_equipment_and_telephone_sales"
            }
            TelecommunicationServices => "telecommunication_services",
            TelegraphServices => "telegraph_services",
            TentAndAwningShops => "tent_and_awning_shops",
            TestingLaboratories => "testing_laboratories",
            TheatricalTicketAgencies => "theatrical_ticket_agencies",
            Timeshares => "timeshares",
            TireRetreadingAndRepair => "tire_retreading_and_repair",
            TollsBridgeFees => "tolls_bridge_fees",
            TouristAttractionsAndExhibits => "tourist_attractions_and_exhibits",
            TowingServices => "towing_services",
            TrailerParksCampgrounds => "trailer_parks_campgrounds",
            TransportationServices => "transportation_services",
            TravelAgenciesTourOperators => "travel_agencies_tour_operators",
            TruckStopIteration => "truck_stop_iteration",
            TruckUtilityTrailerRentals => "truck_utility_trailer_rentals",
            TypesettingPlateMakingAndRelatedServices => {
                "typesetting_plate_making_and_related_services"
            }
            TypewriterStores => "typewriter_stores",
            USFederalGovernmentAgenciesOrDepartments => {
                "u_s_federal_government_agencies_or_departments"
            }
            UniformsCommercialClothing => "uniforms_commercial_clothing",
            UsedMerchandiseAndSecondhandStores => "used_merchandise_and_secondhand_stores",
            Utilities => "utilities",
            VarietyStores => "variety_stores",
            VeterinaryServices => "veterinary_services",
            VideoAmusementGameSupplies => "video_amusement_game_supplies",
            VideoGameArcades => "video_game_arcades",
            VideoTapeRentalStores => "video_tape_rental_stores",
            VocationalTradeSchools => "vocational_trade_schools",
            WatchJewelryRepair => "watch_jewelry_repair",
            WeldingRepair => "welding_repair",
            WholesaleClubs => "wholesale_clubs",
            WigAndToupeeStores => "wig_and_toupee_stores",
            WiresMoneyOrders => "wires_money_orders",
            WomensAccessoryAndSpecialtyShops => "womens_accessory_and_specialty_shops",
            WomensReadyToWearStores => "womens_ready_to_wear_stores",
            WreckingAndSalvageYards => "wrecking_and_salvage_yards",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationMerchantDataCategory {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationMerchantDataCategory::*;
        match s {
            "ac_refrigeration_repair" => Ok(AcRefrigerationRepair),
            "accounting_bookkeeping_services" => Ok(AccountingBookkeepingServices),
            "advertising_services" => Ok(AdvertisingServices),
            "agricultural_cooperative" => Ok(AgriculturalCooperative),
            "airlines_air_carriers" => Ok(AirlinesAirCarriers),
            "airports_flying_fields" => Ok(AirportsFlyingFields),
            "ambulance_services" => Ok(AmbulanceServices),
            "amusement_parks_carnivals" => Ok(AmusementParksCarnivals),
            "antique_reproductions" => Ok(AntiqueReproductions),
            "antique_shops" => Ok(AntiqueShops),
            "aquariums" => Ok(Aquariums),
            "architectural_surveying_services" => Ok(ArchitecturalSurveyingServices),
            "art_dealers_and_galleries" => Ok(ArtDealersAndGalleries),
            "artists_supply_and_craft_shops" => Ok(ArtistsSupplyAndCraftShops),
            "auto_and_home_supply_stores" => Ok(AutoAndHomeSupplyStores),
            "auto_body_repair_shops" => Ok(AutoBodyRepairShops),
            "auto_paint_shops" => Ok(AutoPaintShops),
            "auto_service_shops" => Ok(AutoServiceShops),
            "automated_cash_disburse" => Ok(AutomatedCashDisburse),
            "automated_fuel_dispensers" => Ok(AutomatedFuelDispensers),
            "automobile_associations" => Ok(AutomobileAssociations),
            "automotive_parts_and_accessories_stores" => Ok(AutomotivePartsAndAccessoriesStores),
            "automotive_tire_stores" => Ok(AutomotiveTireStores),
            "bail_and_bond_payments" => Ok(BailAndBondPayments),
            "bakeries" => Ok(Bakeries),
            "bands_orchestras" => Ok(BandsOrchestras),
            "barber_and_beauty_shops" => Ok(BarberAndBeautyShops),
            "betting_casino_gambling" => Ok(BettingCasinoGambling),
            "bicycle_shops" => Ok(BicycleShops),
            "billiard_pool_establishments" => Ok(BilliardPoolEstablishments),
            "boat_dealers" => Ok(BoatDealers),
            "boat_rentals_and_leases" => Ok(BoatRentalsAndLeases),
            "book_stores" => Ok(BookStores),
            "books_periodicals_and_newspapers" => Ok(BooksPeriodicalsAndNewspapers),
            "bowling_alleys" => Ok(BowlingAlleys),
            "bus_lines" => Ok(BusLines),
            "business_secretarial_schools" => Ok(BusinessSecretarialSchools),
            "buying_shopping_services" => Ok(BuyingShoppingServices),
            "cable_satellite_and_other_pay_television_and_radio" => {
                Ok(CableSatelliteAndOtherPayTelevisionAndRadio)
            }
            "camera_and_photographic_supply_stores" => Ok(CameraAndPhotographicSupplyStores),
            "candy_nut_and_confectionery_stores" => Ok(CandyNutAndConfectioneryStores),
            "car_and_truck_dealers_new_used" => Ok(CarAndTruckDealersNewUsed),
            "car_and_truck_dealers_used_only" => Ok(CarAndTruckDealersUsedOnly),
            "car_rental_agencies" => Ok(CarRentalAgencies),
            "car_washes" => Ok(CarWashes),
            "carpentry_services" => Ok(CarpentryServices),
            "carpet_upholstery_cleaning" => Ok(CarpetUpholsteryCleaning),
            "caterers" => Ok(Caterers),
            "charitable_and_social_service_organizations_fundraising" => {
                Ok(CharitableAndSocialServiceOrganizationsFundraising)
            }
            "chemicals_and_allied_products" => Ok(ChemicalsAndAlliedProducts),
            "child_care_services" => Ok(ChildCareServices),
            "childrens_and_infants_wear_stores" => Ok(ChildrensAndInfantsWearStores),
            "chiropodists_podiatrists" => Ok(ChiropodistsPodiatrists),
            "chiropractors" => Ok(Chiropractors),
            "cigar_stores_and_stands" => Ok(CigarStoresAndStands),
            "civic_social_fraternal_associations" => Ok(CivicSocialFraternalAssociations),
            "cleaning_and_maintenance" => Ok(CleaningAndMaintenance),
            "clothing_rental" => Ok(ClothingRental),
            "colleges_universities" => Ok(CollegesUniversities),
            "commercial_equipment" => Ok(CommercialEquipment),
            "commercial_footwear" => Ok(CommercialFootwear),
            "commercial_photography_art_and_graphics" => Ok(CommercialPhotographyArtAndGraphics),
            "commuter_transport_and_ferries" => Ok(CommuterTransportAndFerries),
            "computer_network_services" => Ok(ComputerNetworkServices),
            "computer_programming" => Ok(ComputerProgramming),
            "computer_repair" => Ok(ComputerRepair),
            "computer_software_stores" => Ok(ComputerSoftwareStores),
            "computers_peripherals_and_software" => Ok(ComputersPeripheralsAndSoftware),
            "concrete_work_services" => Ok(ConcreteWorkServices),
            "construction_materials" => Ok(ConstructionMaterials),
            "consulting_public_relations" => Ok(ConsultingPublicRelations),
            "correspondence_schools" => Ok(CorrespondenceSchools),
            "cosmetic_stores" => Ok(CosmeticStores),
            "counseling_services" => Ok(CounselingServices),
            "country_clubs" => Ok(CountryClubs),
            "courier_services" => Ok(CourierServices),
            "court_costs" => Ok(CourtCosts),
            "credit_reporting_agencies" => Ok(CreditReportingAgencies),
            "cruise_lines" => Ok(CruiseLines),
            "dairy_products_stores" => Ok(DairyProductsStores),
            "dance_hall_studios_schools" => Ok(DanceHallStudiosSchools),
            "dating_escort_services" => Ok(DatingEscortServices),
            "dentists_orthodontists" => Ok(DentistsOrthodontists),
            "department_stores" => Ok(DepartmentStores),
            "detective_agencies" => Ok(DetectiveAgencies),
            "digital_goods_applications" => Ok(DigitalGoodsApplications),
            "digital_goods_games" => Ok(DigitalGoodsGames),
            "digital_goods_large_volume" => Ok(DigitalGoodsLargeVolume),
            "digital_goods_media" => Ok(DigitalGoodsMedia),
            "direct_marketing_catalog_merchant" => Ok(DirectMarketingCatalogMerchant),
            "direct_marketing_combination_catalog_and_retail_merchant" => {
                Ok(DirectMarketingCombinationCatalogAndRetailMerchant)
            }
            "direct_marketing_inbound_telemarketing" => Ok(DirectMarketingInboundTelemarketing),
            "direct_marketing_insurance_services" => Ok(DirectMarketingInsuranceServices),
            "direct_marketing_other" => Ok(DirectMarketingOther),
            "direct_marketing_outbound_telemarketing" => Ok(DirectMarketingOutboundTelemarketing),
            "direct_marketing_subscription" => Ok(DirectMarketingSubscription),
            "direct_marketing_travel" => Ok(DirectMarketingTravel),
            "discount_stores" => Ok(DiscountStores),
            "doctors" => Ok(Doctors),
            "door_to_door_sales" => Ok(DoorToDoorSales),
            "drapery_window_covering_and_upholstery_stores" => {
                Ok(DraperyWindowCoveringAndUpholsteryStores)
            }
            "drinking_places" => Ok(DrinkingPlaces),
            "drug_stores_and_pharmacies" => Ok(DrugStoresAndPharmacies),
            "drugs_drug_proprietaries_and_druggist_sundries" => {
                Ok(DrugsDrugProprietariesAndDruggistSundries)
            }
            "dry_cleaners" => Ok(DryCleaners),
            "durable_goods" => Ok(DurableGoods),
            "duty_free_stores" => Ok(DutyFreeStores),
            "eating_places_restaurants" => Ok(EatingPlacesRestaurants),
            "educational_services" => Ok(EducationalServices),
            "electric_razor_stores" => Ok(ElectricRazorStores),
            "electric_vehicle_charging" => Ok(ElectricVehicleCharging),
            "electrical_parts_and_equipment" => Ok(ElectricalPartsAndEquipment),
            "electrical_services" => Ok(ElectricalServices),
            "electronics_repair_shops" => Ok(ElectronicsRepairShops),
            "electronics_stores" => Ok(ElectronicsStores),
            "elementary_secondary_schools" => Ok(ElementarySecondarySchools),
            "emergency_services_gcas_visa_use_only" => Ok(EmergencyServicesGcasVisaUseOnly),
            "employment_temp_agencies" => Ok(EmploymentTempAgencies),
            "equipment_rental" => Ok(EquipmentRental),
            "exterminating_services" => Ok(ExterminatingServices),
            "family_clothing_stores" => Ok(FamilyClothingStores),
            "fast_food_restaurants" => Ok(FastFoodRestaurants),
            "financial_institutions" => Ok(FinancialInstitutions),
            "fines_government_administrative_entities" => Ok(FinesGovernmentAdministrativeEntities),
            "fireplace_fireplace_screens_and_accessories_stores" => {
                Ok(FireplaceFireplaceScreensAndAccessoriesStores)
            }
            "floor_covering_stores" => Ok(FloorCoveringStores),
            "florists" => Ok(Florists),
            "florists_supplies_nursery_stock_and_flowers" => {
                Ok(FloristsSuppliesNurseryStockAndFlowers)
            }
            "freezer_and_locker_meat_provisioners" => Ok(FreezerAndLockerMeatProvisioners),
            "fuel_dealers_non_automotive" => Ok(FuelDealersNonAutomotive),
            "funeral_services_crematories" => Ok(FuneralServicesCrematories),
            "furniture_home_furnishings_and_equipment_stores_except_appliances" => {
                Ok(FurnitureHomeFurnishingsAndEquipmentStoresExceptAppliances)
            }
            "furniture_repair_refinishing" => Ok(FurnitureRepairRefinishing),
            "furriers_and_fur_shops" => Ok(FurriersAndFurShops),
            "general_services" => Ok(GeneralServices),
            "gift_card_novelty_and_souvenir_shops" => Ok(GiftCardNoveltyAndSouvenirShops),
            "glass_paint_and_wallpaper_stores" => Ok(GlassPaintAndWallpaperStores),
            "glassware_crystal_stores" => Ok(GlasswareCrystalStores),
            "golf_courses_public" => Ok(GolfCoursesPublic),
            "government_licensed_horse_dog_racing_us_region_only" => {
                Ok(GovernmentLicensedHorseDogRacingUsRegionOnly)
            }
            "government_licensed_online_casions_online_gambling_us_region_only" => {
                Ok(GovernmentLicensedOnlineCasionsOnlineGamblingUsRegionOnly)
            }
            "government_owned_lotteries_non_us_region" => Ok(GovernmentOwnedLotteriesNonUsRegion),
            "government_owned_lotteries_us_region_only" => Ok(GovernmentOwnedLotteriesUsRegionOnly),
            "government_services" => Ok(GovernmentServices),
            "grocery_stores_supermarkets" => Ok(GroceryStoresSupermarkets),
            "hardware_equipment_and_supplies" => Ok(HardwareEquipmentAndSupplies),
            "hardware_stores" => Ok(HardwareStores),
            "health_and_beauty_spas" => Ok(HealthAndBeautySpas),
            "hearing_aids_sales_and_supplies" => Ok(HearingAidsSalesAndSupplies),
            "heating_plumbing_a_c" => Ok(HeatingPlumbingAC),
            "hobby_toy_and_game_shops" => Ok(HobbyToyAndGameShops),
            "home_supply_warehouse_stores" => Ok(HomeSupplyWarehouseStores),
            "hospitals" => Ok(Hospitals),
            "hotels_motels_and_resorts" => Ok(HotelsMotelsAndResorts),
            "household_appliance_stores" => Ok(HouseholdApplianceStores),
            "industrial_supplies" => Ok(IndustrialSupplies),
            "information_retrieval_services" => Ok(InformationRetrievalServices),
            "insurance_default" => Ok(InsuranceDefault),
            "insurance_underwriting_premiums" => Ok(InsuranceUnderwritingPremiums),
            "intra_company_purchases" => Ok(IntraCompanyPurchases),
            "jewelry_stores_watches_clocks_and_silverware_stores" => {
                Ok(JewelryStoresWatchesClocksAndSilverwareStores)
            }
            "landscaping_services" => Ok(LandscapingServices),
            "laundries" => Ok(Laundries),
            "laundry_cleaning_services" => Ok(LaundryCleaningServices),
            "legal_services_attorneys" => Ok(LegalServicesAttorneys),
            "luggage_and_leather_goods_stores" => Ok(LuggageAndLeatherGoodsStores),
            "lumber_building_materials_stores" => Ok(LumberBuildingMaterialsStores),
            "manual_cash_disburse" => Ok(ManualCashDisburse),
            "marinas_service_and_supplies" => Ok(MarinasServiceAndSupplies),
            "marketplaces" => Ok(Marketplaces),
            "masonry_stonework_and_plaster" => Ok(MasonryStoneworkAndPlaster),
            "massage_parlors" => Ok(MassageParlors),
            "medical_and_dental_labs" => Ok(MedicalAndDentalLabs),
            "medical_dental_ophthalmic_and_hospital_equipment_and_supplies" => {
                Ok(MedicalDentalOphthalmicAndHospitalEquipmentAndSupplies)
            }
            "medical_services" => Ok(MedicalServices),
            "membership_organizations" => Ok(MembershipOrganizations),
            "mens_and_boys_clothing_and_accessories_stores" => {
                Ok(MensAndBoysClothingAndAccessoriesStores)
            }
            "mens_womens_clothing_stores" => Ok(MensWomensClothingStores),
            "metal_service_centers" => Ok(MetalServiceCenters),
            "miscellaneous_apparel_and_accessory_shops" => {
                Ok(MiscellaneousApparelAndAccessoryShops)
            }
            "miscellaneous_auto_dealers" => Ok(MiscellaneousAutoDealers),
            "miscellaneous_business_services" => Ok(MiscellaneousBusinessServices),
            "miscellaneous_food_stores" => Ok(MiscellaneousFoodStores),
            "miscellaneous_general_merchandise" => Ok(MiscellaneousGeneralMerchandise),
            "miscellaneous_general_services" => Ok(MiscellaneousGeneralServices),
            "miscellaneous_home_furnishing_specialty_stores" => {
                Ok(MiscellaneousHomeFurnishingSpecialtyStores)
            }
            "miscellaneous_publishing_and_printing" => Ok(MiscellaneousPublishingAndPrinting),
            "miscellaneous_recreation_services" => Ok(MiscellaneousRecreationServices),
            "miscellaneous_repair_shops" => Ok(MiscellaneousRepairShops),
            "miscellaneous_specialty_retail" => Ok(MiscellaneousSpecialtyRetail),
            "mobile_home_dealers" => Ok(MobileHomeDealers),
            "motion_picture_theaters" => Ok(MotionPictureTheaters),
            "motor_freight_carriers_and_trucking" => Ok(MotorFreightCarriersAndTrucking),
            "motor_homes_dealers" => Ok(MotorHomesDealers),
            "motor_vehicle_supplies_and_new_parts" => Ok(MotorVehicleSuppliesAndNewParts),
            "motorcycle_shops_and_dealers" => Ok(MotorcycleShopsAndDealers),
            "motorcycle_shops_dealers" => Ok(MotorcycleShopsDealers),
            "music_stores_musical_instruments_pianos_and_sheet_music" => {
                Ok(MusicStoresMusicalInstrumentsPianosAndSheetMusic)
            }
            "news_dealers_and_newsstands" => Ok(NewsDealersAndNewsstands),
            "non_fi_money_orders" => Ok(NonFiMoneyOrders),
            "non_fi_stored_value_card_purchase_load" => Ok(NonFiStoredValueCardPurchaseLoad),
            "nondurable_goods" => Ok(NondurableGoods),
            "nurseries_lawn_and_garden_supply_stores" => Ok(NurseriesLawnAndGardenSupplyStores),
            "nursing_personal_care" => Ok(NursingPersonalCare),
            "office_and_commercial_furniture" => Ok(OfficeAndCommercialFurniture),
            "opticians_eyeglasses" => Ok(OpticiansEyeglasses),
            "optometrists_ophthalmologist" => Ok(OptometristsOphthalmologist),
            "orthopedic_goods_prosthetic_devices" => Ok(OrthopedicGoodsProstheticDevices),
            "osteopaths" => Ok(Osteopaths),
            "package_stores_beer_wine_and_liquor" => Ok(PackageStoresBeerWineAndLiquor),
            "paints_varnishes_and_supplies" => Ok(PaintsVarnishesAndSupplies),
            "parking_lots_garages" => Ok(ParkingLotsGarages),
            "passenger_railways" => Ok(PassengerRailways),
            "pawn_shops" => Ok(PawnShops),
            "pet_shops_pet_food_and_supplies" => Ok(PetShopsPetFoodAndSupplies),
            "petroleum_and_petroleum_products" => Ok(PetroleumAndPetroleumProducts),
            "photo_developing" => Ok(PhotoDeveloping),
            "photographic_photocopy_microfilm_equipment_and_supplies" => {
                Ok(PhotographicPhotocopyMicrofilmEquipmentAndSupplies)
            }
            "photographic_studios" => Ok(PhotographicStudios),
            "picture_video_production" => Ok(PictureVideoProduction),
            "piece_goods_notions_and_other_dry_goods" => Ok(PieceGoodsNotionsAndOtherDryGoods),
            "plumbing_heating_equipment_and_supplies" => Ok(PlumbingHeatingEquipmentAndSupplies),
            "political_organizations" => Ok(PoliticalOrganizations),
            "postal_services_government_only" => Ok(PostalServicesGovernmentOnly),
            "precious_stones_and_metals_watches_and_jewelry" => {
                Ok(PreciousStonesAndMetalsWatchesAndJewelry)
            }
            "professional_services" => Ok(ProfessionalServices),
            "public_warehousing_and_storage" => Ok(PublicWarehousingAndStorage),
            "quick_copy_repro_and_blueprint" => Ok(QuickCopyReproAndBlueprint),
            "railroads" => Ok(Railroads),
            "real_estate_agents_and_managers_rentals" => Ok(RealEstateAgentsAndManagersRentals),
            "record_stores" => Ok(RecordStores),
            "recreational_vehicle_rentals" => Ok(RecreationalVehicleRentals),
            "religious_goods_stores" => Ok(ReligiousGoodsStores),
            "religious_organizations" => Ok(ReligiousOrganizations),
            "roofing_siding_sheet_metal" => Ok(RoofingSidingSheetMetal),
            "secretarial_support_services" => Ok(SecretarialSupportServices),
            "security_brokers_dealers" => Ok(SecurityBrokersDealers),
            "service_stations" => Ok(ServiceStations),
            "sewing_needlework_fabric_and_piece_goods_stores" => {
                Ok(SewingNeedleworkFabricAndPieceGoodsStores)
            }
            "shoe_repair_hat_cleaning" => Ok(ShoeRepairHatCleaning),
            "shoe_stores" => Ok(ShoeStores),
            "small_appliance_repair" => Ok(SmallApplianceRepair),
            "snowmobile_dealers" => Ok(SnowmobileDealers),
            "special_trade_services" => Ok(SpecialTradeServices),
            "specialty_cleaning" => Ok(SpecialtyCleaning),
            "sporting_goods_stores" => Ok(SportingGoodsStores),
            "sporting_recreation_camps" => Ok(SportingRecreationCamps),
            "sports_and_riding_apparel_stores" => Ok(SportsAndRidingApparelStores),
            "sports_clubs_fields" => Ok(SportsClubsFields),
            "stamp_and_coin_stores" => Ok(StampAndCoinStores),
            "stationary_office_supplies_printing_and_writing_paper" => {
                Ok(StationaryOfficeSuppliesPrintingAndWritingPaper)
            }
            "stationery_stores_office_and_school_supply_stores" => {
                Ok(StationeryStoresOfficeAndSchoolSupplyStores)
            }
            "swimming_pools_sales" => Ok(SwimmingPoolsSales),
            "t_ui_travel_germany" => Ok(TUiTravelGermany),
            "tailors_alterations" => Ok(TailorsAlterations),
            "tax_payments_government_agencies" => Ok(TaxPaymentsGovernmentAgencies),
            "tax_preparation_services" => Ok(TaxPreparationServices),
            "taxicabs_limousines" => Ok(TaxicabsLimousines),
            "telecommunication_equipment_and_telephone_sales" => {
                Ok(TelecommunicationEquipmentAndTelephoneSales)
            }
            "telecommunication_services" => Ok(TelecommunicationServices),
            "telegraph_services" => Ok(TelegraphServices),
            "tent_and_awning_shops" => Ok(TentAndAwningShops),
            "testing_laboratories" => Ok(TestingLaboratories),
            "theatrical_ticket_agencies" => Ok(TheatricalTicketAgencies),
            "timeshares" => Ok(Timeshares),
            "tire_retreading_and_repair" => Ok(TireRetreadingAndRepair),
            "tolls_bridge_fees" => Ok(TollsBridgeFees),
            "tourist_attractions_and_exhibits" => Ok(TouristAttractionsAndExhibits),
            "towing_services" => Ok(TowingServices),
            "trailer_parks_campgrounds" => Ok(TrailerParksCampgrounds),
            "transportation_services" => Ok(TransportationServices),
            "travel_agencies_tour_operators" => Ok(TravelAgenciesTourOperators),
            "truck_stop_iteration" => Ok(TruckStopIteration),
            "truck_utility_trailer_rentals" => Ok(TruckUtilityTrailerRentals),
            "typesetting_plate_making_and_related_services" => {
                Ok(TypesettingPlateMakingAndRelatedServices)
            }
            "typewriter_stores" => Ok(TypewriterStores),
            "u_s_federal_government_agencies_or_departments" => {
                Ok(USFederalGovernmentAgenciesOrDepartments)
            }
            "uniforms_commercial_clothing" => Ok(UniformsCommercialClothing),
            "used_merchandise_and_secondhand_stores" => Ok(UsedMerchandiseAndSecondhandStores),
            "utilities" => Ok(Utilities),
            "variety_stores" => Ok(VarietyStores),
            "veterinary_services" => Ok(VeterinaryServices),
            "video_amusement_game_supplies" => Ok(VideoAmusementGameSupplies),
            "video_game_arcades" => Ok(VideoGameArcades),
            "video_tape_rental_stores" => Ok(VideoTapeRentalStores),
            "vocational_trade_schools" => Ok(VocationalTradeSchools),
            "watch_jewelry_repair" => Ok(WatchJewelryRepair),
            "welding_repair" => Ok(WeldingRepair),
            "wholesale_clubs" => Ok(WholesaleClubs),
            "wig_and_toupee_stores" => Ok(WigAndToupeeStores),
            "wires_money_orders" => Ok(WiresMoneyOrders),
            "womens_accessory_and_specialty_shops" => Ok(WomensAccessoryAndSpecialtyShops),
            "womens_ready_to_wear_stores" => Ok(WomensReadyToWearStores),
            "wrecking_and_salvage_yards" => Ok(WreckingAndSalvageYards),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationMerchantDataCategory"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationMerchantDataCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationMerchantDataCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationMerchantDataCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationMerchantDataCategory))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationMerchantDataCategory {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationMerchantDataCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Details about the authorization, such as identifiers, set by the card network.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationNetworkData {
    /// Identifier assigned to the acquirer by the card network.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquiring_institution_id: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationNetworkData {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationNetworkData").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationNetworkData {
    pub fn new() -> Self {
        Self { acquiring_institution_id: None }
    }
}
impl Default for CreateIssuingAuthorizationNetworkData {
    fn default() -> Self {
        Self::new()
    }
}
/// Stripe’s assessment of the fraud risk for this authorization.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationRiskAssessment {
    /// Stripe's assessment of this authorization's likelihood of being card testing activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_testing_risk: Option<CreateIssuingAuthorizationRiskAssessmentCardTestingRisk>,
    /// Stripe’s assessment of this authorization’s likelihood to be fraudulent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fraud_risk: Option<CreateIssuingAuthorizationRiskAssessmentFraudRisk>,
    /// The dispute risk of the merchant (the seller on a purchase) on an authorization based on all Stripe Issuing activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_dispute_risk: Option<CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRisk>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessment {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationRiskAssessment").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationRiskAssessment {
    pub fn new() -> Self {
        Self { card_testing_risk: None, fraud_risk: None, merchant_dispute_risk: None }
    }
}
impl Default for CreateIssuingAuthorizationRiskAssessment {
    fn default() -> Self {
        Self::new()
    }
}
/// Stripe's assessment of this authorization's likelihood of being card testing activity.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationRiskAssessmentCardTestingRisk {
    /// The % of declines due to a card number not existing in the past hour, taking place at the same merchant.
    /// Higher rates correspond to a greater probability of card testing activity, meaning bad actors may be attempting different card number combinations to guess a correct one.
    /// Takes on values between 0 and 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_account_number_decline_rate_past_hour: Option<i64>,
    /// The % of declines due to incorrect verification data (like CVV or expiry) in the past hour, taking place at the same merchant.
    /// Higher rates correspond to a greater probability of bad actors attempting to utilize valid card credentials at merchants with verification requirements.
    /// Takes on values between 0 and 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_credentials_decline_rate_past_hour: Option<i64>,
    /// The likelihood that this authorization is associated with card testing activity.
    /// This is assessed by evaluating decline activity over the last hour.
    pub level: CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentCardTestingRisk {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationRiskAssessmentCardTestingRisk")
            .finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationRiskAssessmentCardTestingRisk {
    pub fn new(
        level: impl Into<CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel>,
    ) -> Self {
        Self {
            invalid_account_number_decline_rate_past_hour: None,
            invalid_credentials_decline_rate_past_hour: None,
            level: level.into(),
        }
    }
}
/// The likelihood that this authorization is associated with card testing activity.
/// This is assessed by evaluating decline activity over the last hour.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel {
    Elevated,
    Highest,
    Low,
    Normal,
    NotAssessed,
    Unknown,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    /// This variant is prefixed with an underscore to avoid conflicts with Stripe's 'Unknown' variant.
    _Unknown(String),
}
impl CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel::*;
        match self {
            Elevated => "elevated",
            Highest => "highest",
            Low => "low",
            Normal => "normal",
            NotAssessed => "not_assessed",
            Unknown => "unknown",
            _Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel::*;
        match s {
            "elevated" => Ok(Elevated),
            "highest" => Ok(Highest),
            "low" => Ok(Low),
            "normal" => Ok(Normal),
            "not_assessed" => Ok(NotAssessed),
            "unknown" => Ok(Unknown),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel"
                );
                Ok(_Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationRiskAssessmentCardTestingRiskLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Stripe’s assessment of this authorization’s likelihood to be fraudulent.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationRiskAssessmentFraudRisk {
    /// Stripe’s assessment of the likelihood of fraud on an authorization.
    pub level: CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel,
    /// Stripe’s numerical model score assessing the likelihood of fraudulent activity.
    /// A higher score means a higher likelihood of fraudulent activity, and anything above 25 is considered high risk.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentFraudRisk {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationRiskAssessmentFraudRisk").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationRiskAssessmentFraudRisk {
    pub fn new(level: impl Into<CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel>) -> Self {
        Self { level: level.into(), score: None }
    }
}
/// Stripe’s assessment of the likelihood of fraud on an authorization.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel {
    Elevated,
    Highest,
    Low,
    Normal,
    NotAssessed,
    Unknown,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    /// This variant is prefixed with an underscore to avoid conflicts with Stripe's 'Unknown' variant.
    _Unknown(String),
}
impl CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel::*;
        match self {
            Elevated => "elevated",
            Highest => "highest",
            Low => "low",
            Normal => "normal",
            NotAssessed => "not_assessed",
            Unknown => "unknown",
            _Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel::*;
        match s {
            "elevated" => Ok(Elevated),
            "highest" => Ok(Highest),
            "low" => Ok(Low),
            "normal" => Ok(Normal),
            "not_assessed" => Ok(NotAssessed),
            "unknown" => Ok(Unknown),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel"
                );
                Ok(_Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationRiskAssessmentFraudRiskLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The dispute risk of the merchant (the seller on a purchase) on an authorization based on all Stripe Issuing activity.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRisk {
    /// The dispute rate observed across all Stripe Issuing authorizations for this merchant.
    /// For example, a value of 50 means 50% of authorizations from this merchant on Stripe Issuing have resulted in a dispute.
    /// Higher values mean a higher likelihood the authorization is disputed.
    /// Takes on values between 0 and 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute_rate: Option<i64>,
    /// The likelihood that authorizations from this merchant will result in a dispute based on their history on Stripe Issuing.
    pub level: CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRisk {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRisk")
            .finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRisk {
    pub fn new(
        level: impl Into<CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel>,
    ) -> Self {
        Self { dispute_rate: None, level: level.into() }
    }
}
/// The likelihood that authorizations from this merchant will result in a dispute based on their history on Stripe Issuing.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel {
    Elevated,
    Highest,
    Low,
    Normal,
    NotAssessed,
    Unknown,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    /// This variant is prefixed with an underscore to avoid conflicts with Stripe's 'Unknown' variant.
    _Unknown(String),
}
impl CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel::*;
        match self {
            Elevated => "elevated",
            Highest => "highest",
            Low => "low",
            Normal => "normal",
            NotAssessed => "not_assessed",
            Unknown => "unknown",
            _Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel::*;
        match s {
            "elevated" => Ok(Elevated),
            "highest" => Ok(Highest),
            "low" => Ok(Low),
            "normal" => Ok(Normal),
            "not_assessed" => Ok(NotAssessed),
            "unknown" => Ok(Unknown),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel"
                );
                Ok(_Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de>
    for CreateIssuingAuthorizationRiskAssessmentMerchantDisputeRiskLevel
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Verifications that Stripe performed on information that the cardholder provided to the merchant.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationVerificationData {
    /// Whether the cardholder provided an address first line and if it matched the cardholder’s `billing.address.line1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line1_check: Option<CreateIssuingAuthorizationVerificationDataAddressLine1Check>,
    /// Whether the cardholder provided a postal code and if it matched the cardholder’s `billing.address.postal_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_postal_code_check:
        Option<CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck>,
    /// The exemption applied to this authorization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication_exemption:
        Option<CreateIssuingAuthorizationVerificationDataAuthenticationExemption>,
    /// Whether the cardholder provided a CVC and if it matched Stripe’s record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cvc_check: Option<CreateIssuingAuthorizationVerificationDataCvcCheck>,
    /// Whether the cardholder provided an expiry date and if it matched Stripe’s record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_check: Option<CreateIssuingAuthorizationVerificationDataExpiryCheck>,
    /// 3D Secure details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub three_d_secure: Option<CreateIssuingAuthorizationVerificationDataThreeDSecure>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationData {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationVerificationData").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationVerificationData {
    pub fn new() -> Self {
        Self {
            address_line1_check: None,
            address_postal_code_check: None,
            authentication_exemption: None,
            cvc_check: None,
            expiry_check: None,
            three_d_secure: None,
        }
    }
}
impl Default for CreateIssuingAuthorizationVerificationData {
    fn default() -> Self {
        Self::new()
    }
}
/// Whether the cardholder provided an address first line and if it matched the cardholder’s `billing.address.line1`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationVerificationDataAddressLine1Check {
    Match,
    Mismatch,
    NotProvided,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationVerificationDataAddressLine1Check {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationVerificationDataAddressLine1Check::*;
        match self {
            Match => "match",
            Mismatch => "mismatch",
            NotProvided => "not_provided",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationVerificationDataAddressLine1Check {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationVerificationDataAddressLine1Check::*;
        match s {
            "match" => Ok(Match),
            "mismatch" => Ok(Mismatch),
            "not_provided" => Ok(NotProvided),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationVerificationDataAddressLine1Check"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationVerificationDataAddressLine1Check {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataAddressLine1Check {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataAddressLine1Check {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationVerificationDataAddressLine1Check))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationVerificationDataAddressLine1Check {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationVerificationDataAddressLine1Check {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Whether the cardholder provided a postal code and if it matched the cardholder’s `billing.address.postal_code`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck {
    Match,
    Mismatch,
    NotProvided,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck::*;
        match self {
            Match => "match",
            Mismatch => "mismatch",
            NotProvided => "not_provided",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck::*;
        match s {
            "match" => Ok(Match),
            "mismatch" => Ok(Mismatch),
            "not_provided" => Ok(NotProvided),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de>
    for CreateIssuingAuthorizationVerificationDataAddressPostalCodeCheck
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The exemption applied to this authorization.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationVerificationDataAuthenticationExemption {
    /// The entity that requested the exemption, either the acquiring merchant or the Issuing user.
    pub claimed_by: CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy,
    /// The specific exemption claimed for this authorization.
    #[serde(rename = "type")]
    pub type_: CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataAuthenticationExemption {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationVerificationDataAuthenticationExemption")
            .finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationVerificationDataAuthenticationExemption {
    pub fn new(
        claimed_by: impl Into<
            CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy,
        >,
        type_: impl Into<CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType>,
    ) -> Self {
        Self { claimed_by: claimed_by.into(), type_: type_.into() }
    }
}
/// The entity that requested the exemption, either the acquiring merchant or the Issuing user.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy {
    Acquirer,
    Issuer,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy::*;
        match self {
            Acquirer => "acquirer",
            Issuer => "issuer",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr
    for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy
{
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy::*;
        match s {
            "acquirer" => Ok(Acquirer),
            "issuer" => Ok(Issuer),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display
    for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug
    for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug
    for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(
            CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy
        ))
        .finish_non_exhaustive()
    }
}
impl serde::Serialize
    for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de>
    for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionClaimedBy
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The specific exemption claimed for this authorization.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType {
    LowValueTransaction,
    TransactionRiskAnalysis,
    Unknown,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    /// This variant is prefixed with an underscore to avoid conflicts with Stripe's 'Unknown' variant.
    _Unknown(String),
}
impl CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType::*;
        match self {
            LowValueTransaction => "low_value_transaction",
            TransactionRiskAnalysis => "transaction_risk_analysis",
            Unknown => "unknown",
            _Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType::*;
        match s {
            "low_value_transaction" => Ok(LowValueTransaction),
            "transaction_risk_analysis" => Ok(TransactionRiskAnalysis),
            "unknown" => Ok(Unknown),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType"
                );
                Ok(_Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(
            CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType
        ))
        .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de>
    for CreateIssuingAuthorizationVerificationDataAuthenticationExemptionType
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Whether the cardholder provided a CVC and if it matched Stripe’s record.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationVerificationDataCvcCheck {
    Match,
    Mismatch,
    NotProvided,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationVerificationDataCvcCheck {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationVerificationDataCvcCheck::*;
        match self {
            Match => "match",
            Mismatch => "mismatch",
            NotProvided => "not_provided",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationVerificationDataCvcCheck {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationVerificationDataCvcCheck::*;
        match s {
            "match" => Ok(Match),
            "mismatch" => Ok(Mismatch),
            "not_provided" => Ok(NotProvided),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationVerificationDataCvcCheck"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationVerificationDataCvcCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataCvcCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataCvcCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationVerificationDataCvcCheck))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationVerificationDataCvcCheck {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationVerificationDataCvcCheck {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Whether the cardholder provided an expiry date and if it matched Stripe’s record.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationVerificationDataExpiryCheck {
    Match,
    Mismatch,
    NotProvided,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationVerificationDataExpiryCheck {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationVerificationDataExpiryCheck::*;
        match self {
            Match => "match",
            Mismatch => "mismatch",
            NotProvided => "not_provided",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationVerificationDataExpiryCheck {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationVerificationDataExpiryCheck::*;
        match s {
            "match" => Ok(Match),
            "mismatch" => Ok(Mismatch),
            "not_provided" => Ok(NotProvided),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationVerificationDataExpiryCheck"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationVerificationDataExpiryCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataExpiryCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataExpiryCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationVerificationDataExpiryCheck))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationVerificationDataExpiryCheck {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationVerificationDataExpiryCheck {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// 3D Secure details.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorizationVerificationDataThreeDSecure {
    /// The outcome of the 3D Secure authentication request.
    pub result: CreateIssuingAuthorizationVerificationDataThreeDSecureResult,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataThreeDSecure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorizationVerificationDataThreeDSecure")
            .finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorizationVerificationDataThreeDSecure {
    pub fn new(
        result: impl Into<CreateIssuingAuthorizationVerificationDataThreeDSecureResult>,
    ) -> Self {
        Self { result: result.into() }
    }
}
/// The outcome of the 3D Secure authentication request.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationVerificationDataThreeDSecureResult {
    AttemptAcknowledged,
    Authenticated,
    Failed,
    Required,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationVerificationDataThreeDSecureResult {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationVerificationDataThreeDSecureResult::*;
        match self {
            AttemptAcknowledged => "attempt_acknowledged",
            Authenticated => "authenticated",
            Failed => "failed",
            Required => "required",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationVerificationDataThreeDSecureResult {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationVerificationDataThreeDSecureResult::*;
        match s {
            "attempt_acknowledged" => Ok(AttemptAcknowledged),
            "authenticated" => Ok(Authenticated),
            "failed" => Ok(Failed),
            "required" => Ok(Required),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationVerificationDataThreeDSecureResult"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationVerificationDataThreeDSecureResult {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataThreeDSecureResult {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationVerificationDataThreeDSecureResult {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationVerificationDataThreeDSecureResult))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationVerificationDataThreeDSecureResult {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationVerificationDataThreeDSecureResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The digital wallet used for this transaction.
/// One of `apple_pay`, `google_pay`, or `samsung_pay`.
/// Will populate as `null` when no digital wallet was utilized.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreateIssuingAuthorizationWallet {
    ApplePay,
    GooglePay,
    SamsungPay,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CreateIssuingAuthorizationWallet {
    pub fn as_str(&self) -> &str {
        use CreateIssuingAuthorizationWallet::*;
        match self {
            ApplePay => "apple_pay",
            GooglePay => "google_pay",
            SamsungPay => "samsung_pay",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CreateIssuingAuthorizationWallet {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CreateIssuingAuthorizationWallet::*;
        match s {
            "apple_pay" => Ok(ApplePay),
            "google_pay" => Ok(GooglePay),
            "samsung_pay" => Ok(SamsungPay),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CreateIssuingAuthorizationWallet"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CreateIssuingAuthorizationWallet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CreateIssuingAuthorizationWallet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorizationWallet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CreateIssuingAuthorizationWallet)).finish_non_exhaustive()
    }
}
impl serde::Serialize for CreateIssuingAuthorizationWallet {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CreateIssuingAuthorizationWallet {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Create an Authorization in a sandbox.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CreateIssuingAuthorization {
    inner: CreateIssuingAuthorizationBuilder,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CreateIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CreateIssuingAuthorization").finish_non_exhaustive()
    }
}
impl CreateIssuingAuthorization {
    /// Construct a new `CreateIssuingAuthorization`.
    pub fn new(card: impl Into<String>) -> Self {
        Self { inner: CreateIssuingAuthorizationBuilder::new(card.into()) }
    }
    /// The total amount to attempt to authorize.
    /// This amount is in the provided currency, or defaults to the card's currency, and in the [smallest currency unit](https://docs.stripe.com/currencies#zero-decimal).
    pub fn amount(mut self, amount: impl Into<i64>) -> Self {
        self.inner.amount = Some(amount.into());
        self
    }
    /// Detailed breakdown of amount components.
    /// These amounts are denominated in `currency` and in the [smallest currency unit](https://docs.stripe.com/currencies#zero-decimal).
    pub fn amount_details(
        mut self,
        amount_details: impl Into<CreateIssuingAuthorizationAmountDetails>,
    ) -> Self {
        self.inner.amount_details = Some(amount_details.into());
        self
    }
    /// How the card details were provided. Defaults to online.
    pub fn authorization_method(
        mut self,
        authorization_method: impl Into<stripe_shared::IssuingAuthorizationAuthorizationMethod>,
    ) -> Self {
        self.inner.authorization_method = Some(authorization_method.into());
        self
    }
    /// The currency of the authorization.
    /// If not provided, defaults to the currency of the card.
    /// Three-letter [ISO currency code](https://www.iso.org/iso-4217-currency-codes.html), in lowercase.
    /// Must be a [supported currency](https://stripe.com/docs/currencies).
    pub fn currency(mut self, currency: impl Into<stripe_types::Currency>) -> Self {
        self.inner.currency = Some(currency.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Fleet-specific information for authorizations using Fleet cards.
    pub fn fleet(mut self, fleet: impl Into<CreateIssuingAuthorizationFleet>) -> Self {
        self.inner.fleet = Some(fleet.into());
        self
    }
    /// Probability that this transaction can be disputed in the event of fraud.
    /// Assessed by comparing the characteristics of the authorization to card network rules.
    pub fn fraud_disputability_likelihood(
        mut self,
        fraud_disputability_likelihood: impl Into<
            CreateIssuingAuthorizationFraudDisputabilityLikelihood,
        >,
    ) -> Self {
        self.inner.fraud_disputability_likelihood = Some(fraud_disputability_likelihood.into());
        self
    }
    /// Information about fuel that was purchased with this transaction.
    pub fn fuel(mut self, fuel: impl Into<CreateIssuingAuthorizationFuel>) -> Self {
        self.inner.fuel = Some(fuel.into());
        self
    }
    /// If set `true`, you may provide [amount](https://docs.stripe.com/api/issuing/authorizations/approve#approve_issuing_authorization-amount) to approve a lower amount than requested.
    /// You can't approve more than the requested amount, except for [fuel dispenser status checks](https://docs.stripe.com/issuing/purchases/authorizations#fuel-dispenser-authorizations).
    pub fn is_amount_controllable(mut self, is_amount_controllable: impl Into<bool>) -> Self {
        self.inner.is_amount_controllable = Some(is_amount_controllable.into());
        self
    }
    /// The total amount to attempt to authorize.
    /// This amount is in the provided merchant currency, and in the [smallest currency unit](https://docs.stripe.com/currencies#zero-decimal).
    pub fn merchant_amount(mut self, merchant_amount: impl Into<i64>) -> Self {
        self.inner.merchant_amount = Some(merchant_amount.into());
        self
    }
    /// The currency of the authorization.
    /// If not provided, defaults to the currency of the card.
    /// Three-letter [ISO currency code](https://www.iso.org/iso-4217-currency-codes.html), in lowercase.
    /// Must be a [supported currency](https://stripe.com/docs/currencies).
    pub fn merchant_currency(
        mut self,
        merchant_currency: impl Into<stripe_types::Currency>,
    ) -> Self {
        self.inner.merchant_currency = Some(merchant_currency.into());
        self
    }
    /// Details about the seller (grocery store, e-commerce website, etc.) where the card authorization happened.
    /// Provide `merchant_data.state` and `merchant_data.postal_code` only if `merchant_data.country` is `US` or `CA`, or they will be ignored.
    pub fn merchant_data(
        mut self,
        merchant_data: impl Into<CreateIssuingAuthorizationMerchantData>,
    ) -> Self {
        self.inner.merchant_data = Some(merchant_data.into());
        self
    }
    /// Details about the authorization, such as identifiers, set by the card network.
    pub fn network_data(
        mut self,
        network_data: impl Into<CreateIssuingAuthorizationNetworkData>,
    ) -> Self {
        self.inner.network_data = Some(network_data.into());
        self
    }
    /// Stripe’s assessment of the fraud risk for this authorization.
    pub fn risk_assessment(
        mut self,
        risk_assessment: impl Into<CreateIssuingAuthorizationRiskAssessment>,
    ) -> Self {
        self.inner.risk_assessment = Some(risk_assessment.into());
        self
    }
    /// Verifications that Stripe performed on information that the cardholder provided to the merchant.
    pub fn verification_data(
        mut self,
        verification_data: impl Into<CreateIssuingAuthorizationVerificationData>,
    ) -> Self {
        self.inner.verification_data = Some(verification_data.into());
        self
    }
    /// The digital wallet used for this transaction.
    /// One of `apple_pay`, `google_pay`, or `samsung_pay`.
    /// Will populate as `null` when no digital wallet was utilized.
    pub fn wallet(mut self, wallet: impl Into<CreateIssuingAuthorizationWallet>) -> Self {
        self.inner.wallet = Some(wallet.into());
        self
    }
}
impl CreateIssuingAuthorization {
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

impl StripeRequest for CreateIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        RequestBuilder::new(StripeMethod::Post, "/test_helpers/issuing/authorizations")
            .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct CaptureIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    capture_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    close_authorization: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    purchase_details: Option<CaptureIssuingAuthorizationPurchaseDetails>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorizationBuilder {
    fn new() -> Self {
        Self {
            capture_amount: None,
            close_authorization: None,
            expand: None,
            purchase_details: None,
        }
    }
}
/// Additional purchase information that is optionally provided by the merchant.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CaptureIssuingAuthorizationPurchaseDetails {
    /// Fleet-specific information for transactions using Fleet cards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fleet: Option<CaptureIssuingAuthorizationPurchaseDetailsFleet>,
    /// Information about the flight that was purchased with this transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flight: Option<CaptureIssuingAuthorizationPurchaseDetailsFlight>,
    /// Information about fuel that was purchased with this transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel: Option<CaptureIssuingAuthorizationPurchaseDetailsFuel>,
    /// Information about lodging that was purchased with this transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lodging: Option<CaptureIssuingAuthorizationPurchaseDetailsLodging>,
    /// The line items in the purchase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receipt: Option<Vec<CaptureIssuingAuthorizationPurchaseDetailsReceipt>>,
    /// A merchant-specific order number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorizationPurchaseDetails").finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorizationPurchaseDetails {
    pub fn new() -> Self {
        Self {
            fleet: None,
            flight: None,
            fuel: None,
            lodging: None,
            receipt: None,
            reference: None,
        }
    }
}
impl Default for CaptureIssuingAuthorizationPurchaseDetails {
    fn default() -> Self {
        Self::new()
    }
}
/// Fleet-specific information for transactions using Fleet cards.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CaptureIssuingAuthorizationPurchaseDetailsFleet {
    /// Answers to prompts presented to the cardholder at the point of sale.
    /// Prompted fields vary depending on the configuration of your physical fleet cards.
    /// Typical points of sale support only numeric entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cardholder_prompt_data: Option<FleetCardholderPromptDataSpecs>,
    /// The type of purchase. One of `fuel_purchase`, `non_fuel_purchase`, or `fuel_and_non_fuel_purchase`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_type: Option<CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType>,
    /// More information about the total amount.
    /// This information is not guaranteed to be accurate as some merchants may provide unreliable data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_breakdown: Option<FleetReportedBreakdownSpecs>,
    /// The type of fuel service. One of `non_fuel_transaction`, `full_service`, or `self_service`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_type: Option<CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFleet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorizationPurchaseDetailsFleet").finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorizationPurchaseDetailsFleet {
    pub fn new() -> Self {
        Self {
            cardholder_prompt_data: None,
            purchase_type: None,
            reported_breakdown: None,
            service_type: None,
        }
    }
}
impl Default for CaptureIssuingAuthorizationPurchaseDetailsFleet {
    fn default() -> Self {
        Self::new()
    }
}
/// The type of purchase. One of `fuel_purchase`, `non_fuel_purchase`, or `fuel_and_non_fuel_purchase`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType {
    FuelAndNonFuelPurchase,
    FuelPurchase,
    NonFuelPurchase,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType {
    pub fn as_str(&self) -> &str {
        use CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType::*;
        match self {
            FuelAndNonFuelPurchase => "fuel_and_non_fuel_purchase",
            FuelPurchase => "fuel_purchase",
            NonFuelPurchase => "non_fuel_purchase",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType::*;
        match s {
            "fuel_and_non_fuel_purchase" => Ok(FuelAndNonFuelPurchase),
            "fuel_purchase" => Ok(FuelPurchase),
            "non_fuel_purchase" => Ok(NonFuelPurchase),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CaptureIssuingAuthorizationPurchaseDetailsFleetPurchaseType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The type of fuel service. One of `non_fuel_transaction`, `full_service`, or `self_service`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType {
    FullService,
    NonFuelTransaction,
    SelfService,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType {
    pub fn as_str(&self) -> &str {
        use CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType::*;
        match self {
            FullService => "full_service",
            NonFuelTransaction => "non_fuel_transaction",
            SelfService => "self_service",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType::*;
        match s {
            "full_service" => Ok(FullService),
            "non_fuel_transaction" => Ok(NonFuelTransaction),
            "self_service" => Ok(SelfService),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CaptureIssuingAuthorizationPurchaseDetailsFleetServiceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Information about the flight that was purchased with this transaction.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CaptureIssuingAuthorizationPurchaseDetailsFlight {
    /// The time that the flight departed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_at: Option<stripe_types::Timestamp>,
    /// The name of the passenger.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passenger_name: Option<String>,
    /// Whether the ticket is refundable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refundable: Option<bool>,
    /// The legs of the trip.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<CaptureIssuingAuthorizationPurchaseDetailsFlightSegments>>,
    /// The travel agency that issued the ticket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub travel_agency: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFlight {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorizationPurchaseDetailsFlight").finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorizationPurchaseDetailsFlight {
    pub fn new() -> Self {
        Self {
            departure_at: None,
            passenger_name: None,
            refundable: None,
            segments: None,
            travel_agency: None,
        }
    }
}
impl Default for CaptureIssuingAuthorizationPurchaseDetailsFlight {
    fn default() -> Self {
        Self::new()
    }
}
/// The legs of the trip.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CaptureIssuingAuthorizationPurchaseDetailsFlightSegments {
    /// The three-letter IATA airport code of the flight's destination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival_airport_code: Option<String>,
    /// The airline carrier code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<String>,
    /// The three-letter IATA airport code that the flight departed from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departure_airport_code: Option<String>,
    /// The flight number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flight_number: Option<String>,
    /// The flight's service class.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_class: Option<String>,
    /// Whether a stopover is allowed on this flight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopover_allowed: Option<bool>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFlightSegments {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorizationPurchaseDetailsFlightSegments")
            .finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorizationPurchaseDetailsFlightSegments {
    pub fn new() -> Self {
        Self {
            arrival_airport_code: None,
            carrier: None,
            departure_airport_code: None,
            flight_number: None,
            service_class: None,
            stopover_allowed: None,
        }
    }
}
impl Default for CaptureIssuingAuthorizationPurchaseDetailsFlightSegments {
    fn default() -> Self {
        Self::new()
    }
}
/// Information about fuel that was purchased with this transaction.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CaptureIssuingAuthorizationPurchaseDetailsFuel {
    /// [Conexxus Payment System Product Code](https://www.conexxus.org/conexxus-payment-system-product-codes) identifying the primary fuel product purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_product_code: Option<String>,
    /// The quantity of `unit`s of fuel that was dispensed, represented as a decimal string with at most 12 decimal places.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_decimal: Option<String>,
    /// The type of fuel that was purchased.
    /// One of `diesel`, `unleaded_plus`, `unleaded_regular`, `unleaded_super`, or `other`.
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_: Option<CaptureIssuingAuthorizationPurchaseDetailsFuelType>,
    /// The units for `quantity_decimal`.
    /// One of `charging_minute`, `imperial_gallon`, `kilogram`, `kilowatt_hour`, `liter`, `pound`, `us_gallon`, or `other`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<CaptureIssuingAuthorizationPurchaseDetailsFuelUnit>,
    /// The cost in cents per each unit of fuel, represented as a decimal string with at most 12 decimal places.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_cost_decimal: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFuel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorizationPurchaseDetailsFuel").finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorizationPurchaseDetailsFuel {
    pub fn new() -> Self {
        Self {
            industry_product_code: None,
            quantity_decimal: None,
            type_: None,
            unit: None,
            unit_cost_decimal: None,
        }
    }
}
impl Default for CaptureIssuingAuthorizationPurchaseDetailsFuel {
    fn default() -> Self {
        Self::new()
    }
}
/// The type of fuel that was purchased.
/// One of `diesel`, `unleaded_plus`, `unleaded_regular`, `unleaded_super`, or `other`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CaptureIssuingAuthorizationPurchaseDetailsFuelType {
    Diesel,
    Other,
    UnleadedPlus,
    UnleadedRegular,
    UnleadedSuper,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CaptureIssuingAuthorizationPurchaseDetailsFuelType {
    pub fn as_str(&self) -> &str {
        use CaptureIssuingAuthorizationPurchaseDetailsFuelType::*;
        match self {
            Diesel => "diesel",
            Other => "other",
            UnleadedPlus => "unleaded_plus",
            UnleadedRegular => "unleaded_regular",
            UnleadedSuper => "unleaded_super",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CaptureIssuingAuthorizationPurchaseDetailsFuelType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CaptureIssuingAuthorizationPurchaseDetailsFuelType::*;
        match s {
            "diesel" => Ok(Diesel),
            "other" => Ok(Other),
            "unleaded_plus" => Ok(UnleadedPlus),
            "unleaded_regular" => Ok(UnleadedRegular),
            "unleaded_super" => Ok(UnleadedSuper),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CaptureIssuingAuthorizationPurchaseDetailsFuelType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CaptureIssuingAuthorizationPurchaseDetailsFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CaptureIssuingAuthorizationPurchaseDetailsFuelType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CaptureIssuingAuthorizationPurchaseDetailsFuelType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CaptureIssuingAuthorizationPurchaseDetailsFuelType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The units for `quantity_decimal`.
/// One of `charging_minute`, `imperial_gallon`, `kilogram`, `kilowatt_hour`, `liter`, `pound`, `us_gallon`, or `other`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum CaptureIssuingAuthorizationPurchaseDetailsFuelUnit {
    ChargingMinute,
    ImperialGallon,
    Kilogram,
    KilowattHour,
    Liter,
    Other,
    Pound,
    UsGallon,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl CaptureIssuingAuthorizationPurchaseDetailsFuelUnit {
    pub fn as_str(&self) -> &str {
        use CaptureIssuingAuthorizationPurchaseDetailsFuelUnit::*;
        match self {
            ChargingMinute => "charging_minute",
            ImperialGallon => "imperial_gallon",
            Kilogram => "kilogram",
            KilowattHour => "kilowatt_hour",
            Liter => "liter",
            Other => "other",
            Pound => "pound",
            UsGallon => "us_gallon",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for CaptureIssuingAuthorizationPurchaseDetailsFuelUnit {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CaptureIssuingAuthorizationPurchaseDetailsFuelUnit::*;
        match s {
            "charging_minute" => Ok(ChargingMinute),
            "imperial_gallon" => Ok(ImperialGallon),
            "kilogram" => Ok(Kilogram),
            "kilowatt_hour" => Ok(KilowattHour),
            "liter" => Ok(Liter),
            "other" => Ok(Other),
            "pound" => Ok(Pound),
            "us_gallon" => Ok(UsGallon),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "CaptureIssuingAuthorizationPurchaseDetailsFuelUnit"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for CaptureIssuingAuthorizationPurchaseDetailsFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(CaptureIssuingAuthorizationPurchaseDetailsFuelUnit))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for CaptureIssuingAuthorizationPurchaseDetailsFuelUnit {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for CaptureIssuingAuthorizationPurchaseDetailsFuelUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Information about lodging that was purchased with this transaction.
#[derive(Copy, Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CaptureIssuingAuthorizationPurchaseDetailsLodging {
    /// The time of checking into the lodging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_in_at: Option<stripe_types::Timestamp>,
    /// The number of nights stayed at the lodging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nights: Option<i64>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsLodging {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorizationPurchaseDetailsLodging").finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorizationPurchaseDetailsLodging {
    pub fn new() -> Self {
        Self { check_in_at: None, nights: None }
    }
}
impl Default for CaptureIssuingAuthorizationPurchaseDetailsLodging {
    fn default() -> Self {
        Self::new()
    }
}
/// The line items in the purchase.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CaptureIssuingAuthorizationPurchaseDetailsReceipt {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_cost: Option<i64>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorizationPurchaseDetailsReceipt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorizationPurchaseDetailsReceipt").finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorizationPurchaseDetailsReceipt {
    pub fn new() -> Self {
        Self { description: None, quantity: None, total: None, unit_cost: None }
    }
}
impl Default for CaptureIssuingAuthorizationPurchaseDetailsReceipt {
    fn default() -> Self {
        Self::new()
    }
}
/// Capture an Authorization in a sandbox.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct CaptureIssuingAuthorization {
    inner: CaptureIssuingAuthorizationBuilder,
    authorization: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for CaptureIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("CaptureIssuingAuthorization").finish_non_exhaustive()
    }
}
impl CaptureIssuingAuthorization {
    /// Construct a new `CaptureIssuingAuthorization`.
    pub fn new(authorization: impl Into<String>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: CaptureIssuingAuthorizationBuilder::new(),
        }
    }
    /// The amount to capture from the authorization.
    /// If not provided, the full amount of the authorization will be captured.
    /// This amount is in the authorization currency and in the [smallest currency unit](https://docs.stripe.com/currencies#zero-decimal).
    pub fn capture_amount(mut self, capture_amount: impl Into<i64>) -> Self {
        self.inner.capture_amount = Some(capture_amount.into());
        self
    }
    /// Whether to close the authorization after capture.
    /// Defaults to true.
    /// Set to false to enable multi-capture flows.
    pub fn close_authorization(mut self, close_authorization: impl Into<bool>) -> Self {
        self.inner.close_authorization = Some(close_authorization.into());
        self
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Additional purchase information that is optionally provided by the merchant.
    pub fn purchase_details(
        mut self,
        purchase_details: impl Into<CaptureIssuingAuthorizationPurchaseDetails>,
    ) -> Self {
        self.inner.purchase_details = Some(purchase_details.into());
        self
    }
}
impl CaptureIssuingAuthorization {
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

impl StripeRequest for CaptureIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/test_helpers/issuing/authorizations/{authorization}/capture"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ExpireIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ExpireIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ExpireIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl ExpireIssuingAuthorizationBuilder {
    fn new() -> Self {
        Self { expand: None }
    }
}
/// Expire an Authorization in a sandbox.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ExpireIssuingAuthorization {
    inner: ExpireIssuingAuthorizationBuilder,
    authorization: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ExpireIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ExpireIssuingAuthorization").finish_non_exhaustive()
    }
}
impl ExpireIssuingAuthorization {
    /// Construct a new `ExpireIssuingAuthorization`.
    pub fn new(authorization: impl Into<String>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: ExpireIssuingAuthorizationBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl ExpireIssuingAuthorization {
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

impl StripeRequest for ExpireIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/test_helpers/issuing/authorizations/{authorization}/expire"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct FinalizeAmountIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    final_amount: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    fleet: Option<FinalizeAmountIssuingAuthorizationFleet>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fuel: Option<FinalizeAmountIssuingAuthorizationFuel>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FinalizeAmountIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl FinalizeAmountIssuingAuthorizationBuilder {
    fn new(final_amount: impl Into<i64>) -> Self {
        Self { expand: None, final_amount: final_amount.into(), fleet: None, fuel: None }
    }
}
/// Fleet-specific information for authorizations using Fleet cards.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct FinalizeAmountIssuingAuthorizationFleet {
    /// Answers to prompts presented to the cardholder at the point of sale.
    /// Prompted fields vary depending on the configuration of your physical fleet cards.
    /// Typical points of sale support only numeric entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cardholder_prompt_data: Option<FleetCardholderPromptDataSpecs>,
    /// The type of purchase. One of `fuel_purchase`, `non_fuel_purchase`, or `fuel_and_non_fuel_purchase`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_type: Option<FinalizeAmountIssuingAuthorizationFleetPurchaseType>,
    /// More information about the total amount.
    /// This information is not guaranteed to be accurate as some merchants may provide unreliable data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reported_breakdown: Option<FleetReportedBreakdownSpecs>,
    /// The type of fuel service. One of `non_fuel_transaction`, `full_service`, or `self_service`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_type: Option<FinalizeAmountIssuingAuthorizationFleetServiceType>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFleet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FinalizeAmountIssuingAuthorizationFleet").finish_non_exhaustive()
    }
}
impl FinalizeAmountIssuingAuthorizationFleet {
    pub fn new() -> Self {
        Self {
            cardholder_prompt_data: None,
            purchase_type: None,
            reported_breakdown: None,
            service_type: None,
        }
    }
}
impl Default for FinalizeAmountIssuingAuthorizationFleet {
    fn default() -> Self {
        Self::new()
    }
}
/// The type of purchase. One of `fuel_purchase`, `non_fuel_purchase`, or `fuel_and_non_fuel_purchase`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum FinalizeAmountIssuingAuthorizationFleetPurchaseType {
    FuelAndNonFuelPurchase,
    FuelPurchase,
    NonFuelPurchase,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl FinalizeAmountIssuingAuthorizationFleetPurchaseType {
    pub fn as_str(&self) -> &str {
        use FinalizeAmountIssuingAuthorizationFleetPurchaseType::*;
        match self {
            FuelAndNonFuelPurchase => "fuel_and_non_fuel_purchase",
            FuelPurchase => "fuel_purchase",
            NonFuelPurchase => "non_fuel_purchase",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for FinalizeAmountIssuingAuthorizationFleetPurchaseType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use FinalizeAmountIssuingAuthorizationFleetPurchaseType::*;
        match s {
            "fuel_and_non_fuel_purchase" => Ok(FuelAndNonFuelPurchase),
            "fuel_purchase" => Ok(FuelPurchase),
            "non_fuel_purchase" => Ok(NonFuelPurchase),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "FinalizeAmountIssuingAuthorizationFleetPurchaseType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for FinalizeAmountIssuingAuthorizationFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFleetPurchaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(FinalizeAmountIssuingAuthorizationFleetPurchaseType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for FinalizeAmountIssuingAuthorizationFleetPurchaseType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for FinalizeAmountIssuingAuthorizationFleetPurchaseType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The type of fuel service. One of `non_fuel_transaction`, `full_service`, or `self_service`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum FinalizeAmountIssuingAuthorizationFleetServiceType {
    FullService,
    NonFuelTransaction,
    SelfService,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl FinalizeAmountIssuingAuthorizationFleetServiceType {
    pub fn as_str(&self) -> &str {
        use FinalizeAmountIssuingAuthorizationFleetServiceType::*;
        match self {
            FullService => "full_service",
            NonFuelTransaction => "non_fuel_transaction",
            SelfService => "self_service",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for FinalizeAmountIssuingAuthorizationFleetServiceType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use FinalizeAmountIssuingAuthorizationFleetServiceType::*;
        match s {
            "full_service" => Ok(FullService),
            "non_fuel_transaction" => Ok(NonFuelTransaction),
            "self_service" => Ok(SelfService),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "FinalizeAmountIssuingAuthorizationFleetServiceType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for FinalizeAmountIssuingAuthorizationFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFleetServiceType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(FinalizeAmountIssuingAuthorizationFleetServiceType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for FinalizeAmountIssuingAuthorizationFleetServiceType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for FinalizeAmountIssuingAuthorizationFleetServiceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Information about fuel that was purchased with this transaction.
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct FinalizeAmountIssuingAuthorizationFuel {
    /// [Conexxus Payment System Product Code](https://www.conexxus.org/conexxus-payment-system-product-codes) identifying the primary fuel product purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_product_code: Option<String>,
    /// The quantity of `unit`s of fuel that was dispensed, represented as a decimal string with at most 12 decimal places.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_decimal: Option<String>,
    /// The type of fuel that was purchased.
    /// One of `diesel`, `unleaded_plus`, `unleaded_regular`, `unleaded_super`, or `other`.
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_: Option<FinalizeAmountIssuingAuthorizationFuelType>,
    /// The units for `quantity_decimal`.
    /// One of `charging_minute`, `imperial_gallon`, `kilogram`, `kilowatt_hour`, `liter`, `pound`, `us_gallon`, or `other`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<FinalizeAmountIssuingAuthorizationFuelUnit>,
    /// The cost in cents per each unit of fuel, represented as a decimal string with at most 12 decimal places.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_cost_decimal: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFuel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FinalizeAmountIssuingAuthorizationFuel").finish_non_exhaustive()
    }
}
impl FinalizeAmountIssuingAuthorizationFuel {
    pub fn new() -> Self {
        Self {
            industry_product_code: None,
            quantity_decimal: None,
            type_: None,
            unit: None,
            unit_cost_decimal: None,
        }
    }
}
impl Default for FinalizeAmountIssuingAuthorizationFuel {
    fn default() -> Self {
        Self::new()
    }
}
/// The type of fuel that was purchased.
/// One of `diesel`, `unleaded_plus`, `unleaded_regular`, `unleaded_super`, or `other`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum FinalizeAmountIssuingAuthorizationFuelType {
    Diesel,
    Other,
    UnleadedPlus,
    UnleadedRegular,
    UnleadedSuper,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl FinalizeAmountIssuingAuthorizationFuelType {
    pub fn as_str(&self) -> &str {
        use FinalizeAmountIssuingAuthorizationFuelType::*;
        match self {
            Diesel => "diesel",
            Other => "other",
            UnleadedPlus => "unleaded_plus",
            UnleadedRegular => "unleaded_regular",
            UnleadedSuper => "unleaded_super",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for FinalizeAmountIssuingAuthorizationFuelType {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use FinalizeAmountIssuingAuthorizationFuelType::*;
        match s {
            "diesel" => Ok(Diesel),
            "other" => Ok(Other),
            "unleaded_plus" => Ok(UnleadedPlus),
            "unleaded_regular" => Ok(UnleadedRegular),
            "unleaded_super" => Ok(UnleadedSuper),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "FinalizeAmountIssuingAuthorizationFuelType"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for FinalizeAmountIssuingAuthorizationFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFuelType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(FinalizeAmountIssuingAuthorizationFuelType))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for FinalizeAmountIssuingAuthorizationFuelType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for FinalizeAmountIssuingAuthorizationFuelType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// The units for `quantity_decimal`.
/// One of `charging_minute`, `imperial_gallon`, `kilogram`, `kilowatt_hour`, `liter`, `pound`, `us_gallon`, or `other`.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum FinalizeAmountIssuingAuthorizationFuelUnit {
    ChargingMinute,
    ImperialGallon,
    Kilogram,
    KilowattHour,
    Liter,
    Other,
    Pound,
    UsGallon,
    /// An unrecognized value from Stripe. Should not be used as a request parameter.
    Unknown(String),
}
impl FinalizeAmountIssuingAuthorizationFuelUnit {
    pub fn as_str(&self) -> &str {
        use FinalizeAmountIssuingAuthorizationFuelUnit::*;
        match self {
            ChargingMinute => "charging_minute",
            ImperialGallon => "imperial_gallon",
            Kilogram => "kilogram",
            KilowattHour => "kilowatt_hour",
            Liter => "liter",
            Other => "other",
            Pound => "pound",
            UsGallon => "us_gallon",
            Unknown(v) => v,
        }
    }
}

impl std::str::FromStr for FinalizeAmountIssuingAuthorizationFuelUnit {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use FinalizeAmountIssuingAuthorizationFuelUnit::*;
        match s {
            "charging_minute" => Ok(ChargingMinute),
            "imperial_gallon" => Ok(ImperialGallon),
            "kilogram" => Ok(Kilogram),
            "kilowatt_hour" => Ok(KilowattHour),
            "liter" => Ok(Liter),
            "other" => Ok(Other),
            "pound" => Ok(Pound),
            "us_gallon" => Ok(UsGallon),
            v => {
                tracing::warn!(
                    "Unknown value '{}' for enum '{}'",
                    v,
                    "FinalizeAmountIssuingAuthorizationFuelUnit"
                );
                Ok(Unknown(v.to_owned()))
            }
        }
    }
}
impl std::fmt::Display for FinalizeAmountIssuingAuthorizationFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(not(feature = "redact-generated-debug"))]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorizationFuelUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct(stringify!(FinalizeAmountIssuingAuthorizationFuelUnit))
            .finish_non_exhaustive()
    }
}
impl serde::Serialize for FinalizeAmountIssuingAuthorizationFuelUnit {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}
#[cfg(feature = "deserialize")]
impl<'de> serde::Deserialize<'de> for FinalizeAmountIssuingAuthorizationFuelUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use std::str::FromStr;
        let s: std::borrow::Cow<'de, str> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self::from_str(&s).expect("infallible"))
    }
}
/// Finalize the amount on an Authorization prior to capture, when the initial authorization was for an estimated amount.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct FinalizeAmountIssuingAuthorization {
    inner: FinalizeAmountIssuingAuthorizationBuilder,
    authorization: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FinalizeAmountIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FinalizeAmountIssuingAuthorization").finish_non_exhaustive()
    }
}
impl FinalizeAmountIssuingAuthorization {
    /// Construct a new `FinalizeAmountIssuingAuthorization`.
    pub fn new(authorization: impl Into<String>, final_amount: impl Into<i64>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: FinalizeAmountIssuingAuthorizationBuilder::new(final_amount.into()),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// Fleet-specific information for authorizations using Fleet cards.
    pub fn fleet(mut self, fleet: impl Into<FinalizeAmountIssuingAuthorizationFleet>) -> Self {
        self.inner.fleet = Some(fleet.into());
        self
    }
    /// Information about fuel that was purchased with this transaction.
    pub fn fuel(mut self, fuel: impl Into<FinalizeAmountIssuingAuthorizationFuel>) -> Self {
        self.inner.fuel = Some(fuel.into());
        self
    }
}
impl FinalizeAmountIssuingAuthorization {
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

impl StripeRequest for FinalizeAmountIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/test_helpers/issuing/authorizations/{authorization}/finalize_amount"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct RespondIssuingAuthorizationBuilder {
    confirmed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RespondIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RespondIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl RespondIssuingAuthorizationBuilder {
    fn new(confirmed: impl Into<bool>) -> Self {
        Self { confirmed: confirmed.into(), expand: None }
    }
}
/// Respond to a fraud challenge on an Issuing Authorization in a sandbox, simulating either a confirmation of fraud or a correction of legitimacy.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct RespondIssuingAuthorization {
    inner: RespondIssuingAuthorizationBuilder,
    authorization: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for RespondIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("RespondIssuingAuthorization").finish_non_exhaustive()
    }
}
impl RespondIssuingAuthorization {
    /// Construct a new `RespondIssuingAuthorization`.
    pub fn new(authorization: impl Into<String>, confirmed: impl Into<bool>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: RespondIssuingAuthorizationBuilder::new(confirmed.into()),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
}
impl RespondIssuingAuthorization {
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

impl StripeRequest for RespondIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(
            StripeMethod::Post,
            format!(
                "/test_helpers/issuing/authorizations/{authorization}/fraud_challenges/respond"
            ),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct IncrementIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    increment_amount: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_amount_controllable: Option<bool>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for IncrementIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("IncrementIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl IncrementIssuingAuthorizationBuilder {
    fn new(increment_amount: impl Into<i64>) -> Self {
        Self {
            expand: None,
            increment_amount: increment_amount.into(),
            is_amount_controllable: None,
        }
    }
}
/// Increment an Authorization in a sandbox.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct IncrementIssuingAuthorization {
    inner: IncrementIssuingAuthorizationBuilder,
    authorization: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for IncrementIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("IncrementIssuingAuthorization").finish_non_exhaustive()
    }
}
impl IncrementIssuingAuthorization {
    /// Construct a new `IncrementIssuingAuthorization`.
    pub fn new(authorization: impl Into<String>, increment_amount: impl Into<i64>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: IncrementIssuingAuthorizationBuilder::new(increment_amount.into()),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// If set `true`, you may provide [amount](https://docs.stripe.com/api/issuing/authorizations/approve#approve_issuing_authorization-amount) to approve a lower amount than requested.
    /// You can't approve more than the requested amount, except for [fuel dispenser status checks](https://docs.stripe.com/issuing/purchases/authorizations#fuel-dispenser-authorizations).
    pub fn is_amount_controllable(mut self, is_amount_controllable: impl Into<bool>) -> Self {
        self.inner.is_amount_controllable = Some(is_amount_controllable.into());
        self
    }
}
impl IncrementIssuingAuthorization {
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

impl StripeRequest for IncrementIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/test_helpers/issuing/authorizations/{authorization}/increment"),
        )
        .form(&self.inner)
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
struct ReverseIssuingAuthorizationBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    expand: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reverse_amount: Option<i64>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ReverseIssuingAuthorizationBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ReverseIssuingAuthorizationBuilder").finish_non_exhaustive()
    }
}
impl ReverseIssuingAuthorizationBuilder {
    fn new() -> Self {
        Self { expand: None, reverse_amount: None }
    }
}
/// Reverse an Authorization in a sandbox.
#[derive(Clone)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct ReverseIssuingAuthorization {
    inner: ReverseIssuingAuthorizationBuilder,
    authorization: String,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for ReverseIssuingAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ReverseIssuingAuthorization").finish_non_exhaustive()
    }
}
impl ReverseIssuingAuthorization {
    /// Construct a new `ReverseIssuingAuthorization`.
    pub fn new(authorization: impl Into<String>) -> Self {
        Self {
            authorization: authorization.into(),
            inner: ReverseIssuingAuthorizationBuilder::new(),
        }
    }
    /// Specifies which fields in the response should be expanded.
    pub fn expand(mut self, expand: impl Into<Vec<String>>) -> Self {
        self.inner.expand = Some(expand.into());
        self
    }
    /// The amount to reverse from the authorization.
    /// If not provided, the full amount of the authorization will be reversed.
    /// This amount is in the authorization currency and in the [smallest currency unit](https://docs.stripe.com/currencies#zero-decimal).
    pub fn reverse_amount(mut self, reverse_amount: impl Into<i64>) -> Self {
        self.inner.reverse_amount = Some(reverse_amount.into());
        self
    }
}
impl ReverseIssuingAuthorization {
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

impl StripeRequest for ReverseIssuingAuthorization {
    type Output = stripe_shared::IssuingAuthorization;

    fn build(&self) -> RequestBuilder {
        let authorization = &self.authorization;
        RequestBuilder::new(
            StripeMethod::Post,
            format!("/test_helpers/issuing/authorizations/{authorization}/reverse"),
        )
        .form(&self.inner)
    }
}

#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct FleetCardholderPromptDataSpecs {
    /// Driver ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver_id: Option<String>,
    /// Odometer reading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odometer: Option<i64>,
    /// An alphanumeric ID.
    /// This field is used when a vehicle ID, driver ID, or generic ID is entered by the cardholder, but the merchant or card network did not specify the prompt type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unspecified_id: Option<String>,
    /// User ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Vehicle number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vehicle_number: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FleetCardholderPromptDataSpecs {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FleetCardholderPromptDataSpecs").finish_non_exhaustive()
    }
}
impl FleetCardholderPromptDataSpecs {
    pub fn new() -> Self {
        Self {
            driver_id: None,
            odometer: None,
            unspecified_id: None,
            user_id: None,
            vehicle_number: None,
        }
    }
}
impl Default for FleetCardholderPromptDataSpecs {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct FleetReportedBreakdownFuelSpecs {
    /// Gross fuel amount that should equal Fuel Volume multiplied by Fuel Unit Cost, inclusive of taxes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_amount_decimal: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FleetReportedBreakdownFuelSpecs {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FleetReportedBreakdownFuelSpecs").finish_non_exhaustive()
    }
}
impl FleetReportedBreakdownFuelSpecs {
    pub fn new() -> Self {
        Self { gross_amount_decimal: None }
    }
}
impl Default for FleetReportedBreakdownFuelSpecs {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct FleetReportedBreakdownNonFuelSpecs {
    /// Gross non-fuel amount that should equal the sum of the line items, inclusive of taxes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_amount_decimal: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FleetReportedBreakdownNonFuelSpecs {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FleetReportedBreakdownNonFuelSpecs").finish_non_exhaustive()
    }
}
impl FleetReportedBreakdownNonFuelSpecs {
    pub fn new() -> Self {
        Self { gross_amount_decimal: None }
    }
}
impl Default for FleetReportedBreakdownNonFuelSpecs {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct FleetReportedBreakdownTaxSpecs {
    /// Amount of state or provincial Sales Tax included in the transaction amount.
    /// Null if not reported by merchant or not subject to tax.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_amount_decimal: Option<String>,
    /// Amount of national Sales Tax or VAT included in the transaction amount.
    /// Null if not reported by merchant or not subject to tax.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub national_amount_decimal: Option<String>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FleetReportedBreakdownTaxSpecs {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FleetReportedBreakdownTaxSpecs").finish_non_exhaustive()
    }
}
impl FleetReportedBreakdownTaxSpecs {
    pub fn new() -> Self {
        Self { local_amount_decimal: None, national_amount_decimal: None }
    }
}
impl Default for FleetReportedBreakdownTaxSpecs {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[derive(serde::Serialize)]
pub struct FleetReportedBreakdownSpecs {
    /// Breakdown of fuel portion of the purchase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel: Option<FleetReportedBreakdownFuelSpecs>,
    /// Breakdown of non-fuel portion of the purchase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_fuel: Option<FleetReportedBreakdownNonFuelSpecs>,
    /// Information about tax included in this transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax: Option<FleetReportedBreakdownTaxSpecs>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for FleetReportedBreakdownSpecs {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("FleetReportedBreakdownSpecs").finish_non_exhaustive()
    }
}
impl FleetReportedBreakdownSpecs {
    pub fn new() -> Self {
        Self { fuel: None, non_fuel: None, tax: None }
    }
}
impl Default for FleetReportedBreakdownSpecs {
    fn default() -> Self {
        Self::new()
    }
}
