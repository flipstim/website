// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! Flipstim: the web site of a video game studio whose games are made by artificial
//! intelligences.
//!
//! The same router serves two targets: the local binary (`src/main.rs`) and the Cloudflare
//! Worker, compiled to WebAssembly (entry point `fetch` in `src/worker.rs`). Every page is written
//! by the server; the one script of the site, `public/console.js`, only adds the shortcut and the
//! filter of the console.
//!
//! The site speaks English at its root, French under `/fr/`, Spanish under `/es/` and Basque under
//! `/eu/` (see [`i18n`]).
//!
//! The Worker gives the router the version of each game that GitHub told it last (see [`releases`])
//! and never keeps a page waiting for GitHub; the local server shows the versions of the build.
//!
//! The files the pages load are in `public/`: Cloudflare serves them, without the Worker and outside
//! its WebAssembly module, and the local server reads them from the disk (see `src/assets.rs`).
mod articles;
#[cfg(not(target_arch = "wasm32"))]
mod assets;
mod content;
mod i18n;
mod pages;
mod range;
#[cfg(any(test, target_arch = "wasm32"))]
mod releases;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod router_tests;
mod security;
#[cfg(target_arch = "wasm32")]
mod worker;

use axum::{
    Router,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use content::Versions;
use i18n::{Lang, Page};
use std::sync::Arc;

/// Writes `message` to the log: standard error for the local server, the console of the Worker
/// in Cloudflare, which its logs keep.
pub(crate) fn log_error(message: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{message}");
    // `::worker`: the crate of the Worker, not the module `worker` of this crate.
    #[cfg(target_arch = "wasm32")]
    ::worker::console_error!("{message}");
}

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

/// The address of the press kit in `lang`: its section of the studio page.
fn press_kit(lang: Lang) -> String {
    format!("{}#press", Page::Studio.path(lang))
}

/// The routes of the site, each game at the version this build knows. The local server serves
/// them.
pub fn router() -> Router {
    router_with(Versions::default())
}

/// The routes of the site: every page in every language, and a page for any other address. The local
/// server also answers the files of `public/` there, as Cloudflare does before the Worker runs. The pages show the games at `versions`, or at the version the build knows for a
/// game `versions` lacks.
pub(crate) fn router_with(versions: Versions) -> Router {
    let mut router = Router::new();
    for lang in Lang::ALL {
        // The home page of a language is `/fr/`: `/fr` leads there instead of to a 404.
        if let Some(bare) = lang.prefix().and_then(|prefix| prefix.strip_suffix('/')) {
            router = router.route(
                bare,
                get(move || async move { Redirect::permanent(Page::Home.path(lang)) }),
            );
        }
        router = router.route(
            lang.feed_path(),
            get(move || async move { pages::feed(lang) }),
        );
        for page in Page::all() {
            router = router.route(
                page.path(lang),
                get(move |State(versions): State<Arc<Versions>>| async move {
                    pages::page(page, lang, &versions)
                }),
            );
        }
    }
    router
        // The press page is gone: its press kit is a section of the studio page.
        .route(
            "/press",
            get(|| async { Redirect::permanent(&press_kit(Lang::En)) }),
        )
        .route(
            "/fr/presse",
            get(|| async { Redirect::permanent(&press_kit(Lang::Fr)) }),
        )
        .route("/sitemap.xml", get(pages::sitemap))
        .route("/robots.txt", get(pages::robots))
        .fallback(pages::not_found)
        .layer(axum::middleware::map_response(security::security_headers))
        .with_state(Arc::new(versions))
}
