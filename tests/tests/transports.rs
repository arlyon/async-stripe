//! Every backend runs the same generated SDK requests against loopback peers.
use std::time::Duration;

use futures_util::TryStreamExt;
use serde_json::json;
use stripe::{ClientBuilder, RequestStrategy, StripeError, StripeRequest};
use stripe_client_core::{StripeBlockingClient, StripeClient};
use stripe_core::customer::{CreateCustomer, SearchCustomer};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn script() -> MockServer {
    let server = MockServer::start().await;
    let error = json!({"error":{"type":"invalid_request_error","message":"stop"}});
    let customer = json!({"object":"customer", "id":"cus_ok", "created":1, "livemode":false});
    for reply in [
        ResponseTemplate::new(400)
            .insert_header("stripe-should-retry", "true")
            .set_body_json(&error),
        ResponseTemplate::new(200).set_body_json(&customer),
        ResponseTemplate::new(503)
            .append_header("stripe-should-retry", "true")
            .append_header("stripe-should-retry", "false")
            .set_body_json(&error),
        ResponseTemplate::new(307)
            .insert_header("location", format!("{}/trap", server.uri()))
            .set_body_json(&error),
    ] {
        Mock::given(method("POST"))
            .and(path("/v1/customers"))
            .respond_with(reply)
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    for (more, token, data) in [(true, Some("x+/="), vec![]), (false, None, vec![customer])] {
        Mock::given(method("GET"))
            .and(path("/v1/customers/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "object":"search_result", "url":"/v1/customers/search", "has_more":more,
                "next_page":token,"data":data
            })))
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    server
}

async fn verify(server: &MockServer) {
    let calls = server.received_requests().await.unwrap();
    assert_eq!(calls.len(), 6, "unexpected redirect or native retry");
    for call in &calls {
        assert_eq!(call.headers["authorization"], "Bearer synthetic");
        assert_eq!(call.headers["stripe-version"], stripe_client_core::VERSION.as_str());
    }
    assert_eq!(calls[0].body, b"name=A%2BB");
    assert_eq!(calls[0].body, calls[1].body);
    let key = &calls[0].headers["idempotency-key"];
    assert!(!key.is_empty());
    assert_eq!(key, calls[1].headers["idempotency-key"]);
    assert_ne!(key, calls[2].headers["idempotency-key"]);
    for (request, page) in calls[4..].iter().zip([None, Some("x+/=")]) {
        let params: std::collections::HashMap<_, _> = request.url.query_pairs().collect();
        assert_eq!(params["query"], "name:'x'");
        assert_eq!(params.get("page").map(|s| s.as_ref()), page);
        assert_eq!(request.headers["stripe-account"], "acct_override");
    }
}

