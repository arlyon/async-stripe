//! Offline conformance checks through generated methods and the real transports.
use std::time::Duration;

use futures_util::{StreamExt, TryStreamExt};
use serde_json::{Value, json};
use stripe::{
    AccountId, ApplicationId, ClientBuilder, IdempotencyKey, RequestStrategy, StripeError,
    StripeRequest,
};
use stripe_core::customer::{CreateCustomer, ListCustomer, SearchCustomer};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TIMEOUT: Duration = Duration::from_secs(10);

fn client(server: &MockServer) -> stripe::Client {
    ClientBuilder::new("synthetic").url(server.uri()).timeout(TIMEOUT).build().unwrap()
}

fn customer(id: &str) -> Value {
    json!({"object":"customer", "id":id, "created":1, "livemode":false})
}

async fn page(server: &MockServer, url: &str, body: Value) {
    Mock::given(method("GET"))
        .and(path(url))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .up_to_n_times(1)
        .expect(1)
        .mount(server)
        .await;
}

async fn search_script() -> MockServer {
    let server = MockServer::start().await;
    let url = "/v1/customers/search";
    for (ids, token) in [(vec!["cus_a", "cus_b"], "a+/="), (vec![], "b"), (vec!["cus_c"], "a+/=")] {
        page(
            &server,
            url,
            json!({"object":"search_result", "url":url, "has_more":true,
            "next_page":token, "data":ids.into_iter().map(customer).collect::<Vec<_>>() }),
        )
        .await;
    }
    server
}

#[tokio::test]
async fn empty_search_pages_and_cycles_match_on_all_drivers() {
    for driver in 0..3 {
        let server = search_script().await;
        let url = server.uri();
        let paginator = SearchCustomer::new("name:'A & B'").limit(2).paginate();
        let items = match driver {
            0 => paginator.stream(&client(&server)).try_collect::<Vec<_>>().await.unwrap(),
            1 => paginator
                .stream(
                    &stripe::async_std::ClientBuilder::new("synthetic")
                        .url(url)
                        .timeout(TIMEOUT)
                        .build()
                        .unwrap(),
                )
                .try_collect::<Vec<_>>()
                .await
                .unwrap(),
            _ => tokio::task::spawn_blocking(move || {
                let client = ClientBuilder::new("synthetic").url(url).build_sync().unwrap();
                paginator.get_all(&client).unwrap()
            })
            .await
            .unwrap(),
        };
        assert_eq!(
            items.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
            ["cus_a", "cus_b", "cus_c"]
        );
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 3);
        for (req, expected) in requests.iter().zip([None, Some("a+/="), Some("b")]) {
            let query: std::collections::HashMap<_, _> = req.url.query_pairs().collect();
            assert_eq!(query["query"], "name:'A & B'");
            assert_eq!(query["limit"], "2");
            assert_eq!(query.get("page").map(|s| s.as_ref()), expected);
            assert!(!query.contains_key("starting_after"));
        }
    }
}

