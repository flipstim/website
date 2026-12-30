// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The HTML pages, the feeds of the journal and the files of the search engines. Each one is a
//! template of `web/`, compiled into the binary by Askama, which escapes every value it writes:
//! no text reaches a page as markup. The same template serves every language: it reads its texts
//! from `t`, the texts of `lang`. Every page extends `web/base.html`, which reads `lang`, `t`,
//! `current` and `versions`: its ticker says where each game stands, and its `<head>` gives the
//! title, the description, the addresses and the sharing card of `current` ([`Page::title`]).
use crate::articles::Article;
use crate::content::{
    Capture, DESTINATIONS, Destination, GAMES, Game, POSTS, Post, SITE, Versions,
};
use crate::i18n::{Lang, Page, Texts};
use askama::Template;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use std::sync::Arc;

/// `Cache-Control` of a page: a browser or Cloudflare may keep it five minutes.
const CACHE_PAGE: &str = "public, max-age=300";

/// `Cache-Control` of the page of an unknown address: never kept, so a page added later shows.
const CACHE_NONE: &str = "no-store";

/// `Content-Type` of a page.
const HTML: &str = "text/html; charset=utf-8";

impl Page {
    /// The title of the page in `lang`, for its `<title>` and its sharing card.
    pub(crate) fn title(self, lang: impl std::borrow::Borrow<Lang>) -> String {
        let lang = *lang.borrow();
        let t = lang.texts();
        match self {
            Self::Home => format!("Flipstim · {}", t.frame.ticker),
            Self::Games => format!("{} · Flipstim", t.frame.games),
            Self::Journal => format!("{} · Flipstim", t.frame.journal),
            Self::Studio => format!("{} · Flipstim", t.frame.studio),
            Self::Game(_) => match self.game() {
                Some(Game {
                    title,
                    genre: Some(genre),
                    ..
                }) => format!("{title} · {} · Flipstim", genre.get(lang)),
                Some(game) => format!("{} · Flipstim", game.title),
                None => "Flipstim".to_owned(),
            },
            Self::Article(_) => match self.post() {
                Some(post) => format!("{} · Flipstim", post.title.get(lang)),
                None => format!("{} · Flipstim", t.frame.journal),
            },
        }
    }

    /// What the page holds, in `lang`, for search engines and its sharing card.
    pub(crate) fn description(self, lang: impl std::borrow::Borrow<Lang>) -> &'static str {
        let lang = *lang.borrow();
        let t = lang.texts();
        match self {
            Self::Home => t.frame.description,
            Self::Games => t.games.description,
            Self::Journal => t.journal.description,
            Self::Studio => t.studio.description,
            Self::Game(_) => self
                .game()
                .and_then(|game| game.pitch.or(game.genre))
                .map_or(t.games.description, |text| text.get(lang)),
            Self::Article(_) => self
                .post()
                .map_or(t.journal.description, |post| post.summary.get(lang)),
        }
    }

    /// The image of its sharing card: the cover of a game, of the page or of its article, or else
    /// `None` for the card of the studio, `/og.png`.
    pub(crate) fn card(self) -> Option<&'static Capture> {
        self.game()
            .or_else(|| self.post().and_then(Post::subject))
            .and_then(Game::cover)
    }
}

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
    /// The date of the latest post, for the readouts of the heading.
    fn latest(&self) -> Option<&'static str> {
        self.posts.first().map(|post| post.date)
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

/// What the studio is, and its press kit.
#[derive(Template)]
#[template(path = "studio.html")]
struct StudioPage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
    games: &'static [Game],
}

/// The page of a game: what is in it, its controls, its captures, its news and the other games.
#[derive(Template)]
#[template(path = "game.html")]
struct GamePage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
    game: &'static Game,
}

impl GamePage<'_> {
    /// The posts of the journal about the game.
    fn posts(&self) -> Vec<&'static Post> {
        self.game.posts().collect()
    }

    /// The other games of the catalogue.
    fn others(&self) -> Vec<&'static Game> {
        self.game.others().collect()
    }

    /// What search engines read of the game: a schema.org `VideoGame`, written by the `json`
    /// filter of Askama, which escapes `<`, `>`, `&` and `'` for a `<script>` element.
    fn structured_data(&self) -> serde_json::Value {
        let lang = self.lang;
        let mut data = serde_json::json!({
            "@context": "https://schema.org",
            "@type": "VideoGame",
            "name": self.game.title,
            "url": format!("{SITE}{}", self.game.page().path(lang)),
            "inLanguage": lang.code(),
            "gamePlatform": "Web browser",
            "author": { "@type": "Organization", "name": "Flipstim", "url": SITE },
        });
        if let Some(pitch) = self.game.pitch {
            data["description"] = pitch.get(lang).into();
        }
        if let Some(genre) = self.game.genre {
            data["genre"] = genre.get(lang).into();
        }
        if let Some(cover) = self.game.cover() {
            data["image"] = format!("{SITE}{}", cover.src()).into();
        }
        data
    }
}

