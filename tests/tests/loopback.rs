//! Generated methods through Hyper and Surf, without stripe-mock or API access.
use std::collections::HashMap;
use std::time::Duration;

use futures_util::TryStreamExt;
use serde_json::{Value, json};
use stripe::{Client, ClientBuilder, IdempotencyKey, RequestStrategy, StripeError, StripeRequest};
use stripe_core::customer::{CreateCustomer, ListCustomer};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::time::Instant;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(url: String, strategy: RequestStrategy) -> Client {
    ClientBuilder::new("synthetic").url(url).request_strategy(strategy).build().unwrap()
}

fn customer(id: &str) -> Value {
    json!({"object":"customer", "id":id, "created":1, "livemode":false})
}

fn error(status: u16, message: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({"error":{
        "type":"invalid_request_error", "code":"parameter_invalid_empty",
        "param":"name", "message":message
    }}))
}

async fn post_script(responses: Vec<ResponseTemplate>) -> MockServer {
    let server = MockServer::start().await;
    for response in responses {
        Mock::given(method("POST"))
            .and(path("/v1/customers"))
            .respond_with(response)
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    server
}

#[tokio::test(start_paused = true)]
async fn backoff_replays_encoded_form_with_one_identity() {
    let server = post_script(vec![
        error(429, "busy"),
        error(503, "busy"),
        ResponseTemplate::new(200).set_body_json(customer("cus_ok")),
    ])
    .await;
    let client = client(server.uri(), RequestStrategy::ExponentialBackoff(3));
    let start = Instant::now();
    let result = CreateCustomer::new()
        .name("A & B")
        .metadata(HashMap::from([("note".into(), "x+y".into())]))
        .send(&client)
        .await
        .unwrap();
    assert_eq!(result.id.as_str(), "cus_ok");
    assert_eq!(start.elapsed(), Duration::from_secs(3));
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 3);
    let first = &requests[0];
    assert_eq!(first.headers["authorization"], "Bearer synthetic");
    assert_eq!(first.headers["content-type"], "application/x-www-form-urlencoded");
    assert_eq!(first.headers["stripe-version"], stripe_client_core::VERSION.as_str());
    assert!(!first.headers["idempotency-key"].is_empty());
    let body = std::str::from_utf8(&first.body).unwrap();
    assert!(body.contains("metadata[note]=x%2By"), "{body}");
    let decoded: Value = serde_qs::from_str(body).unwrap();
    assert_eq!(decoded, json!({"name":"A & B", "metadata":{"note":"x+y"}}));
    for request in &requests[1..] {
        assert_eq!(request.headers["idempotency-key"], first.headers["idempotency-key"]);
        assert_eq!(request.body, first.body);
    }
}

#[tokio::test(start_paused = true)]
async fn first_attempt_is_immediate_and_zero_sends_nothing() {
    for limit in [0, 1] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/customers"))
            .respond_with(ResponseTemplate::new(200).set_body_json(customer("cus_one")))
            .mount(&server)
            .await;
        let client = client(server.uri(), RequestStrategy::ExponentialBackoff(limit));
        let start = Instant::now();
        let result = CreateCustomer::new().send(&client).await;
        assert_eq!(start.elapsed(), Duration::ZERO);
        assert_eq!(server.received_requests().await.unwrap().len(), limit as usize);
        if limit == 0 {
            assert!(matches!(result, Err(StripeError::ClientError(_))));
        } else {
            assert_eq!(result.unwrap().id.as_str(), "cus_one");
        }
    }
}

#[tokio::test(start_paused = true)]
async fn terminal_rejection_and_exhaustion_return_last_api_error() {
    for (status, replies) in [
        (400, vec![error(400, "final")]),
        (500, vec![error(500, "final").insert_header("stripe-should-retry", "false")]),
        (503, vec![error(500, "first"), error(503, "final")]),
    ] {
        let count = replies.len();
        let server = post_script(replies).await;
        let client = client(server.uri(), RequestStrategy::ExponentialBackoff(2));
        let start = Instant::now();
        let err = CreateCustomer::new().send(&client).await.unwrap_err();
        let expected_wait = if count == 1 { Duration::ZERO } else { Duration::from_secs(1) };
        assert_eq!(start.elapsed(), expected_wait);
        let StripeError::Stripe(api, actual) = err else { panic!("{err:?}") };
        assert_eq!(actual, status);
        assert_eq!(api.type_.as_str(), "invalid_request_error");
        assert_eq!(api.code.unwrap().as_str(), "parameter_invalid_empty");
        assert_eq!(api.param.as_deref(), Some("name"));
        assert_eq!(api.message.as_deref(), Some("final"));
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), count);
        assert_eq!(
            requests[0].headers["idempotency-key"],
            requests[count - 1].headers["idempotency-key"]
        );
    }
}

