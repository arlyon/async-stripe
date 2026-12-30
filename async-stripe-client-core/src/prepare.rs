//! Resolve a logical request once, before any transport or retry work.
use std::fmt;
use std::time::Duration;

use crate::{
    CustomizedStripeRequest, IdempotencyKey, RequestBuilder, RequestStrategy, SharedConfigBuilder,
    StripeMethod,
};

/// Transport-neutral client defaults, including preformatted authorization.
#[derive(Clone)]
pub struct RequestConfig {
    base: String,
    auth: String,
    version: String,
    agent: String,
    client: Option<String>,
    account: Option<String>,
    strategy: RequestStrategy,
    timeout: Option<Duration>,
}

impl fmt::Debug for RequestConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RequestConfig").finish_non_exhaustive()
    }
}

/// A fully resolved request. Diagnostics deliberately omit headers, URL and payload.
pub struct PreparedRequest<'a> {
    plan: Plan<'a>,
    url: String,
    key: Option<IdempotencyKey>,
}

impl fmt::Debug for PreparedRequest<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedRequest")
            .field("method", &self.plan.request.method)
            .finish_non_exhaustive()
    }
}

struct Plan<'a> {
    config: &'a RequestConfig,
    request: RequestBuilder,
    account: Option<String>,
    strategy: RequestStrategy,
    timeout: Option<Duration>,
}

fn resolve(
    defaults: Plan<'_>,
    account: Option<String>,
    strategy: Option<RequestStrategy>,
    timeout: Option<Duration>,
) -> Plan<'_> {
    Plan {
        config: defaults.config,
        request: defaults.request,
        account: match account {
            Some(id) => Some(id),
            None => defaults.account,
        },
        strategy: match strategy {
            Some(s) => s,
            None => defaults.strategy,
        },
        timeout: match timeout {
            Some(t) => Some(t),
            None => defaults.timeout,
        },
    }
}

fn valid_header(value: &str) -> bool {
    value.bytes().all(|b| (32..=126).contains(&b))
}

impl RequestConfig {
    /// Build common headers. The adapter must validate the base URL with its URL parser.
    ///
    /// # Errors
    /// Returns the name of the invalid header source, never its value.
    pub fn new(config: SharedConfigBuilder) -> Result<Self, &'static str> {
        let mut agent = format!("Stripe/v1 RustBindings/{}", env!("CARGO_PKG_VERSION"));
        if let Some(info) = config.app_info_str {
            agent.push(' ');
            agent.push_str(&info);
        }
        let base = config.api_base.unwrap_or_else(|| "https://api.stripe.com/".into());
        let authority = base
            .strip_prefix("https://")
            .or_else(|| base.strip_prefix("http://"))
            .and_then(|rest| rest.split('/').next())
            .ok_or("api_base")?;
        if authority.is_empty()
            || authority.contains('@')
            || base.contains(['?', '#', '\\'])
            || base.chars().any(char::is_whitespace)
        {
            return Err("api_base");
        }
        let result = Self {
            base: base.trim_end_matches('/').to_owned(),
            auth: format!("Bearer {}", config.secret),
            version: config.stripe_version.as_str().into(),
            agent,
            client: config.client_id.map(|x| x.to_string()),
            account: config.account_id.map(|x| x.to_string()),
            strategy: config.request_strategy.unwrap_or(RequestStrategy::Once),
            timeout: config.timeout,
        };
        for (name, value) in [
            ("secret", Some(result.auth.as_str())),
            ("app_info", Some(result.agent.as_str())),
            ("client_id", result.client.as_deref()),
            ("account_id", result.account.as_deref()),
        ] {
            if value.is_some_and(|s| !valid_header(s)) {
                return Err(name);
            }
        }
        Ok(result)
    }

    /// API origin and optional path prefix, without a trailing slash.
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Apply overrides, encode the target and select a single replay identity.
    ///
    /// # Errors
    /// Reject invalid header values before invoking the transport.
    pub fn prepare(
        &self,
        input: CustomizedStripeRequest,
    ) -> Result<PreparedRequest<'_>, &'static str> {
        let (request, overrides) = input.into_pieces();
        let prepared = materialize(
            Plan {
                config: self,
                request,
                account: self.account.clone(),
                strategy: self.strategy.clone(),
                timeout: self.timeout,
            },
            overrides.account_id.map(|x| x.to_string()),
            overrides.request_strategy,
            overrides.timeout,
            RequestStrategy::fresh_key,
        );
        if prepared.key.as_ref().is_some_and(|k| !valid_header(k.as_str())) {
            return Err("idempotency-key");
        }
        if prepared.plan.account.as_deref().is_some_and(|x| !valid_header(x)) {
            return Err("stripe-account");
        }
        Ok(prepared)
    }
}

fn relative_path(path: &str) -> &str {
    path.trim_start_matches('/')
}

