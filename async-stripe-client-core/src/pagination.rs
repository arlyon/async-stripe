use std::collections::{HashSet, VecDeque};
use std::fmt;
use std::time::Duration;

use miniserde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use stripe_types::{AsCursorOpt, List, Object, SearchList};

use crate::{
    AccountId, ConfigOverride, CustomizableStripeRequest, RequestBuilder, RequestStrategy,
    StripeBlockingClient, StripeClient, StripeMethod,
};

// Pure decisions; collection storage and parameter encoding stay in the drivers.
enum Action<T> {
    Yield(T),
    Fetch,
    End,
}

fn advance<T>(front: Option<T>, more: bool) -> Action<T> {
    match front {
        Some(item) => Action::Yield(item),
        None if more => Action::Fetch,
        None => Action::End,
    }
}

fn continuation<C>(more: bool, candidate: Option<C>, repeated: bool) -> Option<C> {
    if !more || repeated { None } else { candidate }
}

fn list_edge<T>(backward: bool, first: Option<T>, last: Option<T>) -> Option<T> {
    if backward { first } else { last }
}

#[test]
fn progress_and_order() {
    for more in [false, true] {
        assert!(matches!(advance(Some(7), more), Action::Yield(7)));
        assert_eq!(matches!(advance::<u8>(None, more), Action::Fetch), more);
        for repeated in [false, true] {
            assert_eq!(continuation(more, Some(7), repeated), (more && !repeated).then_some(7));
            assert_eq!(continuation::<u8>(more, None, repeated), None);
        }
    }
    assert_eq!(list_edge(true, Some(1), Some(2)), Some(1));
    assert_eq!(list_edge(false, Some(1), Some(2)), Some(2));
    for candidate in [None, Some(""), Some("old"), Some("new")] {
        let mut pages = ListPaginator::new_search_list(
            "/customers/search",
            serde_json::json!({"page":"old", "query":"keep"}),
        );
        let mut page = SearchList::<String> {
            url: String::new(),
            has_more: true,
            data: Vec::new(),
            next_page: candidate.map(str::to_owned),
            total_count: None,
        };
        pages.advance(&page);
        let more = candidate == Some("new");
        assert_eq!(pages.path.is_some(), more);
        assert_eq!(pages.params["query"], "keep");
        assert_eq!(pages.params["page"], if more { "new" } else { "old" });
        if more {
            page.next_page = Some("old".into());
            pages.advance(&page);
            assert!(pages.path.is_none());
            assert_eq!(pages.params["page"], "new");
        }
    }
}

/// Internal adapter for list and search responses.
#[doc(hidden)]
pub trait PaginableList: Deserialize {
    /// Underlying single element type, e.g. `Account`.
    type Data;

    /// Borrow the cursor key, candidate and continuation flag without consuming the page.
    fn cursor(&self, params: &Value) -> (&'static str, Option<&str>, bool);

    /// Consume the items in response order.
    fn into_data(self) -> Vec<Self::Data>;
}

impl<T> PaginableList for List<T>
where
    T: Object,
    List<T>: Deserialize,
{
    type Data = T;

    fn cursor(&self, params: &Value) -> (&'static str, Option<&str>, bool) {
        let backward = params["ending_before"].is_string();
        let key = if backward { "ending_before" } else { "starting_after" };
        let token = list_edge(backward, self.data.first(), self.data.last())
            .and_then(|item| item.id().as_cursor_opt());
        (key, token, self.has_more)
    }

    fn into_data(self) -> Vec<T> {
        self.data
    }
}

impl<T> PaginableList for SearchList<T>
where
    SearchList<T>: Deserialize,
{
    type Data = T;

    fn cursor(&self, _: &Value) -> (&'static str, Option<&str>, bool) {
        ("page", self.next_page.as_deref(), self.has_more)
    }

    fn into_data(self) -> Vec<T> {
        self.data
    }
}

/// Legacy conversion from a response that no longer has its request parameters.
pub trait PaginationExt {
    /// The underlying pagination type, e.g. `List<T>` or `SearchList<T>`.
    type Data;

    /// Includes the supplied page but cannot recover filters, direction, or request overrides.
    #[deprecated(
        note = "use request.paginate() and next_page or next_page_blocking to preserve request context; for embedded lists use ListPaginator::from_embedded_list"
    )]
    fn into_paginator(self) -> ListPaginator<Self::Data>;
}

impl<T> PaginationExt for List<T>
where
    T: Sync + Send + 'static,
    List<T>: PaginableList,
{
    type Data = List<T>;

    fn into_paginator(self) -> ListPaginator<List<T>> {
        ListPaginator::from_embedded_list(self)
    }
}

impl<T> PaginationExt for SearchList<T>
where
    T: Sync + Send + 'static,
    SearchList<T>: PaginableList,
{
    type Data = SearchList<T>;

    fn into_paginator(self) -> ListPaginator<SearchList<T>> {
        let mut pages = ListPaginator::new(self.url.clone(), Value::Null);
        pages.buffered = Some(self);
        pages
    }
}

/// A lazy pagination session. Start with `request.paginate()` and use the same client
/// throughout. Reading a page consumes it; streams and collectors yield only remaining items.
pub struct ListPaginator<T> {
    path: Option<String>,
    params: Value,
    overrides: ConfigOverride,
    buffered: Option<T>,
    seen: HashSet<String>,
}

// Filters, search expressions and per-request configuration may contain private data.
impl<T> fmt::Debug for ListPaginator<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListPaginator")
            .field("finished", &self.path.is_none())
            .finish_non_exhaustive()
    }
}