#[tokio::test]
async fn surf_retries_424_but_respects_explicit_idempotent_override() {
    let server = post_script(vec![
        error(424, "dependency failed"),
        ResponseTemplate::new(200).set_body_json(customer("cus_recovered")),
        error(424, "once only"),
    ])
    .await;
    let client = stripe::async_std::ClientBuilder::new("synthetic")
        .url(server.uri())
        .request_strategy(RequestStrategy::Retry(2))
        .build()
        .unwrap();
    let result = CreateCustomer::new().name("Replay").send(&client).await.unwrap();
    assert_eq!(result.id.as_str(), "cus_recovered");
    let key = IdempotencyKey::new("fixed-identity").unwrap();
    let result = CreateCustomer::new()
        .customize()
        .request_strategy(RequestStrategy::Idempotent(key))
        .send(&client)
        .await;
    assert!(matches!(result, Err(StripeError::Stripe(_, 424))), "{result:?}");
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].body, b"name=Replay");
    assert_eq!(requests[1].body, requests[0].body);
    assert_eq!(requests[1].headers["idempotency-key"], requests[0].headers["idempotency-key"]);
    assert_eq!(requests[2].headers["idempotency-key"], "fixed-identity");
}

#[tokio::test]
async fn interrupted_post_never_replays_a_veto_or_known_success() {
    for surf in [false, true] {
        for (status, headers, stall) in [
            (200, "", false),
            (200, "Stripe-Should-Retry: true\r\n", true),
            (400, "Stripe-Should-Retry: false\r\n", false),
            (503, "Stripe-Should-Retry: true\r\nStRiPe-ShOuLd-ReTrY: false\r\n", false),
            (503, "Stripe-Should-Retry: false\r\n", true),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let send = async {
                let request = CreateCustomer::new()
                    .name("synthetic")
                    .customize()
                    .request_strategy(RequestStrategy::Retry(2));
                // Only stalled bodies should race a timeout. A truncated body must
                // surface EOF even on a busy test runner.
                let request = if stall { request.timeout(Duration::from_secs(2)) } else { request };
                if surf {
                    request
                        .send(
                            &stripe::async_std::ClientBuilder::new("synthetic")
                                .url(url)
                                .build()
                                .unwrap(),
                        )
                        .await
                } else {
                    request.send(&client(url, RequestStrategy::Once)).await
                }
            };
            let mut responded = false;
            let peer = async {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut reader = BufReader::new(&mut socket);
                let mut line = String::new();
                reader.read_line(&mut line).await.unwrap();
                assert!(line.starts_with("POST /v1/customers"));
                while line != "\r\n" {
                    line.clear();
                    assert_ne!(reader.read_line(&mut line).await.unwrap(), 0);
                }
                let mut body = [0; b"name=synthetic".len()];
                reader.read_exact(&mut body).await.unwrap();
                assert_eq!(&body, b"name=synthetic");
                let head = format!(
                    "HTTP/1.1 {status} Test\r\n{headers}Content-Length: 50\r\nConnection: close\r\n\r\n{{"
                );
                socket.write_all(head.as_bytes()).await.unwrap();
                responded = true;
                if !stall {
                    drop(socket);
                }
                // Hold a stalled body open until the client times out; any replay is a failure.
                listener.accept().await.unwrap();
                panic!("replayed POST: surf={surf}, status={status}, stall={stall}");
            };
            let result = tokio::select! {
                result = send => result,
                () = peer => unreachable!(),
                _ = tokio::time::sleep(Duration::from_secs(15)) => panic!("client hung"),
            };
            assert!(responded, "no response sent: surf={surf}, status={status}, stall={stall}");
            if stall {
                assert!(matches!(result, Err(StripeError::Timeout)), "{result:?}");
            } else {
                assert!(matches!(result, Err(StripeError::ClientError(_))), "{result:?}");
            }
        }
    }
}

