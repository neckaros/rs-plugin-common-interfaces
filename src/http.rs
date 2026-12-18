//! An HTTP call a plugin asks the Redseat server to make for it, through the
//! `rs_http_request` host function, and its answer.
//!
//! The server makes the call itself: a header may have several values, cookies are kept
//! across the redirects of one call, and for a site the plugin declares in its
//! [`crate::PluginInformation::domains`], the server adds the session a person stored
//! for it (its cookies and the exact user agent of the browser that passed its check).
//! The plugin never sees that session.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};

/// A call to make. Built with [`RsHttpRequest::get`] or [`RsHttpRequest::new`].
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsHttpRequest {
    /// `GET` when empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub method: String,
    pub url: String,
    /// In order, a name given several times sending each value. The request's own
    /// cookies (a `Cookie` header) win over a session's for the same name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<(String, String)>,
    /// The body's bytes, in standard base64 ([`RsHttpRequest::body`] sets it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Redirects are not followed: the redirect itself is the answer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_redirect: bool,
}

impl RsHttpRequest {
    pub fn new(method: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            method: method.into(),
            url: url.into(),
            ..Default::default()
        }
    }

    pub fn get(url: impl Into<String>) -> Self {
        Self::new("GET", url)
    }

    /// With the header `name: value` added (after those of the same name).
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// With `body` as its body.
    pub fn body(mut self, body: impl AsRef<[u8]>) -> Self {
        self.body = Some(STANDARD.encode(body));
        self
    }
}

/// What the site answered, whatever its status, or why the call got no answer
/// ([`RsHttpResponse::error`]).
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsHttpResponse {
    /// 0 when the call got no answer.
    pub status: u16,
    /// The link that answered, once redirects were followed.
    pub url: String,
    /// In order, a name answered several times (`Set-Cookie`) listed each time.
    #[serde(default)]
    pub headers: Vec<(String, String)>,
    /// The body's bytes, in standard base64 ([`RsHttpResponse::bytes`] reads them).
    #[serde(default)]
    pub body: String,
    /// Why the call got no answer (status 0): an invalid request, a network failure, a
    /// timeout, too many redirects, a body over the server's limit. A plugin answers it
    /// as it would a failed request of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl RsHttpResponse {
    /// A call that got no answer, for `error`.
    pub fn failed(url: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            error: Some(error.into()),
            ..Default::default()
        }
    }

    /// The first value of the header `name`, of any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(header, _)| header.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// Every value of the header `name`, of any case, in order.
    pub fn headers_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.headers
            .iter()
            .filter(move |(header, _)| header.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The body's bytes: none when its base64 is not valid.
    pub fn bytes(&self) -> Vec<u8> {
        STANDARD.decode(&self.body).unwrap_or_default()
    }

    /// The body as text, invalid UTF-8 replaced.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes()).into_owned()
    }

    /// The body read as JSON.
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_slice(&self.bytes())
    }

    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_writes_only_what_it_has() {
        let request = RsHttpRequest::get("https://a.example/");
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"method":"GET","url":"https://a.example/"}"#
        );
        let request = RsHttpRequest::new("POST", "https://a.example/")
            .header("Accept", "a")
            .header("Accept", "b")
            .body("{}");
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"method":"POST","url":"https://a.example/","headers":[["Accept","a"],["Accept","b"]],"body":"e30="}"#
        );
        let read: RsHttpRequest = serde_json::from_str(r#"{"url":"https://a.example/"}"#).unwrap();
        assert_eq!(read.method, "");
        assert!(!read.no_redirect);
    }

    #[test]
    fn a_response_reads_its_headers_and_body() {
        let response: RsHttpResponse = serde_json::from_str(
            r#"{"status":200,"url":"https://a.example/","headers":[["Set-Cookie","a=1"],["set-cookie","b=2"],["Content-Type","application/json"]],"body":"eyJhIjoxfQ=="}"#,
        )
        .unwrap();
        assert!(response.is_success());
        assert_eq!(response.header("content-type"), Some("application/json"));
        assert_eq!(
            response.headers_named("SET-COOKIE").collect::<Vec<_>>(),
            ["a=1", "b=2"]
        );
        assert_eq!(response.text(), r#"{"a":1}"#);
        let json: serde_json::Value = response.json().unwrap();
        assert_eq!(json["a"], 1);
    }

    #[test]
    fn a_call_without_answer_says_why() {
        let response = RsHttpResponse::failed("https://a.example/", "timed out");
        assert_eq!(response.status, 0);
        assert!(!response.is_success());
        assert_eq!(
            serde_json::to_string(&response).unwrap(),
            r#"{"status":0,"url":"https://a.example/","headers":[],"body":"","error":"timed out"}"#
        );
        let answered: RsHttpResponse =
            serde_json::from_str(r#"{"status":204,"url":"https://a.example/"}"#).unwrap();
        assert_eq!(answered.error, None);
    }
}
