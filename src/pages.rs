// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The HTML pages. Each one is a template of `web/`, compiled into the binary by Askama, which
//! escapes every value it writes: no text reaches a page as markup. The same template serves
//! both languages: it reads its texts from `t`, the texts of `lang`. Every template extends
//! `web/base.html`, which reads `lang`, `t`, `current` and `versions`: its ticker says where each
//! game stands.
use crate::content::{DESTINATIONS, Destination, GAMES, Game, POSTS, Post, Versions};
use crate::i18n::{Lang, Page, Texts};
use askama::Template;
use axum::{
    extract::State,
    http::{StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
};
use std::sync::Arc;

/// `Cache-Control` of a page: a browser or Cloudflare may keep it five minutes.
const CACHE_PAGE: &str = "public, max-age=300";

/// `Cache-Control` of the page of an unknown address: never kept, so a page added later shows.
const CACHE_NONE: &str = "no-store";

/// The home page: the console and the panel of each destination.
#[derive(Template)]
#[template(path = "index.html")]
struct HomePage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
    destinations: &'static [Destination],
    games: &'static [Game],
    posts: &'static [Post],
}

impl HomePage<'_> {
    /// How many games can be played, for the readouts of the heading.
    fn playable(&self) -> usize {
        self.games.iter().filter(|game| game.is_playable()).count()
    }
}

/// The games of the studio.
#[derive(Template)]
#[template(path = "games.html")]
struct GamesPage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
    games: &'static [Game],
}

/// The journal of the studio.
#[derive(Template)]
#[template(path = "journal.html")]
struct JournalPage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
    posts: &'static [Post],
}

/// What the studio is.
#[derive(Template)]
#[template(path = "studio.html")]
struct StudioPage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
}

/// The press page.
#[derive(Template)]
#[template(path = "press.html")]
struct PressPage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
}

/// The page of an address the site does not know. `current` is `None`: no entry of the
/// navigation is marked, and the switcher leads to the home page of the other language.
#[derive(Template)]
#[template(path = "404.html")]
struct NotFoundPage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
}

/// Answer with `page`, or with a bare 500 when its template cannot be written: the error goes to
/// the log, never to the visitor.
fn render(page: &impl Template, status: StatusCode, cache: &'static str) -> Response {
    match page.render() {
        Ok(html) => (status, [(header::CACHE_CONTROL, cache)], Html(html)).into_response(),
        Err(error) => {
            crate::log_error(&format!("page template: {error}"));
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// GET the address of `page` in `lang`, as [`Page::path`] gives it, with the games at `versions`.
pub(crate) fn page(page: Page, lang: Lang, versions: &Versions) -> Response {
    let t = lang.texts();
    let current = Some(page);
    match page {
        Page::Home => render(
            &HomePage {
                lang,
                t,
                current,
                versions,
                destinations: DESTINATIONS,
                games: GAMES,
                posts: POSTS,
            },
            StatusCode::OK,
            CACHE_PAGE,
        ),
        Page::Games => render(
            &GamesPage {
                lang,
                t,
                current,
                versions,
                games: GAMES,
            },
            StatusCode::OK,
            CACHE_PAGE,
        ),
        Page::Journal => render(
            &JournalPage {
                lang,
                t,
                current,
                versions,
                posts: POSTS,
            },
            StatusCode::OK,
            CACHE_PAGE,
        ),
        Page::Studio => render(
            &StudioPage {
                lang,
                t,
                current,
                versions,
            },
            StatusCode::OK,
            CACHE_PAGE,
        ),
        Page::Press => render(
            &PressPage {
                lang,
                t,
                current,
                versions,
            },
            StatusCode::OK,
            CACHE_PAGE,
        ),
    }
}

/// Any address without a route: in French under `/fr/`, in English anywhere else.
pub(crate) async fn not_found(State(versions): State<Arc<Versions>>, uri: Uri) -> Response {
    let lang = Lang::of_path(uri.path());
    let page = NotFoundPage {
        lang,
        t: lang.texts(),
        current: None,
        versions: &versions,
    };
    render(&page, StatusCode::NOT_FOUND, CACHE_NONE)
}
