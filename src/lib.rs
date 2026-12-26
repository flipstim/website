// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! Flipstim: the web site of a video game studio whose games are made by artificial
//! intelligences.
//!
//! The same router serves two targets: the local binary (`src/main.rs`) and the Cloudflare
//! Worker, compiled to WebAssembly (entry point `fetch` in `src/worker.rs`). Every page is written
//! by the server; the one script of the site, `web/console.js`, only adds the shortcut and the
//! filter of the console.
//!
//! The site speaks English at its root and French under `/fr/` (see [`i18n`]).
mod assets;
mod content;
mod i18n;
mod pages;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod router_tests;
mod security;
#[cfg(target_arch = "wasm32")]
mod worker;

use axum::{
    Router,
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use i18n::{Lang, Page};

/// The answer to a request the router never sees because its address is not a valid URI, such as
/// a path with a raw `<`: a plain 400, never kept, with the security headers of every other
/// answer. The Worker sends it (`src/worker.rs`); browsers encode such characters, so only
/// hand-made requests get it.
pub async fn bad_request() -> Response {
    let response = (
        StatusCode::BAD_REQUEST,
        [(header::CACHE_CONTROL, "no-store")],
        "Bad request\n",
    )
        .into_response();
    security::security_headers(response).await
}

/// The routes of the site: every page in every language, the files they load, and a page for any
/// other address.
pub fn router() -> Router {
    let mut router = Router::new();
    for lang in Lang::ALL {
        for page in Page::ALL {
            router = router.route(
                page.path(lang),
                get(move || async move { pages::page(page, lang) }),
            );
        }
    }
    router
        // The French home page is `/fr/`: `/fr` leads there instead of to a 404.
        .route(
            "/fr",
            get(|| async { Redirect::permanent(Page::Home.path(Lang::Fr)) }),
        )
        .route("/style.css", get(assets::style))
        .route("/console.js", get(assets::console_script))
        .route("/logo.svg", get(assets::logo))
        .route("/favicon.svg", get(assets::favicon))
        .route("/apple-touch-icon.png", get(assets::apple_touch_icon))
        .route("/fonts/{file}", get(assets::font))
        .fallback(pages::not_found)
        .layer(axum::middleware::map_response(security::security_headers))
}
