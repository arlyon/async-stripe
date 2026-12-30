use std::sync::{Arc, Mutex};

use stripe_client_core::{PreparedRequest, RequestBuilder};

use super::*;

type RecordedRequest = (String, Option<String>);

struct Memory {
    calls: Arc<Mutex<Vec<RecordedRequest>>>,
}

impl Transport for Memory {
    type Request = RecordedRequest;
    type Body = Bytes;
    type Error = StripeError;

    fn prepare(&self, request: &PreparedRequest<'_>) -> Result<Self::Request, Self::Error> {
        let key =
            request.headers().find(|(k, _)| *k == "idempotency-key").map(|(_, v)| v.to_owned());
        Ok((request.url().into(), key))
    }

    async fn send(&self, request: Self::Request) -> Result<(ResponseHead, Bytes), Self::Error> {
        let mut calls = self.calls.lock().unwrap();
        calls.push(request);
        if calls.len() == 1 {
            Ok((ResponseHead::new(400, [("Stripe-Should-Retry", &b"true"[..])]), Bytes::new()))
        } else {
            Ok((ResponseHead::new(200, []), Bytes::from_static(b"true")))
        }
    }

    async fn read_body(&self, body: Bytes) -> Result<Bytes, Self::Error> {
        Ok(body)
    }
}

#[tokio::test]
async fn automatic_key_is_optional_and_stable() {
    let calls = Arc::new(Mutex::default());
    let memory = crate::ClientBuilder::new("synthetic")
        .url("https://example.invalid")
        .transport(Memory { calls: Arc::clone(&calls) })
        .request_strategy(RequestStrategy::Retry(2))
        .build()
        .unwrap();
    assert!(!format!("{memory:?}").contains("synthetic"));
    assert!(
        RequestBuilder::new(StripeMethod::Post, "/test")
            .customize::<bool>()
            .send(&memory)
            .await
            .unwrap()
    );
    let calls = calls.lock().unwrap();
    assert_eq!(calls[0].0, "https://example.invalid/v1/test");
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], calls[1]);
    assert_eq!(calls[0].1.is_some(), cfg!(feature = "uuid"));
}

#[tokio::test(start_paused = true)]
async fn head_and_body_share_one_timeout_and_the_veto_survives() {
    let runtime = Runtime::tokio();
    let result = runtime
        .timed(Some(Duration::from_millis(100)), async {
            tokio::time::sleep(Duration::from_millis(70)).await;
            let head = ResponseHead::new(503, [("Stripe-Should-Retry", &b"false"[..])]);
            Ok((head, async {
                tokio::time::sleep(Duration::from_millis(70)).await;
                Ok(Bytes::new())
            }))
        })
        .await;
    assert_eq!(runtime.now(), Duration::from_millis(100));
    assert!(matches!(
        result.into_event(),
        stripe_client_core::retry::Event::Fatal(Failure::Timeout)
    ));
}

#[tokio::test(start_paused = true)]
async fn late_wake_returns_original_error_without_replay() {
    let count = std::cell::Cell::new(0);
    let request = run(
        RequestStrategy::ExponentialBackoff(3),
        None,
        StripeMethod::Post,
        (),
        "invalid",
        Runtime::tokio(),
        |()| async {
            count.set(count.get() + 1);
            Err::<(ResponseHead, std::future::Ready<Result<Bytes, StripeError>>), _>(
                StripeError::ClientError("lost response".into()),
            )
        },
    );
    tokio::pin!(request);
    tokio::select! {
        biased;
        _ = &mut request => panic!("should still be waiting"),
        _ = tokio::task::yield_now() => {}
    }
    tokio::time::advance(Duration::from_secs(86400)).await;
    assert!(matches!(request.await, Err(StripeError::ClientError(e)) if e == "lost response"));
    assert_eq!(count.get(), 1);
}