#[tokio::test]
async fn incomplete_failed_response_without_guidance_is_retried_then_reported() {
    // Wiremock always completes responses. Close mid-body after receiving each GET instead.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client =
        client(format!("http://{}", listener.local_addr().unwrap()), RequestStrategy::Retry(2));
    let peer = async {
        let mut keys = Vec::new();
        for _ in 0..2 {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut lines = BufReader::new(&mut socket).lines();
            assert!(lines.next_line().await.unwrap().unwrap().starts_with("GET /v1/customers"));
            while let Some(line) = lines.next_line().await.unwrap() {
                if line.is_empty() {
                    break;
                }
                let (name, value) = line.split_once(':').unwrap();
                if name.eq_ignore_ascii_case("idempotency-key") {
                    assert!(!value.trim().is_empty());
                    keys.push(value.trim().to_owned());
                }
            }
            socket.write_all(b"HTTP/1.1 503 Busy\r\nContent-Length: 50\r\n\r\n{").await.unwrap();
        }
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0], keys[1]);
    };
    let request = ListCustomer::new();
    let (result, ()) = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::join!(request.send(&client), peer)
    })
    .await
    .unwrap();
    assert!(matches!(result, Err(StripeError::ClientError(_))));
}

#[tokio::test]
async fn http_error_then_broken_body_then_recovery_reuses_identity() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client =
        client(format!("http://{}", listener.local_addr().unwrap()), RequestStrategy::Retry(3));
    let peer = async {
        let mut identity = None;
        for (status, body, missing) in [
            ("503 Busy", "{}".to_owned(), 0),
            ("400 Bad Request", "{".to_owned(), 12),
            ("200 OK", json!({"object":"list", "url":"/v1/customers", "has_more":false, "data":[customer("cus_recovered")]}).to_string(), 0),
        ] {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut lines = BufReader::new(&mut socket).lines();
            let path = lines.next_line().await.unwrap().unwrap();
            assert!(path.starts_with("GET /v1/customers"));
            let mut key = None;
            while let Some(line) = lines.next_line().await.unwrap() {
                if line.is_empty() { break; }
                let (name, value) = line.split_once(':').unwrap();
                if name.eq_ignore_ascii_case("idempotency-key") { key = Some(value.trim().to_owned()); }
            }
            let key = key.unwrap();
            assert!(!key.is_empty());
            let current = (path, key);
            assert_eq!(&current, identity.get_or_insert_with(|| current.clone()));
            let response = format!("HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len() + missing);
            socket.write_all(response.as_bytes()).await.unwrap();
        }
    };
    let request = ListCustomer::new().limit(2);
    let (result, ()) = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::join!(request.send(&client), peer)
    })
    .await
    .unwrap();
    assert_eq!(result.unwrap().data[0].id.as_str(), "cus_recovered");
}

#[tokio::test]
async fn pagination_preserves_filters_and_decodes_both_expansion_forms() {
    let server = MockServer::start().await;
    let mut first = customer("cus_a");
    first["test_clock"] = json!("clock_1");
    let mut last = customer("cus_b");
    last["test_clock"] = json!({"object":"test_helpers.test_clock", "id":"clock_1", "created":1,
        "deletes_after":3,"frozen_time":2,"livemode":false,"status":"ready","status_details":{}});
    for (item, more) in [(first, true), (last, false)] {
        Mock::given(method("GET"))
            .and(path("/v1/customers"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "object":"list", "data":[item], "has_more":more, "url":"/v1/customers"
            })))
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = client(server.uri(), RequestStrategy::Once);
    let items: Vec<_> = ListCustomer::new()
        .limit(1)
        .email("a+b@example.invalid")
        .paginate()
        .stream(&client)
        .try_collect()
        .await
        .unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id.as_str(), "cus_a");
    let a = items[0].test_clock.as_ref().unwrap();
    let b = items[1].test_clock.as_ref().unwrap();
    assert!(!a.is_object());
    assert_eq!(a.id().as_str(), "clock_1");
    assert_eq!(b.as_object().unwrap().id, *a.id());
    assert_eq!(items[1].id.as_str(), "cus_b");
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for (index, request) in requests.iter().enumerate() {
        let query: HashMap<_, _> = request.url.query_pairs().collect();
        assert_eq!(query["limit"], "1");
        assert_eq!(query["email"], "a+b@example.invalid");
        assert_eq!(
            query.get("starting_after").map(|s| s.as_ref()),
            (index == 1).then_some("cus_a")
        );
    }
}

