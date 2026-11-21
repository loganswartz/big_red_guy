use std::collections::HashMap;

use anyhow::Result;
use regex::Regex;
use tera::{Error, Function, Kwargs, State, TeraResult, Value as TeraValue};
use url::form_urlencoded::byte_serialize;

use crate::config::AppConfig;

/// Generate a frontend URL.
pub fn frontend_url(path: &str, query: Option<HashMap<String, String>>) -> Result<String> {
    let config = AppConfig::get()?;

    // start with the protocol and hostname
    let mut uri = String::from("http");
    if config.https {
        uri.push('s')
    }
    uri.push_str("://");
    uri.push_str(&config.hostname);

    // add port, base URL, and path
    if config.public_port != 80 && config.public_port != 443 {
        uri.push_str(&format!(":{}", config.public_port));
    }
    uri.push_str(&config.base_url);
    uri.push_str(&format!("/{}", path));

    // add the query string if present
    if let Some(map) = query {
        let query_string = map
            .iter()
            .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
            .collect::<Vec<String>>()
            .join("&");

        uri.push_str(&format!("?{}", query_string));
    }

    // collapse any double slashes to single slashes
    // (except for the double slashes in the protocol)
    let collapsed_uri = Regex::new(r"([^:])(//+)").unwrap().replace_all(&uri, "$1/");

    Ok(collapsed_uri.to_string())
}

fn url_encode(input: &str) -> String {
    byte_serialize(input.as_bytes()).collect::<String>()
}

/// A Tera wrapper around `frontend_url`.
pub struct TeraUrlFor {}

impl TeraUrlFor {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for TeraUrlFor {
    fn default() -> Self {
        Self::new()
    }
}

impl Function<TeraResult<TeraValue>> for TeraUrlFor {
    fn call(&self, kwargs: Kwargs, _: &State) -> TeraResult<TeraValue> {
        let value: Option<String> = kwargs.get("path")?;
        let Some(path) = value else {
            return Err(Error::message("Missing path argument"));
        };

        match frontend_url(&path, None) {
            Ok(url) => Ok(TeraValue::from(url)),
            Err(e) => Err(Error::message(e.to_string())),
        }
    }

    fn is_safe(&self) -> bool {
        true
    }
}
