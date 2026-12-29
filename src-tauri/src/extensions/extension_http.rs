// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use reqwest::Method;

use super::http::{
    is_blocked_target_error, read_response_bytes_with_limit, BlockedTargetError,
    DeclaredHostResolver, HttpRetryError, HTTP_USER_AGENT,
};
use super::manifest_permissions::load_extension_http_allowed_hosts;
use super::security::{
    authorize_extension_caller, url_matches_host_allowlist, validate_extension_http_url,
    BLOCKED_TARGET_MESSAGE,
};
use super::types::{
    ExtensionHttpResponsePayload, MAX_EXTENSION_HTTP_REQUEST_BYTES,
    MAX_EXTENSION_HTTP_RESPONSE_BYTES,
};

const DEFAULT_EXTENSION_HTTP_TIMEOUT_MS: u64 = 30_000;
const MAX_EXTENSION_HTTP_TIMEOUT_MS: u64 = 120_000;

const BLOCKED_REQUEST_HEADERS: &[&str] = &["cookie", "host", "content-length"];

const MAX_EXTENSION_HTTP_REDIRECTS: usize = 5;

/// A redirect policy belongs to its client, so each allowlist needs its own client.
static EXTENSION_HTTP_CLIENTS: OnceLock<Mutex<HashMap<Vec<String>, reqwest::Client>>> =
    OnceLock::new();

fn declared_hosts_redirect_policy(allowed_hosts: Vec<String>) -> reqwest::redirect::Policy {
    let redirect_limit = reqwest::redirect::Policy::limited(MAX_EXTENSION_HTTP_REDIRECTS);

    reqwest::redirect::Policy::custom(move |attempt| {
        if !url_matches_host_allowlist(attempt.url(), &allowed_hosts) {
            return attempt.error(BlockedTargetError);
        }

        redirect_limit.redirect(attempt)
    })
}

fn build_extension_http_client(allowed_hosts: &[String]) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .dns_resolver(Arc::new(DeclaredHostResolver))
        .redirect(declared_hosts_redirect_policy(allowed_hosts.to_vec()))
        .user_agent(HTTP_USER_AGENT)
        .build()
        .map_err(|error| format!("Failed to create HTTP client: {}", error))
}

fn extension_http_client(allowed_hosts: &[String]) -> Result<reqwest::Client, String> {
    let mut clients = EXTENSION_HTTP_CLIENTS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .map_err(|error| format!("Failed to access HTTP clients: {}", error))?;

    if let Some(client) = clients.get(allowed_hosts) {
        return Ok(client.clone());
    }

    let client = build_extension_http_client(allowed_hosts)?;
    clients.insert(allowed_hosts.to_vec(), client.clone());
    Ok(client)
}

fn describe_request_error(error: reqwest::Error) -> String {
    if is_blocked_target_error(&error) {
        return BLOCKED_TARGET_MESSAGE.to_string();
    }

    format!("HTTP request failed: {}", error)
}

fn parse_http_method(method: Option<&str>) -> Result<Method, String> {
    match method.unwrap_or("GET").trim().to_ascii_uppercase().as_str() {
        "GET" => Ok(Method::GET),
        "POST" => Ok(Method::POST),
        "PUT" => Ok(Method::PUT),
        "PATCH" => Ok(Method::PATCH),
        "DELETE" => Ok(Method::DELETE),
        "HEAD" => Ok(Method::HEAD),
        unsupported_method => Err(format!("Unsupported HTTP method: {}", unsupported_method)),
    }
}

fn is_blocked_request_header(header_name: &str) -> bool {
    let normalized_name = header_name.trim().to_ascii_lowercase();
    BLOCKED_REQUEST_HEADERS
        .iter()
        .any(|blocked_header| *blocked_header == normalized_name)
}

fn collect_response_headers(response: &reqwest::Response) -> HashMap<String, String> {
    response
        .headers()
        .iter()
        .filter_map(|(header_name, header_value)| {
            header_value
                .to_str()
                .ok()
                .map(|value| (header_name.as_str().to_string(), value.to_string()))
        })
        .collect()
}

fn map_http_retry_error(error: HttpRetryError) -> String {
    error.into_message()
}

fn ensure_request_body_within_limit(body: &[u8]) -> Result<(), String> {
    if body.len() as u64 > MAX_EXTENSION_HTTP_REQUEST_BYTES {
        return Err(format!(
            "HTTP request body exceeds maximum size of {} bytes",
            MAX_EXTENSION_HTTP_REQUEST_BYTES
        ));
    }

    Ok(())
}