impl<T> ListPaginator<SearchList<T>> {
    /// Used by generated search requests.
    #[doc(hidden)]
    pub fn new_search_list(url: impl Into<String>, params: impl Serialize) -> Self {
        Self::new(url.into(), params)
    }
}

impl<T> ListPaginator<List<T>> {
    /// Used by generated list requests.
    #[doc(hidden)]
    pub fn new_list(url: impl Into<String>, params: impl Serialize) -> Self {
        Self::new(url.into(), params)
    }

    /// Start with an embedded list, such as checkout session line items, then follow its
    /// URL forward. The parent request's filters and overrides are not available here;
    /// set any required account, timeout and retry strategy on this paginator.
    pub fn from_embedded_list(list: List<T>) -> Self {
        let mut pages = Self::new(list.url.clone(), Value::Null);
        pages.buffered = Some(list);
        pages
    }
}

impl<T> ListPaginator<T> {
    fn new(url: String, params: impl Serialize) -> Self {
        Self {
            path: Some(url),
            params: serde_json::to_value(params)
                .expect("all Stripe types implement `Serialize` infallibly"),
            overrides: ConfigOverride::new(),
            buffered: None,
            seen: HashSet::new(),
        }
    }

    /// Override the client's account for every subsequent page request.
    pub fn account_id(mut self, account: AccountId) -> Self {
        self.overrides.account_id = Some(account);
        self
    }

    /// Override the client's per-attempt timeout for every subsequent page request.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.overrides.timeout = Some(timeout);
        self
    }

    /// Override the client's retry strategy for every subsequent page request.
    pub fn request_strategy(mut self, strategy: RequestStrategy) -> Self {
        self.overrides.request_strategy = Some(strategy);
        self
    }

    fn request(&self) -> Option<CustomizableStripeRequest<T>> {
        let path = self.path.as_deref()?;
        let path = path.strip_prefix("/v1/").unwrap_or(path).trim_start_matches('/');
        let mut req = RequestBuilder::new(StripeMethod::Get, format!("/{path}"))
            .query(&self.params)
            .customize();
        if let Some(account) = &self.overrides.account_id {
            req = req.account_id(account.clone());
        }
        if let Some(timeout) = self.overrides.timeout {
            req = req.timeout(timeout);
        }
        if let Some(strategy) = &self.overrides.request_strategy {
            req = req.request_strategy(strategy.clone());
        }
        Some(req)
    }
}

impl<T: Sync + Send + 'static + PaginableList> ListPaginator<T> {
    // Advance only after a successful response. A failed or cancelled fetch can be retried
    // without skipping the page. Keep the original path and every non-cursor parameter.
    fn advance(&mut self, page: &T) {
        let (key, token, more) = page.cursor(&self.params);
        let token = token.filter(|value| !value.is_empty());
        if let Some(previous) = self.params[key].as_str() {
            self.seen.insert(previous.to_owned());
        }
        let repeated = token.is_some_and(|value| self.seen.contains(value));
        match continuation(more, token, repeated) {
            Some(value) => self.params[key] = Value::String(value.to_owned()),
            None => self.path = None,
        }
    }

    /// Consume one page, or return `None` when exhausted. An empty search page may
    /// still have a continuation. A subsequent stream starts after this page.
    /// Missing, empty or repeated cursors end the session without altering the returned page.
    ///
    /// # Errors
    /// Returns the request or decoding error without advancing the cursor.
    pub async fn next_page<C: StripeClient>(&mut self, client: &C) -> Result<Option<T>, C::Err> {
        let page = match self.buffered.take() {
            Some(page) => page,
            None => match self.request() {
                Some(req) => req.send(client).await?,
                None => return Ok(None),
            },
        };
        self.advance(&page);
        Ok(Some(page))
    }

    /// Blocking equivalent of [`Self::next_page`].
    ///
    /// # Errors
    /// Returns the request or decoding error without advancing the cursor.
    pub fn next_page_blocking<C: StripeBlockingClient>(
        &mut self,
        client: &C,
    ) -> Result<Option<T>, C::Err> {
        let page = match self.buffered.take() {
            Some(page) => page,
            None => match self.request() {
                Some(req) => req.send_blocking(client)?,
                None => return Ok(None),
            },
        };
        self.advance(&page);
        Ok(Some(page))
    }

    /// Collect all remaining items in response order.
    ///
    /// # Errors
    /// Returns the first request or decoding error.
    pub fn get_all<C: StripeBlockingClient>(mut self, client: &C) -> Result<Vec<T::Data>, C::Err> {
        let mut items = Vec::new();
        while let Some(page) = self.next_page_blocking(client)? {
            items.extend(page.into_data());
        }
        Ok(items)
    }

    /// Lazily yield remaining items in response order. A request error ends the stream.
    pub fn stream<C: StripeClient + Clone>(
        self,
        client: &C,
    ) -> impl futures_util::Stream<Item = Result<T::Data, C::Err>> + Unpin {
        Box::pin(futures_util::stream::try_unfold(
            (self, client.clone(), VecDeque::new()),
            |(mut pages, client, mut items)| async move {
                loop {
                    match advance(items.pop_front(), pages.path.is_some()) {
                        Action::Yield(item) => return Ok(Some((item, (pages, client, items)))),
                        Action::End => return Ok(None),
                        Action::Fetch => {
                            let Some(page) = pages.next_page(&client).await? else {
                                return Ok(None);
                            };
                            items = page.into_data().into();
                        }
                    }
                }
            },
        ))
    }
}
