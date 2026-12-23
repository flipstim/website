// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The HTML pages. Each one is a template of `web/`, compiled into the binary by Askama, which
//! escapes every value it writes: no text reaches a page as markup. Every template extends
//! `web/base.html`, which reads `current` to mark the page of the navigation.
use crate::content::{DESTINATIONS, Destination, GAMES, Game, POSTS, Post};
use askama::Template;
use axum::{
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
};

/// `Cache-Control` of a page: a browser or Cloudflare may keep it five minutes.
const CACHE_PAGE: &str = "public, max-age=300";

/// `Cache-Control` of the page of an unknown address: never kept, so a page added later shows.
const CACHE_NONE: &str = "no-store";

/// The home page: the console and the panel of each destination.
#[derive(Template)]
#[template(path = "index.html")]
struct Home {
    current: &'static str,
    destinations: &'static [Destination],
    games: &'static [Game],
    posts: &'static [Post],
}

/// The games of the studio.
#[derive(Template)]
#[template(path = "jeux.html")]
struct Games {
    current: &'static str,
    games: &'static [Game],
}

/// The journal of the studio.
#[derive(Template)]
#[template(path = "journal.html")]
struct Journal {
    current: &'static str,
    posts: &'static [Post],
}

/// What the studio is.
#[derive(Template)]
#[template(path = "studio.html")]
struct Studio {
    current: &'static str,
}

/// The press page.
#[derive(Template)]
#[template(path = "presse.html")]
struct Press {
    current: &'static str,
}

/// The page of an address the site does not know.
#[derive(Template)]
#[template(path = "404.html")]
struct NotFound {
    current: &'static str,
}

/// Writes `message` to the log: standard error for the local server, the console of the Worker
/// in Cloudflare, which its logs keep.
fn log_error(message: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{message}");
    #[cfg(target_arch = "wasm32")]
    worker::console_error!("{message}");
}

/// Answer with `page`, or with a bare 500 when its template cannot be written: the error goes to
/// the log, never to the visitor.
fn render(page: &impl Template, status: StatusCode, cache: &'static str) -> Response {
    match page.render() {
        Ok(html) => (status, [(header::CACHE_CONTROL, cache)], Html(html)).into_response(),
        Err(error) => {
            log_error(&format!("page template: {error}"));
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// GET /
pub(crate) async fn home() -> Response {
    let page = Home {
        current: "",
        destinations: DESTINATIONS,
        games: GAMES,
        posts: POSTS,
    };
    render(&page, StatusCode::OK, CACHE_PAGE)
}

/// GET /jeux
pub(crate) async fn games() -> Response {
    let page = Games {
        current: "jeux",
        games: GAMES,
    };
    render(&page, StatusCode::OK, CACHE_PAGE)
}

/// GET /journal
pub(crate) async fn journal() -> Response {
    let page = Journal {
        current: "journal",
        posts: POSTS,
    };
    render(&page, StatusCode::OK, CACHE_PAGE)
}

/// GET /studio
pub(crate) async fn studio() -> Response {
    render(&Studio { current: "studio" }, StatusCode::OK, CACHE_PAGE)
}

/// GET /presse
pub(crate) async fn press() -> Response {
    render(&Press { current: "presse" }, StatusCode::OK, CACHE_PAGE)
}

/// Any address without a route.
pub(crate) async fn not_found() -> Response {
    render(&NotFound { current: "" }, StatusCode::NOT_FOUND, CACHE_NONE)
}
