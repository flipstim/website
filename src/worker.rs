// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The entry point of the Cloudflare Worker. The module is only compiled for WebAssembly.
use tower_service::Service;

/// Every request of the Worker goes through the axum router of [`crate::router_with`], with the
/// latest version of each game, read from GitHub (see [`crate::releases`]).
///
/// The request arrives as a [`worker::Request`] and becomes an HTTP request here, not in the
/// `fetch` macro: the macro answers a request it cannot convert with a bare 500, without the
/// security headers. A request whose address `http::Uri` refuses, such as a path with a raw `<`,
/// gets [`crate::bad_request`] instead.
///
/// The versions are read here, before the router, because the requests of the Worker to GitHub
/// cannot cross threads, and the handlers of axum must be able to.
#[worker::event(fetch)]
async fn fetch(
    request: worker::Request,
    env: worker::Env,
    _ctx: worker::Context,
) -> worker::Result<axum::http::Response<axum::body::Body>> {
    let Ok(request) = worker::HttpRequest::try_from(request) else {
        return Ok(crate::bad_request().await);
    };
    // Optional: without it, GitHub answers fewer requests (see crate::releases).
    let token = env
        .secret("GITHUB_TOKEN")
        .ok()
        .map(|secret| secret.to_string());
    let versions = crate::releases::latest(token.as_deref()).await;
    Ok(crate::router_with(versions).call(request).await?)
}