/// The page of an article of the journal.
#[derive(Template)]
#[template(path = "article.html")]
struct ArticlePage<'a> {
    lang: Lang,
    t: &'static Texts,
    current: Option<Page>,
    versions: &'a Versions,
    post: &'static Post,
    article: &'static Article,
}

impl ArticlePage<'_> {
    /// What search engines read of the article: a schema.org `BlogPosting`, written as in
    /// [`GamePage::structured_data`].
    fn structured_data(&self) -> serde_json::Value {
        let lang = self.lang;
        let mut data = serde_json::json!({
            "@context": "https://schema.org",
            "@type": "BlogPosting",
            "headline": self.post.title.get(lang),
            "description": self.post.summary.get(lang),
            "datePublished": self.post.date,
            "url": format!("{SITE}{}", self.article.path.get(lang)),
            "inLanguage": lang.code(),
            "author": { "@type": "Organization", "name": "Flipstim", "url": SITE },
        });
        if let Some(cover) = self.post.subject().and_then(Game::cover) {
            data["image"] = format!("{SITE}{}", cover.src()).into();
        }
        data
    }
}

/// The Atom feed of the journal, in one language.
#[derive(Template)]
#[template(path = "feed.xml")]
struct Feed {
    lang: Lang,
    t: &'static Texts,
    posts: &'static [Post],
}

/// The sitemap: every page in every language, each with the address of the other one.
#[derive(Template)]
#[template(path = "sitemap.xml")]
struct Sitemap {
    pages: Vec<Page>,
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
    render_as(page, status, cache, HTML)
}

/// Answer with `template`, of type `content_type`, or with a bare 500 when it cannot be written.
fn render_as(
    template: &impl Template,
    status: StatusCode,
    cache: &'static str,
    content_type: &'static str,
) -> Response {
    match template.render() {
        Ok(body) => (
            status,
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, cache),
            ],
            body,
        )
            .into_response(),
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
                games: GAMES,
            },
            StatusCode::OK,
            CACHE_PAGE,
        ),
        Page::Game(_) => match page.game() {
            Some(game) => render(
                &GamePage {
                    lang,
                    t,
                    current,
                    versions,
                    game,
                },
                StatusCode::OK,
                CACHE_PAGE,
            ),
            None => StatusCode::NOT_FOUND.into_response(),
        },
        Page::Article(_) => match page
            .post()
            .and_then(|post| Some((post, post.article.as_ref()?)))
        {
            Some((post, article)) => render(
                &ArticlePage {
                    lang,
                    t,
                    current,
                    versions,
                    post,
                    article,
                },
                StatusCode::OK,
                CACHE_PAGE,
            ),
            None => StatusCode::NOT_FOUND.into_response(),
        },
    }
}

/// GET the Atom feed of the journal in `lang`, as [`Lang::feed_path`] gives it.
pub(crate) fn feed(lang: Lang) -> Response {
    let feed = Feed {
        lang,
        t: lang.texts(),
        posts: POSTS,
    };
    render_as(
        &feed,
        StatusCode::OK,
        CACHE_PAGE,
        "application/atom+xml; charset=utf-8",
    )
}

/// GET /sitemap.xml
pub(crate) async fn sitemap() -> Response {
    let sitemap = Sitemap {
        pages: Page::all().collect(),
    };
    render_as(
        &sitemap,
        StatusCode::OK,
        CACHE_PAGE,
        "application/xml; charset=utf-8",
    )
}

/// GET /robots.txt: every page may be read, and the sitemap lists them.
pub(crate) async fn robots() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, CACHE_PAGE),
        ],
        format!("User-agent: *\nAllow: /\n\nSitemap: {SITE}/sitemap.xml\n"),
    )
        .into_response()
}

/// Any address without a route: a file of `public/` on the local server, or else the page of an
/// unknown address, in the language of the address.
pub(crate) async fn not_found(
    State(versions): State<Arc<Versions>>,
    uri: Uri,
    #[cfg_attr(
        target_arch = "wasm32",
        expect(unused_variables, reason = "only the local server serves files")
    )]
    headers: HeaderMap,
) -> Response {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(file) = crate::assets::file(uri.path(), &headers) {
        return file;
    }
    let lang = Lang::of_path(uri.path());
    let page = NotFoundPage {
        lang,
        t: lang.texts(),
        current: None,
        versions: &versions,
    };
    render(&page, StatusCode::NOT_FOUND, CACHE_NONE)
}
