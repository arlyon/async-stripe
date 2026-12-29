//! In-memory transport: run identical finite scripts through both pagination drivers.
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use futures_util::TryStreamExt;
use serde_json::json;
use stripe::StripeError;
use stripe_client_core::{
    AccountId, CustomizedStripeRequest, IdempotencyKey, RequestBuilder, RequestConfig,
    RequestStrategy, SharedConfigBuilder, StripeBlockingClient, StripeClient, StripeMethod,
};
use stripe_core::customer::SearchCustomer;

#[derive(Clone)]
struct Script {
    responses: Arc<Mutex<VecDeque<Bytes>>>,
    requests: Arc<Mutex<Vec<String>>>,
}

impl Script {
    fn new(data: VecDeque<Bytes>) -> Self {
        Self { responses: Arc::new(Mutex::new(data)), requests: Arc::default() }
    }
}

impl StripeBlockingClient for Script {
    type Err = StripeError;
    fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        let config = RequestConfig::new(SharedConfigBuilder::new("synthetic")).unwrap();
        let request = config.prepare(input).unwrap();
        assert!(matches!(request.method(), StripeMethod::Get));
        self.requests.lock().unwrap().push(request.url().into());
        Ok(self.responses.lock().unwrap().pop_front().expect("unexpected extra fetch"))
    }
}
impl StripeClient for Script {
    type Err = StripeError;
    async fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        StripeBlockingClient::execute(self, input)
    }
}

#[tokio::test]
async fn all_short_search_traces_agree() {
    // Four pages, zero through two items each; final pages may still carry a token.
    for script in 0..81 {
        let mut expected = Vec::new();
        let mut pages = VecDeque::new();
        for page in 0..4 {
            let mut data = Vec::new();
            for i in 0..(script / 3u32.pow(page)) % 3 {
                let id = format!("cus_{page}_{i}");
                data.push(json!({"id":id, "object":"customer", "created":1, "livemode":false}));
                expected.push(id);
            }
            pages.push_back(Bytes::from(
                serde_json::to_vec(&json!({
                    "object":"search_result", "url":"/v1/customers/search", "has_more":page<3,
                    "next_page":format!("p{}",page+1), "data":data
                }))
                .unwrap(),
            ));
        }
        let blocking = Script::new(pages.clone());
        let asynchronous = Script::new(pages);
        let query = || SearchCustomer::new("name:'x'").limit(2).page("p0").paginate();
        let left = query().get_all(&blocking).unwrap();
        let right: Vec<_> = query().stream(&asynchronous).try_collect().await.unwrap();
        for items in [left, right] {
            assert_eq!(
                items.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(),
                expected,
                "script {script}"
            );
        }
        let requests = blocking.requests.lock().unwrap();
        assert_eq!(requests.len(), 4);
        assert_eq!(*requests, *asynchronous.requests.lock().unwrap());
        for (i, target) in requests.iter().enumerate() {
            let (base, encoded) = target.split_once('?').unwrap();
            assert_eq!(base, "https://api.stripe.com/v1/customers/search");
            let fields: HashMap<String, String> = serde_qs::from_str(encoded).unwrap();
            assert_eq!(fields["query"], "name:'x'");
            assert_eq!(fields["page"], format!("p{i}"));
            assert_eq!(fields["limit"], "2");
        }
    }
}

struct Inspect(RequestConfig);
impl StripeBlockingClient for Inspect {
    type Err = StripeError;
    fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        let request = self.0.prepare(input).map_err(|e| StripeError::ConfigError(e.into()))?;
        for sensitive in ["synthetic", "private", "fixed", "acct_"] {
            assert!(!format!("{:?} {request:?}", self.0).contains(sensitive));
        }
        let headers: HashMap<_, _> = request.headers().collect();
        assert_eq!(headers["stripe-version"], stripe_client_core::VERSION.as_str());
        let method = request.method();
        let custom = matches!(method, StripeMethod::Post);
        assert_eq!(headers["stripe-account"], if custom { "acct_custom" } else { "acct_default" });
        assert_eq!(headers.contains_key("content-type"), custom);
        assert_eq!(headers.get("idempotency-key").copied(), custom.then_some("fixed"));
        assert_eq!(request.url(), "https://example.invalid/prefix/v1/private?q=a%2Bb");
        let (body, strategy, timeout) = request.into_parts();
        assert_eq!(timeout, Some(Duration::from_secs(if custom { 0 } else { 10 })));
        assert_eq!(body.as_deref(), custom.then_some("name=private"));
        assert_eq!(matches!(strategy, RequestStrategy::Idempotent(_)), custom);
        Ok(Bytes::from_static(b"true"))
    }
}

#[test]
fn overrides_are_local_and_diagnostics_redact_headers_and_payloads() {
    let client = Inspect(
        RequestConfig::new(
            SharedConfigBuilder::new("synthetic")
                .url("https://example.invalid/prefix/")
                .account_id(AccountId::from("acct_default".to_owned()))
                .timeout(Duration::from_secs(10)),
        )
        .unwrap(),
    );
    let build = |m| RequestBuilder::new(m, "/private").query(&json!({"q":"a+b"}));
    build(StripeMethod::Post)
        .form(&json!({"name":"private"}))
        .customize::<bool>()
        .request_strategy(RequestStrategy::Idempotent(IdempotencyKey::new("fixed").unwrap()))
        .account_id(AccountId::from("acct_custom".to_owned()))
        .timeout(Duration::ZERO)
        .send_blocking(&client)
        .unwrap();
    for method in [StripeMethod::Get, StripeMethod::Delete] {
        build(method).customize::<bool>().send_blocking(&client).unwrap();
    }
    let bad = build(StripeMethod::Post)
        .customize::<bool>()
        .request_strategy(RequestStrategy::Idempotent(IdempotencyKey::new("bad\r\nkey").unwrap()))
        .send_blocking(&client);
    assert!(matches!(bad, Err(StripeError::ConfigError(_))));
    assert!(RequestConfig::new(SharedConfigBuilder::new("bad\nsecret")).is_err());
    for url in [
        "https://",
        "https://u:p@example.invalid",
        "https://example.invalid?q=1",
        "https://example.invalid/#frag",
    ] {
        assert!(RequestConfig::new(SharedConfigBuilder::new("synthetic").url(url)).is_err());
    }
}