fn materialize(
    defaults: Plan<'_>,
    account: Option<String>,
    strategy: Option<RequestStrategy>,
    timeout: Option<Duration>,
    fresh: impl FnOnce() -> Option<IdempotencyKey>,
) -> PreparedRequest<'_> {
    let plan = resolve(defaults, account, strategy, timeout);
    let key = plan.strategy.select_key(fresh);
    let mut url = plan.config.base.clone();
    url.push_str("/v1/");
    url.push_str(relative_path(plan.request.path.as_str()));
    if let Some(query) = &plan.request.query {
        url.push('?');
        url.push_str(query);
    }
    PreparedRequest { plan, url, key }
}

fn optional_header(value: &Option<String>) -> Option<&str> {
    match value {
        Some(s) => Some(s.as_str()),
        None => None,
    }
}

impl PreparedRequest<'_> {
    /// HTTP method for the native adapter.
    pub fn method(&self) -> StripeMethod {
        self.plan.request.method
    }
    /// Absolute target including the encoded query string.
    pub fn url(&self) -> &str {
        &self.url
    }
    /// Headers, including sensitive values. Do not log them.
    pub fn headers(&self) -> impl Iterator<Item = (&'static str, &str)> {
        self.fields().into_iter().filter_map(|(name, value)| value.map(|v| (name, v)))
    }

    fn fields(&self) -> [(&'static str, Option<&str>); 7] {
        [
            ("authorization", Some(self.plan.config.auth.as_str())),
            ("user-agent", Some(self.plan.config.agent.as_str())),
            ("stripe-version", Some(self.plan.config.version.as_str())),
            ("client-id", optional_header(&self.plan.config.client)),
            ("stripe-account", optional_header(&self.plan.account)),
            (
                "idempotency-key",
                match &self.key {
                    Some(k) => Some(k.as_str()),
                    None => None,
                },
            ),
            (
                "content-type",
                match self.plan.request.body {
                    Some(_) => Some("application/x-www-form-urlencoded"),
                    None => None,
                },
            ),
        ]
    }

    /// The encoded body, if present, for conversion to a replayable native request.
    pub fn body(&self) -> Option<&str> {
        optional_header(&self.plan.request.body)
    }

    /// Consume the plan after converting its method, target and headers.
    pub fn into_parts(self) -> (Option<String>, RequestStrategy, Option<Duration>) {
        (self.plan.request.body, self.plan.strategy, self.plan.timeout)
    }
}

#[test]
fn materialization_preserves_wire_fields_and_selects_once() {
    use std::cell::Cell;

    let config = RequestConfig::new(
        SharedConfigBuilder::new("synthetic").url("https://example.invalid/base/"),
    )
    .unwrap();
    for path in ["", "/", "///customers", "customers/é", "a//b"] {
        for query in [None, Some(""), Some("a=%2B&b=é")] {
            for body in [None, Some(""), Some("a=%25&b=é")] {
                for (strategy, expected) in [
                    (RequestStrategy::Once, None),
                    (
                        RequestStrategy::Idempotent(IdempotencyKey::new("fixed").unwrap()),
                        Some("fixed"),
                    ),
                    (RequestStrategy::Retry(2), Some("generated")),
                    (RequestStrategy::ExponentialBackoff(2), Some("generated")),
                ] {
                    let calls = Cell::new(0);
                    let mut request = RequestBuilder::new(StripeMethod::Post, path);
                    request.query = query.map(str::to_owned);
                    request.body = body.map(str::to_owned);
                    let defaults = Plan {
                        config: &config,
                        request,
                        account: Some("default".into()),
                        strategy: RequestStrategy::Retry(5),
                        timeout: Some(Duration::from_secs(3)),
                    };
                    let prepared = materialize(
                        defaults,
                        Some("override".into()),
                        Some(strategy),
                        Some(Duration::ZERO),
                        || {
                            calls.set(calls.get() + 1);
                            Some(IdempotencyKey::new("generated").unwrap())
                        },
                    );
                    let suffix = query.map_or_else(String::new, |q| format!("?{q}"));
                    assert_eq!(
                        prepared.url(),
                        format!(
                            "https://example.invalid/base/v1/{}{suffix}",
                            path.trim_start_matches('/')
                        )
                    );
                    assert_eq!(prepared.body(), body);
                    for _ in 0..2 {
                        let fields: std::collections::HashMap<_, _> = prepared.headers().collect();
                        assert_eq!(fields["authorization"], "Bearer synthetic");
                        assert_eq!(fields["stripe-account"], "override");
                        assert_eq!(fields.get("idempotency-key").copied(), expected);
                        assert_eq!(fields.contains_key("content-type"), body.is_some());
                    }
                    assert_eq!(calls.get(), i32::from(expected == Some("generated")));
                    let (payload, _, timeout) = prepared.into_parts();
                    assert_eq!(payload.as_deref(), body);
                    assert_eq!(timeout, Some(Duration::ZERO));
                }
            }
        }
    }
}