async fn conformance<C: StripeClient<Err = StripeError> + Clone>(make: impl Fn(String) -> C) {
    let server = script().await;
    let client = make(server.uri());
    let customer = CreateCustomer::new().name("A+B").send(&client).await.unwrap();
    assert_eq!(customer.id.as_str(), "cus_ok");
    for status in [503, 307] {
        let err = CreateCustomer::new().send(&client).await.unwrap_err();
        assert!(matches!(err, StripeError::Stripe(_, s) if s == status), "{err:?}");
    }
    let data: Vec<_> = SearchCustomer::new("name:'x'")
        .paginate()
        .account_id("acct_override".parse().unwrap())
        .stream(&client)
        .try_collect()
        .await
        .unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0].id.as_str(), "cus_ok");
    verify(&server).await;

    // A connection closed before response headers must not cause an invisible
    // second POST under Once. Closing after a veto must also stop Retry(2).
    for (head, stall) in [
        ("", false),
        ("HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\n{", false),
        ("HTTP/1.1 503 Busy\r\nStripe-Should-Retry: false\r\nContent-Length: 9\r\n\r\n{", false),
        (
            "HTTP/1.1 503 Busy\r\nStripe-Should-Retry: false\r\nStripe-Should-Retry: true\r\nContent-Length: 9\r\n\r\n{",
            true,
        ),
    ] {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client = make(format!("http://{}", listener.local_addr().unwrap()));
        let strategy =
            if head.is_empty() { RequestStrategy::Once } else { RequestStrategy::Retry(2) };
        let request = CreateCustomer::new().name("one").customize().request_strategy(strategy);
        let request = if stall { request.timeout(Duration::from_secs(2)) } else { request };
        let mut observed = false;
        let peer = async {
            let mut socket = BufReader::new(listener.accept().await.unwrap().0);
            let mut line = String::new();
            while line != "\r\n" {
                line.clear();
                assert_ne!(socket.read_line(&mut line).await.unwrap(), 0);
            }
            let mut body = [0; 8];
            socket.read_exact(&mut body).await.unwrap();
            assert_eq!(&body, b"name=one");
            socket.get_mut().write_all(head.as_bytes()).await.unwrap();
            if !stall {
                drop(socket);
            }
            observed = true;
            listener.accept().await.unwrap();
            panic!("unexpected automatic replay");
        };
        tokio::select! {
            result = request.send(&client) => {
                if stall {
                    assert!(matches!(result, Err(StripeError::Timeout)), "{result:?}");
                } else {
                    assert!(matches!(result, Err(StripeError::ClientError(_))), "{result:?}");
                }
            },
            () = peer => unreachable!(),
            _ = tokio::time::sleep(Duration::from_secs(15)) => panic!("client hung"),
        }
        assert!(observed);
    }

    let slow = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(5)))
        .mount(&slow)
        .await;
    let client = make(slow.uri());
    let result = CreateCustomer::new()
        .customize()
        .request_strategy(RequestStrategy::Once)
        .timeout(Duration::from_millis(500))
        .send(&client)
        .await;
    assert!(matches!(result, Err(StripeError::Timeout)));
    assert_eq!(slow.received_requests().await.unwrap().len(), 1);
    // Drop the request only after the mock has actually observed the second POST.
    let received = async {
        while slow.received_requests().await.unwrap().len() < 2 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::select! {
        result = CreateCustomer::new().customize().send(&client) => panic!("unexpected completion: {result:?}"),
        () = received => (),
        _ = tokio::time::sleep(Duration::from_secs(10)) => panic!("POST not received"),
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(slow.received_requests().await.unwrap().len(), 2);
}

async fn blocking<C: StripeBlockingClient<Err = StripeError>>(
    make: impl FnOnce(String) -> C + Send + 'static,
) {
    let server = script().await;
    let url = server.uri();
    tokio::task::spawn_blocking(move || {
        let client = make(url);
        let customer = CreateCustomer::new().name("A+B").send_blocking(&client).unwrap();
        assert_eq!(customer.id.as_str(), "cus_ok");
        for status in [503, 307] {
            let err = CreateCustomer::new().send_blocking(&client).unwrap_err();
            assert!(matches!(err, StripeError::Stripe(_, s) if s == status), "{err:?}");
        }
        let data = SearchCustomer::new("name:'x'")
            .paginate()
            .account_id("acct_override".parse().unwrap())
            .get_all(&client)
            .unwrap();
        assert_eq!(data.len(), 1);
        assert_eq!(data[0].id.as_str(), "cus_ok");
    })
    .await
    .unwrap();
    verify(&server).await;
}

#[cfg(feature = "isahc")]
#[tokio::test]
async fn isahc() {
    conformance(|url| {
        builder(url).transport(stripe::transport::Isahc::new().unwrap()).build().unwrap()
    })
    .await;
}

#[cfg(feature = "isahc")]
#[tokio::test]
async fn isahc_blocking() {
    blocking(|url| {
        builder(url).transport(stripe::transport::Isahc::new().unwrap()).build_sync().unwrap()
    })
    .await;
}

fn builder(url: String) -> ClientBuilder {
    ClientBuilder::new("synthetic").url(url).request_strategy(RequestStrategy::Retry(2))
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn reqwest() {
    conformance(|url| {
        builder(url).transport(stripe::transport::Reqwest::new().unwrap()).build().unwrap()
    })
    .await;
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn reqwest_blocking() {
    blocking(|url| {
        builder(url).transport(stripe::transport::Reqwest::new().unwrap()).build_sync().unwrap()
    })
    .await;
}

#[cfg(feature = "ureq")]
#[tokio::test]
async fn ureq() {
    blocking(|url| {
        builder(url).blocking_transport(stripe::transport::Ureq::new()).build_sync().unwrap()
    })
    .await;
}

#[cfg(feature = "awc")]
#[actix_rt::test]
async fn awc() {
    conformance(|url| builder(url).awc().unwrap()).await;
}

#[cfg(feature = "awc")]
#[test]
fn awc_requires_actix() {
    assert!(matches!(
        builder("https://example.invalid".into()).awc(),
        Err(StripeError::ConfigError(_))
    ));
}

#[cfg(feature = "attohttpc")]
#[tokio::test]
async fn attohttpc() {
    blocking(|url| {
        builder(url).blocking_transport(stripe::transport::Attohttpc).build_sync().unwrap()
    })
    .await;
}

#[cfg(feature = "attohttpc")]
#[tokio::test]
async fn attohttpc_interrupted_body_and_deadline() {
    interrupted(stripe::transport::Attohttpc).await;
}

#[cfg(feature = "ureq")]
#[tokio::test]
async fn ureq_interrupted_body_and_deadline() {
    interrupted(stripe::transport::Ureq::new()).await;
}

#[cfg(any(feature = "ureq", feature = "attohttpc"))]
async fn interrupted<T: stripe::transport::BlockingTransport + Clone + Send + 'static>(backend: T) {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    for (status, stall) in [(200, false), (503, false), (503, true)] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let backend = backend.clone();
        let send = tokio::task::spawn_blocking(move || {
            let client = builder(url)
                .blocking_transport(backend)
                .timeout(Duration::from_secs(10))
                .build_sync()
                .unwrap();
            CreateCustomer::new()
                .name("one")
                .customize()
                .timeout(Duration::from_secs(2))
                .send_blocking(&client)
        });
        let mut responded = false;
        let peer = async {
            let mut socket = BufReader::new(listener.accept().await.unwrap().0);
            let mut line = String::new();
            while line != "\r\n" {
                line.clear();
                assert_ne!(socket.read_line(&mut line).await.unwrap(), 0);
            }
            let mut body = [0; 8];
            socket.read_exact(&mut body).await.unwrap();
            assert_eq!(&body, b"name=one");
            let hint = if status == 503 { "Stripe-Should-Retry: false\r\n" } else { "" };
            let head = format!("HTTP/1.1 {status} Test\r\n{hint}Content-Length: 9\r\n\r\n{{");
            // Each stage fits the override separately, but their sum must not.
            if stall {
                tokio::time::sleep(Duration::from_millis(1200)).await;
            }
            socket.get_mut().write_all(head.as_bytes()).await.unwrap();
            responded = true;
            if !stall {
                drop(socket);
            }
            tokio::select! {
                _ = listener.accept() => panic!("unexpected blocking replay"),
                _ = tokio::time::sleep(Duration::from_millis(1500)), if stall => panic!("body received a second timeout budget"),
            }
        };
        let result = tokio::select! {
            result = send => result.unwrap(),
            () = peer => unreachable!(),
            _ = tokio::time::sleep(Duration::from_secs(6)) => panic!("request override not honored"),
        };
        assert!(responded);
        if stall {
            assert!(matches!(result, Err(StripeError::Timeout)), "{result:?}");
        } else {
            assert!(matches!(result, Err(StripeError::ClientError(_))), "{result:?}");
        }
    }
}

#[tokio::test]
async fn hyper() {
    conformance(|url| builder(url).build().unwrap()).await;
}

#[tokio::test]
async fn hyper_blocking() {
    blocking(|url| builder(url).build_sync().unwrap()).await;
}

#[tokio::test]
async fn surf() {
    conformance(|url| {
        stripe::async_std::ClientBuilder::new("synthetic")
            .url(url)
            .request_strategy(RequestStrategy::Retry(2))
            .build()
            .unwrap()
    })
    .await;
}
