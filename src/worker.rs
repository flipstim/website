// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The entry point of the Cloudflare Worker. The module is only compiled for WebAssembly.
use axum::{
    body::{Body, to_bytes},
    http::{Response, StatusCode},
};
use tower_service::Service;

/// Every request that reaches the Worker goes through the axum router of [`crate::router_with`],
/// with the latest known version of each game (see [`crate::releases`]), the films aside
/// ([`film`]). Cloudflare answers the other files of `public/` without running it.
///
/// The request arrives as a [`worker::Request`] and becomes an HTTP request here, not in the
/// `fetch` macro: the macro answers a request it cannot convert with a bare 500, without the
/// security headers. A request whose address `http::Uri` refuses, such as a path with a raw `<`,
/// gets [`crate::bad_request`] instead.
///
/// The versions are given here, before the router, because what the Worker reads from its cache
/// and from GitHub cannot cross threads, and the handlers of axum must be able to.
#[worker::event(fetch)]
async fn fetch(
    request: worker::Request,
    env: worker::Env,
    context: worker::Context,
) -> worker::Result<Response<Body>> {
    let Ok(request) = worker::HttpRequest::try_from(request) else {
        return Ok(crate::bad_request().await);
    };
    if request.uri().path().starts_with(crate::range::FILMS)
        && let Some(film) = film(&request, &env).await?
    {
        return Ok(film);
    }
    // Optional: without it, GitHub answers fewer requests (see crate::releases).
    let token = env
        .secret("GITHUB_TOKEN")
        .ok()
        .map(|secret| secret.to_string());
    let versions = crate::releases::latest(&context, token).await;
    Ok(crate::router_with(versions).call(request).await?)
}

/// The film a request asks for, or the part of it its `Range` names (see [`crate::range`]), read
/// from the files Cloudflare serves. `None` when there is no such file: the router then answers.
async fn film(
    request: &worker::HttpRequest,
    env: &worker::Env,
) -> worker::Result<Option<Response<Body>>> {
    let answer = env
        .assets("ASSETS")?
        .fetch(request.uri().to_string(), None)
        .await?;
    if answer.status() != StatusCode::OK {
        return Ok(None);
    }
    let (parts, body) = answer.into_parts();
    let bytes = to_bytes(Body::new(body), usize::MAX)
        .await
        .map_err(|error| worker::Error::RustError(format!("film: {error}")))?;
    let film = crate::range::answer(request.headers(), parts.headers, bytes.into());
    Ok(Some(crate::security::security_headers(film).await))
}
