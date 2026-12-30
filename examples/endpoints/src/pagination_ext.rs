#![allow(unused_variables, dead_code)]

//! Embedded pagination
//! ===================
//!
//! Start with an embedded list and fetch the rest using the list URL,
//! as with checkout session line items.

use std::str::FromStr;

use futures_util::TryStreamExt;
use stripe::{Client, ListPaginator, StripeError};
use stripe_checkout::{CheckoutSessionId, checkout_session::RetrieveCheckoutSession};

pub async fn print_all_line_items(client: &Client, session_id: &str) -> Result<(), StripeError> {
    // Retrieve the session, expanding line_items
    let session =
        RetrieveCheckoutSession::new(CheckoutSessionId::from_str(session_id).expect("infallible"))
            .expand(["line_items".to_string()])
            .send(client)
            .await?;

    if let Some(line_items_list) = session.line_items {
        // Yield the embedded items first, then fetch subsequent pages.
        // An embedded list does not inherit overrides from its parent.
        // For a connected account, set .account_id(...) on the paginator.
        let pages = ListPaginator::from_embedded_list(line_items_list);
        let mut stream = pages.stream(client);

        while let Some(item) = stream.try_next().await? {
            println!("Line item: {:?}", item.description);
        }
    }

    Ok(())
}
