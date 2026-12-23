// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! Flipstim: the web site of a video game studio whose games are made by artificial
//! intelligences.
//!
//! The same router serves two targets: the local binary (`src/main.rs`) and the Cloudflare
//! Worker, compiled to WebAssembly (entry point `fetch` in `src/worker.rs`). Every page is written
//! by the server; the one script of the site, `web/console.js`, only adds the shortcut and the
//! filter of the console.
mod assets;
mod content;
mod pages;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod router_tests;
mod security;
#[cfg(target_arch = "wasm32")]
mod worker;

use axum::{Router, routing::get};

/// The routes of the site: the pages, the files they load, and a page for any other address.
pub fn router() -> Router {
    Router::new()
        .route("/", get(pages::home))
        .route("/jeux", get(pages::games))
        .route("/journal", get(pages::journal))
        .route("/studio", get(pages::studio))
        .route("/presse", get(pages::press))
        .route("/style.css", get(assets::style))
        .route("/console.js", get(assets::console_script))
        .route("/logo.svg", get(assets::logo))
        .route("/favicon.svg", get(assets::favicon))
        .route("/fonts/{file}", get(assets::font))
        .fallback(pages::not_found)
        .layer(axum::middleware::map_response(security::security_headers))
}