#[tokio::test]
async fn backward_lists_are_lazy_and_stop_at_repeated_cursor() {
    let server = MockServer::start().await;
    let url = "/v1/customers";
    for ids in [vec!["cus_a", "cus_b"], vec!["cus_a"]] {
        page(
            &server,
            url,
            json!({"object":"list", "url":url, "has_more":true,
            "data":ids.into_iter().map(customer).collect::<Vec<_>>() }),
        )
        .await;
    }
    let client = client(&server);
    let mut stream =
        ListCustomer::new().ending_before("cus_initial").limit(2).paginate().stream(&client);
    assert!(server.received_requests().await.unwrap().is_empty());
    for expected in ["cus_a", "cus_b"] {
        assert_eq!(stream.try_next().await.unwrap().unwrap().id.as_str(), expected);
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
    assert_eq!(stream.try_next().await.unwrap().unwrap().id.as_str(), "cus_a");
    assert!(stream.next().await.is_none());
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for (req, expected) in requests.iter().zip(["cus_initial", "cus_a"]) {
        let query: std::collections::HashMap<_, _> = req.url.query_pairs().collect();
        assert_eq!(query["ending_before"], expected);
        assert!(!query.contains_key("starting_after"));
    }
}

#[tokio::test]
async fn missing_or_empty_token_stops_after_current_page() {
    for next in [Value::Null, json!("")] {
        let server = MockServer::start().await;
        let url = "/v1/customers/search";
        page(&server, url, json!({"object":"search_result","url":url,"has_more":true,"next_page":next,"data":[customer("cus_one")]})).await;
        let client = client(&server);
        let items: Vec<_> =
            SearchCustomer::new("name:'A'").paginate().stream(&client).try_collect().await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn later_page_error_is_emitted_once() {
    let server = MockServer::start().await;
    let url = "/v1/customers";
    page(
        &server,
        url,
        json!({"object":"list","url":url,"has_more":true,"data":[customer("cus_one")]}),
    )
    .await;
    Mock::given(method("GET"))
        .and(path(url))
        .respond_with(ResponseTemplate::new(400).set_body_json(
            json!({"error":{"type":"invalid_request_error","message":"bad cursor"}}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    let mut stream = ListCustomer::new().paginate().stream(&client);
    assert!(stream.try_next().await.unwrap().is_some());
    assert!(matches!(stream.next().await, Some(Err(StripeError::Stripe(_, 400)))));
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn pagination_retries_only_the_failed_page_on_both_transports() {
    for surf in [false, true] {
        let server = MockServer::start().await;
        let url = "/v1/customers";
        page(
            &server,
            url,
            json!({"object":"list", "url":url, "has_more":true, "data":[customer("cus_one")]}),
        )
        .await;
        Mock::given(method("GET"))
            .and(path(url))
            .respond_with(
                ResponseTemplate::new(400)
                    .insert_header("Stripe-Should-Retry", "true")
                    .set_body_string("{}"),
            )
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
        page(
            &server,
            url,
            json!({"object":"list", "url":url, "has_more":false, "data":[customer("cus_two")]}),
        )
        .await;
        let pages = ListCustomer::new().limit(1).paginate();
        let items: Vec<_> = if surf {
            let client = stripe::async_std::ClientBuilder::new("synthetic")
                .url(server.uri())
                .timeout(TIMEOUT)
                .request_strategy(RequestStrategy::Retry(2))
                .build()
                .unwrap();
            pages.stream(&client).try_collect().await.unwrap()
        } else {
            let client = ClientBuilder::new("synthetic")
                .url(server.uri())
                .timeout(TIMEOUT)
                .request_strategy(RequestStrategy::Retry(2))
                .build()
                .unwrap();
            pages.stream(&client).try_collect().await.unwrap()
        };
        assert_eq!(items.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cus_one", "cus_two"]);
        let sent = server.received_requests().await.unwrap();
        assert_eq!(sent.len(), 3);
        assert_ne!(sent[0].url, sent[1].url);
        assert_eq!(sent[1].url, sent[2].url);
        assert_eq!(sent[1].headers["idempotency-key"], sent[2].headers["idempotency-key"]);
    }
}

#[tokio::test]
async fn prepared_requests_match_across_transports() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/proxy/v1/customers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(customer("cus_result")))
        .expect(2)
        .mount(&server)
        .await;
    let base = format!("{}/proxy/", server.uri());
    let build = || {
        CreateCustomer::new()
            .name("雪 + &")
            .customize()
            .account_id(AccountId::from("acct_override".to_owned()))
            .request_strategy(RequestStrategy::Idempotent(
                IdempotencyKey::new("test-fixed").unwrap(),
            ))
    };
    let hyper = ClientBuilder::new("synthetic")
        .timeout(TIMEOUT)
        .url(&base)
        .client_id(ApplicationId::from("app_test".to_owned()))
        .account_id(AccountId::from("acct_default".to_owned()))
        .request_strategy(RequestStrategy::Retry(0))
        .build()
        .unwrap();
    let surf = stripe::async_std::ClientBuilder::new("synthetic")
        .timeout(TIMEOUT)
        .url(&base)
        .client_id(ApplicationId::from("app_test".to_owned()))
        .account_id(AccountId::from("acct_default".to_owned()))
        .request_strategy(RequestStrategy::Retry(0))
        .build()
        .unwrap();
    build().send(&hyper).await.unwrap();
    build().send(&surf).await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].body, requests[1].body);
    for req in requests {
        assert_eq!(req.headers["stripe-account"], "acct_override");
        assert_eq!(req.headers["client-id"], "app_test");
        assert_eq!(req.headers["idempotency-key"], "test-fixed");
        assert_eq!(req.headers["authorization"], "Bearer synthetic");
        assert_eq!(req.headers["stripe-version"], stripe_client_core::VERSION.as_str());
        assert_eq!(req.headers["content-type"], "application/x-www-form-urlencoded");
    }
}
