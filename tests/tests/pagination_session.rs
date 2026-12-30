//! Exercise the generated builders and both drivers without a network or Stripe mock.
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use futures_util::{StreamExt, TryStreamExt};
use serde_json::{Value, json};
use stripe::{ListPaginator, RequestStrategy, StripeError};
use stripe_client_core::{
    CustomizedStripeRequest, StripeBlockingClient, StripeClient, StripeMethod,
};
use stripe_core::customer::{ListCustomer, SearchCustomer};
use stripe_types::List;

#[derive(Clone)]
struct Script {
    pages: Arc<Mutex<VecDeque<Value>>>,
    queries: Arc<Mutex<Vec<String>>>,
    path: &'static str,
}

impl Script {
    fn new(path: &'static str, pages: Vec<Value>) -> Self {
        Self { path, pages: Arc::new(Mutex::new(pages.into())), queries: Arc::default() }
    }
}

impl StripeBlockingClient for Script {
    type Err = StripeError;

    fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        let (request, config) = input.into_pieces();
        assert!(matches!(request.method, StripeMethod::Get));
        assert_eq!(request.path, self.path);
        assert_eq!(config.account_id.unwrap().as_str(), "acct_custom");
        assert_eq!(config.timeout, Some(Duration::from_secs(3)));
        assert!(matches!(config.request_strategy, Some(RequestStrategy::Retry(2))));
        self.queries.lock().unwrap().push(request.query.unwrap());
        let page = self.pages.lock().unwrap().pop_front().expect("unexpected extra fetch");
        Ok(Bytes::from(serde_json::to_vec(&page).unwrap()))
    }
}

impl StripeClient for Script {
    type Err = StripeError;
    async fn execute(&self, input: CustomizedStripeRequest) -> Result<Bytes, Self::Err> {
        StripeBlockingClient::execute(self, input)
    }
}

fn configure<T>(pages: ListPaginator<T>) -> ListPaginator<T> {
    pages
        .account_id("acct_custom".parse().unwrap())
        .timeout(Duration::from_secs(3))
        .request_strategy(RequestStrategy::Retry(2))
}

fn page(ids: &[&str], more: bool) -> Value {
    let data: Vec<_> = ids
        .iter()
        .map(|id| {
            json!({
                "object":"customer", "id":id, "created":1, "livemode":false
            })
        })
        .collect();
    json!({"object":"list", "url":"/v1/customers", "has_more":more, "data":data})
}

#[tokio::test]
async fn list_resume_preserves_direction_filters_and_overrides() {
    for backward in [true, false] {
        for blocking in [true, false] {
            let client = Script::new(
                "/customers",
                vec![page(&["cus_first", "cus_last"], true), page(&["cus_end"], false)],
            );
            let req = ListCustomer::new()
                .email("test@example.invalid")
                .limit(2)
                .expand(vec!["data.tax_ids".into()]);
            let req = if backward {
                req.ending_before("cus_initial")
            } else {
                req.starting_after("cus_initial")
            };
            let mut pages = configure(req.paginate());
            assert!(client.queries.lock().unwrap().is_empty());
            let first = if blocking {
                pages.next_page_blocking(&client)
            } else {
                pages.next_page(&client).await
            }
            .unwrap()
            .unwrap();
            assert_eq!(first.data.len(), 2);
            assert_eq!(client.queries.lock().unwrap().len(), 1);
            let rest = if blocking {
                pages.get_all(&client)
            } else {
                pages.stream(&client).try_collect().await
            }
            .unwrap();
            assert_eq!(rest.len(), 1);
            assert_eq!(rest[0].id.as_str(), "cus_end");
            let queries = client.queries.lock().unwrap();
            assert_eq!(queries.len(), 2);
            let (key, cursor, forbidden) = if backward {
                ("ending_before", "cus_first", "starting_after")
            } else {
                ("starting_after", "cus_last", "ending_before")
            };
            for (query, expected) in queries.iter().zip(["cus_initial", cursor]) {
                let params: Value = serde_qs::from_str(query).unwrap();
                assert_eq!(params[key], expected);
                assert!(params.get(forbidden).is_none());
                assert_eq!(params["email"], "test@example.invalid");
                assert_eq!(params["limit"], "2");
                assert_eq!(params["expand"][0], "data.tax_ids");
            }
        }
    }
}