// To compare with Lean, set RETRY_ORACLE to the absolute path of the output of
// `lean --run verification/Retry.lean http`.
#[tokio::test(start_paused = true)]
async fn exhaustive_three_response_scripts() {
    let mut observations = String::new();
    for i in 0..64 {
        let statuses = [i, i / 4, i / 16].map(|digit| [200, 429, 400, 500][digit % 4]);
        let count = statuses.iter().position(|&s| s != 429 && s != 400).map_or(3, |j| j + 1);
        let replies = statuses[..count]
            .iter()
            .map(|&s| match s {
                200 => ResponseTemplate::new(200).set_body_json(customer("cus_ok")),
                400 => error(s, "override").insert_header("stripe-should-retry", "true"),
                500 => error(s, "veto").insert_header("stripe-should-retry", "false"),
                _ => error(s, "busy"),
            })
            .collect();
        let server = post_script(replies).await;
        let client = client(server.uri(), RequestStrategy::ExponentialBackoff(3));
        let start = Instant::now();
        let result = CreateCustomer::new().send(&client).await;
        let elapsed = start.elapsed();
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), count, "script {i}");
        assert_eq!(elapsed, Duration::from_secs([0, 1, 3][count - 1]), "script {i}");
        let key = &requests[0].headers["idempotency-key"];
        assert!(requests.iter().all(|r| r.headers["idempotency-key"] == *key));
        match result {
            Ok(c) => {
                assert_eq!(statuses[count - 1], 200);
                assert_eq!(c.id.as_str(), "cus_ok");
            }
            Err(StripeError::Stripe(_, s)) => assert_eq!(s, statuses[count - 1]),
            other => panic!("script {i}: {other:?}"),
        }
        observations.push_str(&format!("{i} {} {}\n", requests.len(), elapsed.as_secs()));
    }
    if let Some(path) = std::env::var_os("RETRY_ORACLE") {
        assert_eq!(observations, std::fs::read_to_string(path).unwrap());
    }
}

#[tokio::test]
async fn seeded_page_and_response_fuzz() {
    let mut state = 943u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state >> 8
    };
    for case in 0..64 {
        let server = MockServer::start().await;
        let pages = 1 + next() % 4;
        let mut ids = Vec::new();
        let mut cursors = Vec::new();
        for page in 0..pages {
            cursors.push(ids.last().cloned());
            let mut data = Vec::new();
            for _ in 0..1 + next() % 4 {
                let id = format!("cus_{}_{}", ids.len(), next());
                data.push(customer(&id));
                ids.push(id);
            }
            Mock::given(method("GET"))
                .and(path("/v1/customers"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "object":"list", "data":data, "has_more":page+1<pages, "url":"/v1/customers"
                })))
                .up_to_n_times(1)
                .expect(1)
                .mount(&server)
                .await;
        }
        let sdk = client(server.uri(), RequestStrategy::Once);
        let items: Vec<_> =
            ListCustomer::new().paginate().stream(&sdk).try_collect().await.unwrap();
        assert_eq!(items.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ids, "case {case}");
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), cursors.len());
        for (request, cursor) in requests.iter().zip(cursors) {
            let actual = request
                .url
                .query_pairs()
                .find(|(k, _)| k == "starting_after")
                .map(|(_, v)| v.into_owned());
            assert_eq!(actual, cursor, "case {case}");
        }
        let mut value = customer(&format!("cus_{}", next()));
        value["name"] = json!(["雪", "\"\\", "\n", "&+"][next() as usize % 4]);
        let mut bytes = serde_json::to_vec(&value).unwrap();
        if case % 2 == 0 {
            bytes.truncate(next() as usize % bytes.len());
        } else {
            let index = next() as usize % bytes.len();
            bytes[index] = 0;
        }
        assert!(serde_json::from_slice::<Value>(&bytes).is_err());
        let bad =
            post_script(vec![ResponseTemplate::new(200).set_body_raw(bytes, "application/json")])
                .await;
        let result =
            CreateCustomer::new().send(&client(bad.uri(), RequestStrategy::Retry(2))).await;
        assert!(matches!(result, Err(StripeError::JSONDeserialize(_))), "case {case}: {result:?}");
        assert_eq!(bad.received_requests().await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn malformed_or_incomplete_success_is_not_retried() {
    for body in ["{", r#"{"object":"customer","id":"cus_incomplete"}"#] {
        let server =
            post_script(vec![ResponseTemplate::new(200).set_body_raw(body, "application/json")])
                .await;
        let client = client(server.uri(), RequestStrategy::Retry(2));
        let result = CreateCustomer::new().send(&client).await;
        assert!(matches!(result, Err(StripeError::JSONDeserialize(_))), "{result:?}");
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}
