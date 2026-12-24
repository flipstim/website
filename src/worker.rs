// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The entry point of the Cloudflare Worker. The module is only compiled for WebAssembly.
use tower_service::Service;

/// Every request of the Worker goes through the axum router of [`crate::router`].
#[worker::event(fetch)]
async fn fetch(
    request: worker::HttpRequest,
    _env: worker::Env,
    _ctx: worker::Context,
) -> worker::Result<axum::http::Response<axum::body::Body>> {
    Ok(crate::router().call(request).await?)
}