#[tokio::test]
async fn search_preserves_query_and_page_metadata_through_empty_pages() {
    for blocking in [true, false] {
        let search_page = |ids: &[&str], token: &str| {
            let mut p = page(ids, true);
            p["object"] = json!("search_result");
            p["url"] = json!("/v1/customers/search");
            p["next_page"] = json!(token);
            p["total_count"] = json!(3);
            p
        };
        let client = Script::new(
            "/customers/search",
            vec![
                search_page(&["cus_first"], "p1"),
                search_page(&[], "p2"),
                search_page(&["cus_second", "cus_third"], "p0"),
            ],
        );
        let mut pages = configure(SearchCustomer::new("name:'x'").page("p0").limit(2).paginate());
        let first = if blocking {
            pages.next_page_blocking(&client)
        } else {
            pages.next_page(&client).await
        }
        .unwrap()
        .unwrap();
        assert_eq!(first.next_page.as_deref(), Some("p1"));
        assert_eq!(first.total_count, Some(3));
        let rest = if blocking {
            pages.get_all(&client)
        } else {
            pages.stream(&client).try_collect().await
        }
        .unwrap();
        assert_eq!(
            rest.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
            ["cus_second", "cus_third"]
        );
        let queries = client.queries.lock().unwrap();
        assert_eq!(queries.len(), 3);
        for (query, cursor) in queries.iter().zip(["p0", "p1", "p2"]) {
            let fields: HashMap<String, String> = serde_qs::from_str(query).unwrap();
            assert_eq!(fields["page"], cursor);
            assert_eq!(fields["query"], "name:'x'");
            assert_eq!(fields["limit"], "2");
        }
    }
}

#[test]
fn unusable_or_terminal_search_cursors_stop_after_the_current_page() {
    for (more, token) in [(true, None), (true, Some("")), (false, Some("unused"))] {
        let mut response = page(&["cus_only"], more);
        response["object"] = json!("search_result");
        response["url"] = json!("/v1/customers/search");
        response["next_page"] = json!(token);
        let client = Script::new("/customers/search", vec![response]);
        let mut pages = configure(SearchCustomer::new("name:'x'").paginate());
        let first = pages.next_page_blocking(&client).unwrap().unwrap();
        assert_eq!(first.next_page.as_deref(), token);
        assert_eq!(first.data.len(), 1);
        assert!(pages.next_page_blocking(&client).unwrap().is_none());
        assert_eq!(client.queries.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn errors_do_not_advance_manual_pages_and_exhaustion_is_sticky() {
    let client = Script::new("/customers", vec![Value::Null, page(&[], false)]);
    let mut pages = configure(ListCustomer::new().limit(1).paginate());
    assert!(pages.next_page(&client).await.is_err());
    assert!(pages.next_page_blocking(&client).unwrap().unwrap().data.is_empty());
    assert!(pages.next_page(&client).await.unwrap().is_none());
    assert!(pages.next_page_blocking(&client).unwrap().is_none());
    let queries = client.queries.lock().unwrap();
    assert_eq!(queries.len(), 2);
    assert_eq!(queries[0], queries[1]);
}

#[tokio::test]
async fn embedded_list_yields_buffer_before_fetch_and_stream_stops_on_error() {
    let embedded: List<stripe_core::Customer> =
        miniserde::json::from_str(&page(&["cus_first"], true).to_string()).unwrap();
    let client = Script::new("/customers", vec![Value::Null]);
    let mut stream = configure(ListPaginator::from_embedded_list(embedded)).stream(&client);
    assert_eq!(stream.try_next().await.unwrap().unwrap().id.as_str(), "cus_first");
    assert!(client.queries.lock().unwrap().is_empty());
    assert!(stream.next().await.unwrap().is_err());
    assert!(stream.next().await.is_none());
    assert_eq!(*client.queries.lock().unwrap(), ["starting_after=cus_first"]);
}