pub async fn extension_http_request(
    app_handle: tauri::AppHandle,
    extension_id: String,
    url: String,
    method: Option<String>,
    headers: Option<HashMap<String, String>>,
    body: Option<Vec<u8>>,
    timeout_ms: Option<u64>,
    caller_extension_id: Option<String>,
) -> Result<ExtensionHttpResponsePayload, String> {
    authorize_extension_caller(caller_extension_id.as_deref(), &extension_id)?;

    let allowed_hosts = load_extension_http_allowed_hosts(&app_handle, &extension_id)?;
    let validated_url = validate_extension_http_url(&url, Some(allowed_hosts.as_slice()))?;
    let request_method = parse_http_method(method.as_deref())?;
    let timeout = timeout_ms
        .unwrap_or(DEFAULT_EXTENSION_HTTP_TIMEOUT_MS)
        .clamp(1, MAX_EXTENSION_HTTP_TIMEOUT_MS);

    let client = extension_http_client(&allowed_hosts)?;
    let mut request_builder = client
        .request(request_method, validated_url)
        .timeout(Duration::from_millis(timeout));

    if let Some(request_headers) = headers {
        for (header_name, header_value) in request_headers {
            if is_blocked_request_header(&header_name) {
                return Err(format!("Request header '{}' is not allowed", header_name));
            }

            request_builder = request_builder.header(header_name, header_value);
        }
    }

    if let Some(request_body) = body {
        ensure_request_body_within_limit(&request_body)?;
        request_builder = request_builder.body(request_body);
    }

    let response = request_builder
        .send()
        .await
        .map_err(describe_request_error)?;

    let status = response.status().as_u16();
    let response_headers = collect_response_headers(&response);
    let response_body = read_response_bytes_with_limit(
        response,
        MAX_EXTENSION_HTTP_RESPONSE_BYTES,
        "HTTP response body",
    )
    .await
    .map_err(map_http_retry_error)?;

    Ok(ExtensionHttpResponsePayload {
        ok: (200..300).contains(&status),
        status,
        headers: response_headers,
        body: response_body,
    })
}

#[cfg(test)]
mod tests {
    use super::super::http::test_server::{ok_response, redirect_response, spawn_http_server};
    use super::{
        build_extension_http_client, describe_request_error, ensure_request_body_within_limit,
        Duration, BLOCKED_TARGET_MESSAGE, MAX_EXTENSION_HTTP_REQUEST_BYTES,
    };

    #[tokio::test]
    async fn redirect_to_undeclared_host_is_never_requested() {
        let undeclared_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let undeclared_port = undeclared_listener.local_addr().unwrap().port();
        undeclared_listener.set_nonblocking(true).unwrap();
        let declared_port = spawn_http_server(redirect_response(&format!(
            "http://127.0.0.1:{undeclared_port}/"
        )));
        let client = build_extension_http_client(&["http://localhost:*".to_string()]).unwrap();

        let error = client
            .get(format!("http://localhost:{declared_port}/"))
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .expect_err("the redirect must be blocked");

        assert_eq!(describe_request_error(error), BLOCKED_TARGET_MESSAGE);
        assert_eq!(
            undeclared_listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }

    #[tokio::test]
    async fn redirect_to_declared_host_is_followed() {
        let target_port = spawn_http_server(ok_response("target"));
        let declared_port = spawn_http_server(redirect_response(&format!(
            "http://127.0.0.1:{target_port}/"
        )));
        let client = build_extension_http_client(&[
            "http://localhost:*".to_string(),
            format!("http://127.0.0.1:{target_port}"),
        ])
        .unwrap();

        let response = client
            .get(format!("http://localhost:{declared_port}/"))
            .send()
            .await
            .unwrap();

        assert_eq!(response.text().await.unwrap(), "target");
    }

    #[test]
    fn rejects_oversized_request_body() {
        let oversized_body = vec![0_u8; MAX_EXTENSION_HTTP_REQUEST_BYTES as usize + 1];
        let error = ensure_request_body_within_limit(&oversized_body).unwrap_err();
        assert!(error.contains("HTTP request body exceeds maximum size"));
    }

    #[test]
    fn allows_request_body_within_limit() {
        let body = vec![0_u8; MAX_EXTENSION_HTTP_REQUEST_BYTES as usize];
        assert!(ensure_request_body_within_limit(&body).is_ok());
    }
}
