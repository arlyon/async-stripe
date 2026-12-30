use std::io::ErrorKind;
use std::time::{Duration, Instant};

use attohttpc::{Method, ProxySettingsBuilder, RequestBuilder, Response};
use bytes::Bytes;

use super::{BlockingTransport, PreparedRequest, ResponseHead, StripeMethod, WireRequest};
use crate::{StripeError, retry};

/// Native blocking Attohttpc adapter. Select with `ClientBuilder::blocking_transport(Attohttpc)`.
#[derive(Clone, Copy, Debug)]
pub struct Attohttpc;

fn error(e: attohttpc::Error) -> StripeError {
    match e.kind() {
        attohttpc::ErrorKind::Io(io)
            if matches!(io.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) =>
        {
            StripeError::Timeout
        }
        _ => StripeError::ClientError("attohttpc exchange failed".into()),
    }
}

fn builder(req: &WireRequest) -> Result<RequestBuilder, StripeError> {
    let method = match req.method {
        StripeMethod::Get => Method::GET,
        StripeMethod::Post => Method::POST,
        StripeMethod::Delete => Method::DELETE,
    };
    RequestBuilder::try_new(method, &req.url).map_err(|_| retry::invalid_config("url"))
}

impl BlockingTransport for Attohttpc {
    type Request = WireRequest;
    type Body = Response;

    fn prepare(&self, plan: &PreparedRequest<'_>) -> Result<WireRequest, StripeError> {
        let request = WireRequest::new(plan);
        builder(&request)?;
        Ok(request)
    }

    fn send(
        &self,
        request: WireRequest,
        timeout: Duration,
    ) -> Result<(ResponseHead, Response), StripeError> {
        if timeout.is_zero() {
            return Err(StripeError::Timeout);
        }
        // Attohttpc adds to Instant without checking for overflow.
        let mut http = builder(&request)?
            .follow_redirects(false)
            .proxy_settings(ProxySettingsBuilder::new().build());
        if Instant::now().checked_add(timeout).is_some() {
            http = http.connect_timeout(timeout).read_timeout(timeout).timeout(timeout);
        }
        for (name, value) in request.fields {
            http = http.try_header(name, value).map_err(|_| retry::invalid_config(name))?;
        }
        let response = match request.body {
            Some(data) => http.bytes(data).send(),
            None => http.send(),
        }
        .map_err(error)?;
        let headers = response.headers().iter().map(|(k, v)| (k.as_str(), v.as_bytes()));
        Ok((ResponseHead::new(response.status().as_u16(), headers), response))
    }

    fn read_body(&self, response: Response) -> Result<Bytes, StripeError> {
        // Its Content-Length reader uses Read::take, which accepts early EOF.
        let expected = response
            .headers()
            .get("content-length")
            .and_then(|v| v.to_str().ok()?.parse::<usize>().ok());
        let bytes = response.bytes().map_err(error)?;
        if expected.is_some_and(|n| n != bytes.len()) {
            return Err(StripeError::ClientError("incomplete HTTP body".into()));
        }
        Ok(bytes.into())
    }
}
