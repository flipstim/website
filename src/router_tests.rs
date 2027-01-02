// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The routes through `tower::ServiceExt::oneshot`, without a socket: the status, the headers and
//! what a page holds for a browser without JavaScript, in every language.
use crate::content::{DESTINATIONS, GAMES, POSTS, SITE, THUMBNAIL_WIDTH, Versions};
use crate::i18n::{Lang, Page};
use crate::{router, router_with};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, StatusCode, header};
use tower::ServiceExt as _;

/// The pages of the site: the address, the language and the text the `<h1>` holds without its
/// tags, as Askama writes it (an apostrophe becomes `&#39;`). The addresses are written out instead of read from
/// `Page::path`: the test checks the addresses of the site, not the table the router reads.
const PAGES: &[(&str, &str, &str)] = &[
    ("/", "en", "Flip into other senses."),
    ("/games", "en", "Games"),
    ("/journal", "en", "Transmissions"),
    ("/studio", "en", "Made by AI"),
    ("/games/last-cabin", "en", "Last Cabin"),
    ("/games/txapela", "en", "Txapela"),
    ("/games/tuckline", "en", "Tuckline"),
    ("/games/postkart", "en", "Postkart"),
    (
        "/journal/how-last-cabin-was-made",
        "en",
        "How Last Cabin was made",
    ),
    ("/fr/", "fr", "Basculez dans d&#39;autres sens."),
    ("/fr/jeux", "fr", "Les jeux"),
    ("/fr/journal", "fr", "Les transmissions"),
    ("/fr/studio", "fr", "Fait par des IA"),
    ("/fr/jeux/last-cabin", "fr", "Last Cabin"),
    ("/fr/jeux/txapela", "fr", "Txapela"),
    ("/fr/jeux/tuckline", "fr", "Tuckline"),
    ("/fr/jeux/postkart", "fr", "Postkart"),
    (
        "/fr/journal/comment-last-cabin-a-ete-fait",
        "fr",
        "Comment Last Cabin a été fait",
    ),
    ("/es/", "es", "Salta a otros sentidos."),
    ("/es/juegos", "es", "Los juegos"),
    ("/es/diario", "es", "Las transmisiones"),
    ("/es/estudio", "es", "Hecho por IA"),
    ("/es/juegos/last-cabin", "es", "Last Cabin"),
    ("/es/juegos/txapela", "es", "Txapela"),
    ("/es/juegos/tuckline", "es", "Tuckline"),
    ("/es/juegos/postkart", "es", "Postkart"),
    (
        "/es/diario/como-se-hizo-last-cabin",
        "es",
        "Cómo se hizo Last Cabin",
    ),
    ("/eu/", "eu", "Murgildu beste zentzumenetan."),
    ("/eu/jokoak", "eu", "Jokoak"),
    ("/eu/egunkaria", "eu", "Transmisioak"),
    ("/eu/estudioa", "eu", "AAk egina"),
    ("/eu/jokoak/last-cabin", "eu", "Last Cabin"),
    ("/eu/jokoak/txapela", "eu", "Txapela"),
    ("/eu/jokoak/tuckline", "eu", "Tuckline"),
    ("/eu/jokoak/postkart", "eu", "Postkart"),
    (
        "/eu/egunkaria/nola-egin-zen-last-cabin",
        "eu",
        "Nola egin zen Last Cabin",
    ),
];

/// The files that are not pages, written by the site: the feeds of the journal and the files of
/// the search engines.
const FEEDS: [&str; 6] = [
    "/feed.xml",
    "/fr/feed.xml",
    "/es/feed.xml",
    "/eu/feed.xml",
    "/sitemap.xml",
    "/robots.txt",
];

/// The language of a `PAGES` entry.
fn lang_of(code: &str) -> Lang {
    Lang::ALL
        .into_iter()
        .find(|lang| lang.code() == code)
        .unwrap_or_else(|| panic!("no language {code}"))
}

/// The value of the attribute `name` of every element of `html` that starts with `start`, such
/// as `<img`: `values(html, "<img", "src")`.
fn values<'a>(html: &'a str, start: &str, name: &str) -> Vec<&'a str> {
    let attribute = format!(" {name}=\"");
    html.split(start)
        .skip(1)
        .filter_map(|element| {
            let tag = element.split('>').next()?;
            let at = tag.find(&attribute)? + attribute.len();
            tag[at..].split('"').next()
        })
        .collect()
}

/// The `content` of the `<meta>` of `html` whose `property` or `name` is `key`.
fn meta<'a>(html: &'a str, key: &str) -> Option<&'a str> {
    html.split("<meta ").skip(1).find_map(|element| {
        let tag = element.split('>').next()?;
        let named = tag.contains(&format!("property=\"{key}\""))
            || tag.contains(&format!("name=\"{key}\""));
        let at = tag.find(" content=\"")? + " content=\"".len();
        named.then(|| tag[at..].split('"').next()).flatten()
    })
}

/// The width and the height of the WebP image `bytes`, from the header of its first chunk: lossy
/// (`VP8 `), lossless (`VP8L`) or extended (`VP8X`).
fn webp_size(bytes: &[u8]) -> (u32, u32) {
    assert!(
        bytes.len() > 30 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        "not a WebP image"
    );
    let le16 = |at: usize| u32::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
    let le24 = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], 0]);
    match &bytes[12..16] {
        b"VP8 " => (le16(26) & 0x3fff, le16(28) & 0x3fff),
        b"VP8L" => {
            let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
            ((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)
        }
        b"VP8X" => (le24(24) + 1, le24(27) + 1),
        chunk => panic!("unknown WebP chunk {chunk:?}"),
    }
}

/// The home page of each language.
const HOMES: [(&str, Lang); 4] = [
    ("/", Lang::En),
    ("/fr/", Lang::Fr),
    ("/es/", Lang::Es),
    ("/eu/", Lang::Eu),
];

/// The pages that list the games: the catalogue and the home page of each language.
fn catalogues() -> impl Iterator<Item = (&'static str, Lang)> {
    Lang::ALL.into_iter().flat_map(|lang| {
        [Page::Games, Page::Home]
            .into_iter()
            .map(move |page| (page.path(lang), lang))
    })
}

/// Asks the router of the local server for `path` and returns the status, the headers and the
/// body of its answer.
async fn get(path: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    get_from(router(), path).await
}

/// Asks `router` for `path` and returns the status, the headers and the body of its answer.
async fn get_from(router: Router, path: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let request = Request::get(path)
        .body(Body::empty())
        .expect("should build the request");
    let response = router
        .oneshot(request)
        .await
        .expect("the router should answer");
    let status = response.status();
    let headers = response.headers().clone();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("should read the body");
    (status, headers, body.to_vec())
}

/// Asks the router for the page at `path` and returns its HTML.
async fn page(path: &str) -> (StatusCode, HeaderMap, String) {
    let (status, headers, body) = get(path).await;
    let html = String::from_utf8(body).expect("a page should be UTF-8");
    (status, headers, html)
}

/// The value of header `name` in `headers`, or an empty string.
fn header_of<'a>(headers: &'a HeaderMap, name: &header::HeaderName) -> &'a str {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
}

/// The text of the first `<h1>` of `html`, without its tags: the heading of the home page sets
/// its second part in a `<span>`.
fn heading(html: &str) -> String {
    let start = html.find("<h1").expect("a page should hold a <h1>");
    let end = html[start..].find("</h1>").expect("the <h1> should close") + start;
    let mut text = String::new();
    let mut in_tag = false;
    for character in html[start..end].chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(character),
            _ => {}
        }
    }
    text
}

/// Where the language switcher of `html` leads, for each language: its code and the address.
fn switcher(html: &str) -> Vec<(&str, &str)> {
    let list = html
        .split("<nav class=\"langues\"")
        .nth(1)
        .and_then(|rest| rest.split("</nav>").next())
        .expect("a page should hold the switcher");
    let links = values(list, "<a", "href");
    let codes = values(list, "<a", "hreflang");
    codes.into_iter().zip(links).collect()
}

/// Whether `html` holds an event handler attribute, such as ` onclick=`.
fn has_event_handler(html: &str) -> bool {
    html.match_indices(" on").any(|(at, _)| {
        let rest = &html[at + 3..];
        let name = rest.bytes().take_while(u8::is_ascii_lowercase).count();
        name > 0 && rest[name..].starts_with('=')
    })
}

/// Checks the security headers every answer carries.
fn assert_security_headers(path: &str, headers: &HeaderMap) {
    let policy = header_of(headers, &header::CONTENT_SECURITY_POLICY);
    assert!(
        policy.contains("default-src 'self'") && policy.contains("script-src 'self'"),
        "{path}: unexpected Content-Security-Policy {policy:?}"
    );
    assert!(
        !policy.contains("unsafe-inline"),
        "{path}: the policy should allow nothing inline"
    );
    assert_eq!(
        header_of(headers, &header::X_CONTENT_TYPE_OPTIONS),
        "nosniff",
        "{path}"
    );
    assert_eq!(
        header_of(headers, &header::X_FRAME_OPTIONS),
        "DENY",
        "{path}"
    );
    assert!(
        headers.contains_key(header::STRICT_TRANSPORT_SECURITY),
        "{path}"
    );
    assert!(headers.contains_key(header::REFERRER_POLICY), "{path}");
    assert!(headers.contains_key("permissions-policy"), "{path}");
}

#[tokio::test]
async fn every_page_answers_its_html_in_its_language_with_the_security_headers() {
    for (path, lang, expected) in PAGES {
        let (status, headers, html) = page(path).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(
            header_of(&headers, &header::CONTENT_TYPE),
            "text/html; charset=utf-8",
            "{path}"
        );
        assert_eq!(
            header_of(&headers, &header::CACHE_CONTROL),
            "public, max-age=300",
            "{path}"
        );
        assert_security_headers(path, &headers);
        assert!(
            html.contains(&format!("<html lang=\"{lang}\">")),
            "{path}: not in {lang}"
        );
        assert_eq!(heading(&html), *expected, "{path}");
    }
}

/// The home page of a language is `/fr/`: `/fr` leads there for good.
#[tokio::test]
async fn the_root_of_a_language_leads_to_its_home_page() {
    for (root, home) in [("/fr", "/fr/"), ("/es", "/es/"), ("/eu", "/eu/")] {
        let (status, headers, _) = get(root).await;
        assert_eq!(status, StatusCode::PERMANENT_REDIRECT, "{root}");
        assert_eq!(header_of(&headers, &header::LOCATION), home, "{root}");
        assert_security_headers(root, &headers);
    }
}

/// The press page is gone and its press kit is a section of the studio page: its addresses, in
/// both languages, lead there for good.
#[tokio::test]
async fn the_press_page_leads_to_the_press_kit_of_the_studio_page() {
    for (old, new) in [
        ("/press", "/studio#press"),
        ("/fr/presse", "/fr/studio#press"),
    ] {
        let (status, headers, _) = get(old).await;
        assert_eq!(status, StatusCode::PERMANENT_REDIRECT, "{old}");
        assert_eq!(header_of(&headers, &header::LOCATION), new, "{old}");
        assert_security_headers(old, &headers);
        let (status, _, html) = page(new.split('#').next().unwrap_or_default()).await;
        assert_eq!(status, StatusCode::OK, "{new}");
        assert!(
            html.contains("<section class=\"presse\" id=\"press\""),
            "{new}"
        );
    }
}

/// The press kit of the studio page offers the logo in SVG and in PNG, and leads to the page of
/// every game, which holds its captures, in every language.
#[tokio::test]
async fn the_press_kit_offers_the_logo_and_leads_to_every_game() {
    for lang in Lang::ALL {
        let path = Page::Studio.path(lang);
        let (_, _, html) = page(path).await;
        assert!(
            html.contains("<a class=\"bouton\" href=\"/logo.svg\" download=\"flipstim.svg\">"),
            "{path}: no SVG logo to download"
        );
        assert!(
            html.contains("href=\"/logo.png\" download=\"flipstim.png\">"),
            "{path}: no PNG logo to download"
        );
        for game in GAMES {
            let link = format!("<a href=\"{}\">{}</a>", game.page().path(lang), game.title);
            assert!(html.contains(&link), "{path}: no link {link}");
        }
    }
}

/// An unknown address answers a 404 in the language of the address, never kept, whose switcher
/// leads to the home page of each language.
#[tokio::test]
async fn the_page_of_an_unknown_address_is_a_404_in_its_language_never_kept() {
    for (path, lang, expected) in [
        ("/nulle-part", "en", "Signal lost."),
        ("/fr/nulle-part", "fr", "Signal perdu."),
        ("/es/nulle-part", "es", "Señal perdida."),
        ("/eu/nulle-part", "eu", "Seinalea galduta."),
    ] {
        let (status, headers, html) = page(path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(
            header_of(&headers, &header::CACHE_CONTROL),
            "no-store",
            "{path}"
        );
        assert_security_headers(path, &headers);
        assert!(html.contains(&format!("<html lang=\"{lang}\">")), "{path}");
        assert_eq!(heading(&html), expected, "{path}");
        let homes = HOMES.map(|(home, lang)| (lang.code(), home));
        assert_eq!(switcher(&html), homes, "{path}");
    }
}

/// An address with a raw `<` is not a valid URI, so the Worker cannot hand it to the router: it
/// answers [`crate::bad_request`], a plain 400, never kept, with the security headers.
#[tokio::test]
async fn a_request_with_an_invalid_address_is_a_400_with_the_security_headers() {
    assert!(
        "https://flipstim.xyz/a<b"
            .parse::<axum::http::Uri>()
            .is_err(),
        "a raw < should not parse as a URI, or the Worker would never need the 400"
    );
    let response = crate::bad_request().await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let headers = response.headers().clone();
    assert_eq!(header_of(&headers, &header::CACHE_CONTROL), "no-store");
    assert!(header_of(&headers, &header::CONTENT_TYPE).starts_with("text/plain"));
    assert_security_headers("an invalid address", &headers);
}

/// The switcher of every page leads to the same page in every language, its own marked: each of
/// those pages has the same switcher.
#[tokio::test]
async fn the_switcher_leads_to_the_same_page_in_every_language() {
    for (path, lang, _) in PAGES {
        let (_, _, html) = page(path).await;
        let links = switcher(&html);
        let codes: Vec<&str> = links.iter().map(|(code, _)| *code).collect();
        assert_eq!(codes, Lang::ALL.map(Lang::code), "{path}");
        assert!(links.contains(&(lang, path)), "{path}: not its own address");
        let own = format!("hreflang=\"{lang}\" lang=\"{lang}\"");
        for link in html.split("<a ").filter(|link| link.contains("hreflang")) {
            let tag = link.split('>').next().unwrap_or_default();
            assert_eq!(
                tag.contains("aria-current"),
                tag.contains(&own),
                "{path}: {tag}"
            );
        }
        for (code, other) in &links {
            let (status, _, other_html) = page(other).await;
            assert_eq!(status, StatusCode::OK, "{path} → {other}");
            assert!(
                other_html.contains(&format!("<html lang=\"{code}\">")),
                "{path} → {other}: not in {code}"
            );
            assert_eq!(switcher(&other_html), links, "{path} → {other}");
        }
    }
}

/// The policy forbids inline code: a `<script>` without `src` or a `style` attribute would be
/// blocked by the browser, so no page may hold one.
#[tokio::test]
async fn no_page_holds_inline_script_or_style() {
    for (path, _, _) in PAGES {
        let (_, _, html) = page(path).await;
        for script in html.split("<script").skip(1) {
            let tag = script.split('>').next().unwrap_or_default();
            // Structured data is not code: the browser never runs it, and the policy allows it.
            let data = tag == " type=\"application/ld+json\"";
            assert!(tag.contains("src=") || data, "{path}: inline <script{tag}>");
        }
        assert!(!html.contains(" style="), "{path}: a style attribute");
        assert!(!html.contains("<style"), "{path}: a <style> element");
        assert!(!has_event_handler(&html), "{path}: an inline event handler");
    }
}

/// Without JavaScript, the console is a list of links: each destination reaches its page in the
/// language of the console, and the home page holds the panel the script opens for it.
#[tokio::test]
async fn the_console_works_without_javascript() {
    for (home, lang) in HOMES {
        let (_, _, html) = page(home).await;
        for destination in DESTINATIONS {
            let link = format!(
                "<a class=\"destination\" href=\"{}\" data-panel=\"{}\"",
                destination.href(lang),
                destination.id
            );
            assert!(html.contains(&link), "{home}: no link {link}");
            let panel = format!("class=\"panneau\" data-panel=\"{}\"", destination.id);
            assert!(html.contains(&panel), "{home}: no panel {panel}");
        }
        // The field and the tip need the script: hidden without it.
        assert!(html.contains("id=\"console-q\""), "{home}");
        for line in html.lines().filter(|line| line.contains("data-js")) {
            assert!(
                line.contains(" hidden"),
                "{home}: shown without the script: {line}"
            );
        }
    }
}

/// Every destination of the console leads to a page of the site that answers, in every
/// language: no link of the console leads to a 404.
#[tokio::test]
async fn every_destination_has_its_page() {
    for lang in Lang::ALL {
        for destination in DESTINATIONS {
            let href = destination.href(lang);
            let (status, _, _) = get(href).await;
            assert_eq!(status, StatusCode::OK, "{href}");
        }
    }
}

/// The site shows neither how it is built nor a link to its code: no page names its stack or
/// links to its repository.
#[tokio::test]
async fn no_page_shows_the_stack_or_links_to_the_code() {
    let paths = PAGES.iter().map(|(path, _, _)| *path).chain(FEEDS);
    for path in paths {
        let (_, _, body) = get(path).await;
        let text = String::from_utf8(body).expect("should be UTF-8");
        for word in ["github", "WebAssembly", "Cloudflare", "Rust"] {
            assert!(!text.contains(word), "{path}: shows {word:?}");
        }
    }
}

/// Every game shows in the catalogue and in the games panel of the home page, in every language,
/// its title leading to its page, after the thumbnail of its first capture or, without one, the
/// empty frame. A game not yet described shows its title and status only: no empty genre, no
/// empty pitch.
#[tokio::test]
async fn every_game_shows_on_the_catalogue_and_the_home_page() {
    for (path, lang) in catalogues() {
        let (_, _, html) = page(path).await;
        for game in GAMES {
            let class = if game.is_playable() {
                "jeu jeu-jouable"
            } else {
                "jeu"
            };
            let cover = match game.cover() {
                Some(cover) => format!(
                    "<img class=\"vignette\" src=\"{}\" width=\"{THUMBNAIL_WIDTH}\" height=\"{}\" \
                     alt=\"\" loading=\"lazy\" decoding=\"async\">",
                    cover.thumbnail(),
                    cover.thumbnail_height()
                ),
                None => {
                    "<span class=\"vignette vignette-vide\" aria-hidden=\"true\"></span>".to_owned()
                }
            };
            let title = format!(
                "<a class=\"liste-titre\" href=\"{}\">{}</a>",
                game.page().path(lang),
                game.title
            );
            let mut entry = format!(
                "<li class=\"{class}\">{cover}{title}<span class=\"statut\">{}</span>",
                game.status(lang, &Versions::default())
            );
            if let Some(genre) = game.genre {
                entry.push_str(&format!(
                    "<span class=\"liste-meta\">{}</span>",
                    genre.get(lang)
                ));
            } else if game.pitch.is_none() {
                entry.push_str("</li>");
            }
            assert!(html.contains(&entry), "{path}: no entry {entry}");
        }
    }
}

/// Every playable game links once to its own site, over HTTPS, on a subdomain of the studio, in
/// the catalogue and in the games panel of the home page, and its page has a button to it, in
/// both languages.
#[tokio::test]
async fn every_playable_game_links_to_its_site() {
    let playable: Vec<_> = GAMES.iter().filter(|game| game.is_playable()).collect();
    assert!(!playable.is_empty(), "no game can be played");
    for game in &playable {
        let url = game.url().expect("a playable game should have a site");
        let host = url
            .strip_prefix("https://")
            .and_then(|rest| rest.strip_suffix('/'))
            .unwrap_or_else(|| panic!("{}: {url} is not an https://…/ address", game.title));
        assert!(
            host.ends_with(".flipstim.xyz") && !host.contains('/'),
            "{}: {url} is not a site of the studio",
            game.title
        );
    }
    for (path, _) in catalogues() {
        let (_, _, html) = page(path).await;
        for game in &playable {
            let link = format!(
                "<a class=\"jouer\" href=\"{}\">",
                game.url().unwrap_or_default()
            );
            assert_eq!(
                html.matches(&link).count(),
                1,
                "{path}: no single link {link}"
            );
        }
    }
    for lang in Lang::ALL {
        for game in &playable {
            let path = game.page().path(lang);
            let (_, _, html) = page(path).await;
            let button = format!(
                "<a class=\"bouton\" href=\"{}\">",
                game.url().unwrap_or_default()
            );
            assert_eq!(
                html.matches(&button).count(),
                1,
                "{path}: no button {button}"
            );
        }
    }
}

/// The ticker of every page says where each game stands, in the language of the page, and the
/// readouts of each home page count the games and give the date of the latest post.
#[tokio::test]
async fn the_ticker_and_the_readouts_follow_the_games() {
    for (path, lang, _) in PAGES {
        let (_, _, html) = page(path).await;
        let lang = lang_of(lang);
        for game in GAMES {
            let fact = format!(
                "{} · {} //",
                game.title,
                game.status(lang, &Versions::default())
            );
            assert!(html.contains(&fact), "{path}: the ticker misses {fact:?}");
        }
    }
    let latest = POSTS.first().expect("the journal should have a post").date;
    for (home, _) in HOMES {
        let (_, _, html) = page(home).await;
        for readout in [
            format!("<dd>{:02}</dd>", GAMES.len()),
            format!("<dd>{latest}</dd>"),
        ] {
            assert!(html.contains(&readout), "{home}: no readout {readout}");
        }
    }
}

/// The Worker gives the router the latest release of each game on GitHub: the ticker, the
/// catalogue and the games panel of every page show it instead of the version of the build, in
/// both languages, the page of an unknown address included. A game GitHub gave no version for
/// keeps the version of the build.
#[tokio::test]
async fn every_page_shows_the_versions_read_from_github() {
    let tuckline = GAMES
        .iter()
        .find(|game| game.title == "Tuckline")
        .expect("Tuckline should be in the catalogue");
    let others: Vec<_> = GAMES
        .iter()
        .filter(|game| game.title != tuckline.title)
        .collect();
    let repo = tuckline.repo().expect("Tuckline should have a repository");
    let versions = Versions::default().with(repo, "9.8.7".to_owned());
    let built = Versions::default();
    let paths = PAGES
        .iter()
        .map(|(path, lang, _)| (*path, *lang))
        .chain([("/nulle-part", "en"), ("/eu/nulle-part", "eu")]);
    for (path, lang) in paths {
        let lang = lang_of(lang);
        let (_, _, body) = get_from(router_with(versions.clone()), path).await;
        let html = String::from_utf8(body).expect("a page should be UTF-8");
        let read = tuckline.status(lang, &versions);
        assert!(read.ends_with("v9.8.7"), "{read}");
        let fact = format!("Tuckline · {read} //");
        assert!(html.contains(&fact), "{path}: the ticker misses {fact:?}");
        let stale = format!("Tuckline · {} //", tuckline.status(lang, &built));
        assert!(!html.contains(&stale), "{path}: the ticker shows {stale:?}");
        for game in &others {
            let fact = format!("{} · {} //", game.title, game.status(lang, &built));
            assert!(html.contains(&fact), "{path}: the ticker misses {fact:?}");
        }
    }
    for (path, lang) in catalogues() {
        let (_, _, body) = get_from(router_with(versions.clone()), path).await;
        let html = String::from_utf8(body).expect("a page should be UTF-8");
        let status = format!(
            "<span class=\"statut\">{}</span>",
            tuckline.status(lang, &versions)
        );
        assert!(html.contains(&status), "{path}: no entry with {status}");
    }
}

#[tokio::test]
async fn the_files_answer_with_their_type() {
    for (path, content_type) in [
        ("/style.css", "text/css; charset=utf-8"),
        ("/console.js", "text/javascript; charset=utf-8"),
        ("/logo.svg", "image/svg+xml"),
        ("/favicon.svg", "image/svg+xml"),
        ("/apple-touch-icon.png", "image/png"),
        ("/logo.png", "image/png"),
        ("/og.png", "image/png"),
        ("/feed.xml", "application/atom+xml; charset=utf-8"),
        ("/fr/feed.xml", "application/atom+xml; charset=utf-8"),
        ("/es/feed.xml", "application/atom+xml; charset=utf-8"),
        ("/eu/feed.xml", "application/atom+xml; charset=utf-8"),
        ("/sitemap.xml", "application/xml; charset=utf-8"),
        ("/robots.txt", "text/plain; charset=utf-8"),
    ] {
        let (status, headers, body) = get(path).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(
            header_of(&headers, &header::CONTENT_TYPE),
            content_type,
            "{path}"
        );
        assert!(!body.is_empty(), "{path}");
        assert_security_headers(path, &headers);
    }
}

/// iOS ignores the SVG favicon: every page names the PNG icon of the home screen and the label
/// under it, and that icon is a 180 × 180 PNG without transparency, which iOS would paint black.
#[tokio::test]
async fn every_page_gives_ios_its_home_screen_icon() {
    let paths = PAGES
        .iter()
        .map(|(path, _, _)| *path)
        .chain(["/nulle-part"]);
    for path in paths {
        let (_, _, html) = page(path).await;
        assert!(
            html.contains(r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png">"#),
            "{path}: no iOS icon"
        );
        assert!(
            html.contains(r#"<meta name="apple-mobile-web-app-title" content="Flipstim">"#),
            "{path}: no label for the home screen"
        );
    }
    let (_, headers, png) = get("/apple-touch-icon.png").await;
    assert_eq!(
        header_of(&headers, &header::CACHE_CONTROL),
        "public, max-age=86400"
    );
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "not a PNG");
    // The IHDR chunk follows the signature: its length and its name, then the width, the height,
    // the bit depth and the colour type, 2 for RGB without alpha.
    assert_eq!(&png[12..16], b"IHDR");
    let size = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().expect("four bytes"));
    assert_eq!(
        (size(16), size(20)),
        (180, 180),
        "the icon should be 180 × 180"
    );
    assert_eq!(png[25], 2, "the icon should be RGB, without alpha");
}

/// Every font the style sheet names is served, as a font kept a year.
#[tokio::test]
async fn every_font_of_the_style_sheet_is_served() {
    let (_, _, style) = get("/style.css").await;
    let style = String::from_utf8(style).expect("the style sheet should be UTF-8");
    let fonts: Vec<&str> = style
        .split("url(")
        .skip(1)
        .filter_map(|rest| rest.split(')').next())
        .collect();
    assert_eq!(fonts.len(), 3, "the style sheet should name three fonts");
    for font in fonts {
        let (status, headers, body) = get(font).await;
        assert_eq!(status, StatusCode::OK, "{font}");
        assert_eq!(header_of(&headers, &header::CONTENT_TYPE), "font/woff2");
        assert_eq!(
            header_of(&headers, &header::CACHE_CONTROL),
            "public, max-age=31536000, immutable"
        );
        assert!(body.starts_with(b"wOF2"), "{font}: not a WOFF2 file");
    }
    let (status, _, _) = get("/fonts/inconnue.woff2").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// The page of the navigation is marked, and only that one, in every language.
#[tokio::test]
async fn the_navigation_marks_the_current_page() {
    for (path, link) in [
        (
            "/journal",
            "<a href=\"/journal\" aria-current=\"page\">Journal</a>",
        ),
        (
            "/fr/studio",
            "<a href=\"/fr/studio\" aria-current=\"page\">Studio</a>",
        ),
    ] {
        let (_, _, html) = page(path).await;
        assert!(html.contains(link), "{path}: not marked");
        assert_eq!(html.matches("aria-current=\"page\"").count(), 1, "{path}");
    }
    for (home, _) in HOMES {
        let (_, _, html) = page(home).await;
        assert!(!html.contains("aria-current=\"page\""), "{home}");
    }
}

/// The page of every game is under the catalogue, with the same name in every language, and no
/// two games share a title, which names a game in the content.
#[tokio::test]
async fn every_game_has_its_page_under_the_catalogue() {
    for (index, game) in GAMES.iter().enumerate() {
        assert_eq!(game.page(), Page::Game(index), "{}", game.title);
        let names: Vec<&str> = Lang::ALL
            .iter()
            .map(|lang| {
                let prefix = format!("{}/", Page::Games.path(lang));
                game.path
                    .get(lang)
                    .strip_prefix(&prefix)
                    .unwrap_or_else(|| panic!("{}: not under {prefix}", game.title))
            })
            .collect();
        assert!(names.windows(2).all(|pair| pair[0] == pair[1]), "{names:?}");
        assert_eq!(
            GAMES
                .iter()
                .filter(|other| other.title == game.title)
                .count(),
            1,
            "{}: two games share the title",
            game.title
        );
    }
}

/// Every capture a game declares is served, as a WebP image of the size it declares, and so is
/// its thumbnail, [`THUMBNAIL_WIDTH`] pixels wide. The captures stay light for the
/// visitor and the repository.
#[tokio::test]
async fn every_capture_is_served_at_its_size() {
    let mut total = 0;
    for capture in GAMES.iter().flat_map(|game| game.captures) {
        for (path, size) in [
            (capture.src(), (capture.width, capture.height)),
            (
                capture.thumbnail(),
                (THUMBNAIL_WIDTH, capture.thumbnail_height()),
            ),
        ] {
            let (status, headers, body) = get(&path).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert_eq!(
                header_of(&headers, &header::CONTENT_TYPE),
                "image/webp",
                "{path}"
            );
            assert_eq!(webp_size(&body), size, "{path}");
            assert!(capture.width <= 1600, "{path}: wider than 1600 pixels");
            total += body.len();
        }
    }
    assert!(total < 6_000_000, "the captures weigh {total} bytes");
    let (status, _, _) = get("/images/inconnue.webp").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// Every image a page names, in an `<img>` or its sharing card, answers with an image.
#[tokio::test]
async fn every_image_a_page_names_answers() {
    for (path, _, _) in PAGES {
        let (_, _, html) = page(path).await;
        let card = meta(&html, "og:image").unwrap_or_else(|| panic!("{path}: no card"));
        let card = card
            .strip_prefix(SITE)
            .unwrap_or_else(|| panic!("{path}: the card {card} is not on the site"));
        for src in values(&html, "<img", "src").into_iter().chain([card]) {
            let (status, headers, _) = get(src).await;
            assert_eq!(status, StatusCode::OK, "{path}: {src}");
            assert!(
                header_of(&headers, &header::CONTENT_TYPE).starts_with("image/"),
                "{path}: {src} is not an image"
            );
        }
        for img in html.split("<img").skip(1) {
            let tag = img.split('>').next().unwrap_or_default();
            for attribute in [" alt=\"", " width=\"", " height=\""] {
                assert!(
                    tag.contains(attribute),
                    "{path}: <img{tag}> lacks{attribute}"
                );
            }
        }
    }
}

/// Every page gives its title, its description, its canonical address, its address in each
/// language and its sharing card, all on the site; the page of an unknown address gives none of
/// them and asks search engines to skip it.
#[tokio::test]
async fn every_page_gives_its_addresses_and_sharing_card() {
    for (path, code, _) in PAGES {
        let lang = lang_of(code);
        let (_, _, html) = page(path).await;
        let canonical = format!("{SITE}{path}");
        assert!(
            html.contains(&format!("<link rel=\"canonical\" href=\"{canonical}\">")),
            "{path}: no canonical address"
        );
        assert_eq!(meta(&html, "og:url"), Some(canonical.as_str()), "{path}");
        assert_eq!(meta(&html, "og:locale"), Some(lang.locale()), "{path}");
        for (hreflang, href) in switcher(&html) {
            let alternate =
                format!("<link rel=\"alternate\" hreflang=\"{hreflang}\" href=\"{SITE}{href}\">");
            assert!(html.contains(&alternate), "{path}: no {alternate}");
        }
        assert!(html.contains("hreflang=\"x-default\""), "{path}");
        let title = html
            .split("<title>")
            .nth(1)
            .and_then(|rest| rest.split("</title>").next())
            .unwrap_or_default();
        assert!(title.contains("Flipstim"), "{path}: title {title:?}");
        assert_eq!(meta(&html, "og:title"), Some(title), "{path}");
        let description = meta(&html, "description").unwrap_or_default();
        assert!(!description.is_empty(), "{path}: no description");
        assert_eq!(meta(&html, "og:description"), Some(description), "{path}");
        assert_eq!(
            meta(&html, "twitter:card"),
            Some("summary_large_image"),
            "{path}"
        );
        assert!(
            meta(&html, "og:image:alt").is_some_and(|alt| !alt.is_empty()),
            "{path}"
        );
        assert!(!html.contains("noindex"), "{path}");
        assert!(
            html.contains("type=\"application/atom+xml\" title="),
            "{path}: no feed"
        );
    }
    for path in ["/nulle-part", "/fr/nulle-part", "/es/x", "/eu/x"] {
        let (_, _, html) = page(path).await;
        assert!(
            html.contains("<meta name=\"robots\" content=\"noindex\">"),
            "{path}"
        );
        assert!(!html.contains("rel=\"canonical\""), "{path}");
        assert!(meta(&html, "og:url").is_none(), "{path}");
    }
}

/// The page of a game shows its breadcrumb, what is in it, its controls, its captures with their
/// description, its news and the other games, and gives search engines a schema.org VideoGame. A
/// game without captures has no section for them.
#[tokio::test]
async fn the_page_of_a_game_shows_what_is_in_it() {
    for lang in Lang::ALL {
        let t = lang.texts();
        for game in GAMES {
            let path = game.page().path(lang);
            let (_, _, html) = page(path).await;
            assert!(
                html.contains(&format!(
                    "<a href=\"{}\">{}</a>",
                    Page::Games.path(lang),
                    t.frame.games
                )),
                "{path}: no breadcrumb"
            );
            for feature in game.features {
                let item = format!("<li>{}</li>", feature.get(lang).replace('\'', "&#39;"));
                assert!(html.contains(&item), "{path}: no {item}");
            }
            for control in game.controls {
                let row = format!(
                    "<tr><td>{}</td><td>{}</td></tr>",
                    control.keys.get(lang),
                    control.action.get(lang).replace('\'', "&#39;")
                );
                assert!(html.contains(&row), "{path}: no {row}");
            }
            assert_eq!(
                html.contains("<h2 id=\"captures\">"),
                !game.captures.is_empty(),
                "{path}: the captures section"
            );
            for capture in game.captures {
                let alt = format!("alt=\"{}\"", capture.alt.get(lang).replace('\'', "&#39;"));
                assert!(html.contains(&alt), "{path}: no {alt}");
            }
            for post in game.posts() {
                let link = format!("href=\"{}\"", post.href(lang));
                assert!(html.contains(&link), "{path}: no news {link}");
            }
            for other in game.others() {
                let link = format!(
                    "<a href=\"{}\">{}</a>",
                    other.page().path(lang),
                    other.title
                );
                assert!(html.contains(&link), "{path}: no link {link}");
            }
            let data = html
                .split("<script type=\"application/ld+json\">")
                .nth(1)
                .and_then(|rest| rest.split("</script>").next())
                .unwrap_or_else(|| panic!("{path}: no structured data"));
            let data: serde_json::Value =
                serde_json::from_str(data).unwrap_or_else(|error| panic!("{path}: {error}"));
            assert_eq!(data["@type"], "VideoGame", "{path}");
            assert_eq!(data["name"], game.title, "{path}");
            assert_eq!(data["url"], format!("{SITE}{path}"), "{path}");
        }
    }
}

/// Every post has its own slug and names a game of the catalogue, if any; the newest post of a
/// game, the articles aside, names its version, so the site never shows an older version than its journal. The journal
/// holds an anchor for each post, and the system bar of every page leads to the latest one.
#[tokio::test]
async fn the_journal_and_the_system_bar_lead_to_the_posts() {
    for post in POSTS {
        assert_eq!(
            POSTS.iter().filter(|other| other.slug == post.slug).count(),
            1,
            "{}: two posts share the slug",
            post.slug
        );
        if let Some(title) = post.game {
            assert!(GAMES.iter().any(|game| game.title == title), "{title}");
        }
    }
    let built = Versions::default();
    for game in GAMES {
        let (Some(post), Some(version)) = (
            game.posts().find(|post| post.article.is_none()),
            game.version(&built),
        ) else {
            continue;
        };
        let release: Vec<&str> = version.split('.').take(2).collect();
        let named = format!("{} {}", game.title, release.join("."));
        assert!(
            post.title.en.starts_with(&named),
            "{}: the newest post is {:?}, the version {version}",
            game.title,
            post.title.en
        );
    }
    let latest = POSTS.first().expect("the journal should have a post");
    for lang in Lang::ALL {
        let (_, _, html) = page(Page::Journal.path(lang)).await;
        for post in POSTS {
            assert!(
                html.contains(&format!("<li id=\"{}\">", post.slug)),
                "{}",
                post.slug
            );
        }
    }
    for (path, code, _) in PAGES {
        let (_, _, html) = page(path).await;
        let link = format!(
            "<a class=\"annonce\" href=\"{}\">",
            latest.href(lang_of(code))
        );
        assert!(html.contains(&link), "{path}: no {link}");
    }
}

/// The feed of each language lists every post, the latest first, each with its own id and a link
/// to it in the journal of that language.
#[tokio::test]
async fn the_feeds_list_every_post() {
    for lang in Lang::ALL {
        let path = lang.feed_path();
        let (_, _, body) = get(path).await;
        let xml = String::from_utf8(body).expect("a feed should be UTF-8");
        assert!(
            xml.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed "),
            "{path}"
        );
        assert!(
            xml.contains(&format!("xml:lang=\"{}\"", lang.code())),
            "{path}"
        );
        let latest = POSTS.first().expect("the journal should have a post");
        assert!(
            xml.contains(&format!("<updated>{}T00:00:00Z</updated>", latest.date)),
            "{path}"
        );
        let mut ids: Vec<&str> = xml
            .split("<id>")
            .skip(1)
            .filter_map(|rest| rest.split("</id>").next())
            .collect();
        assert_eq!(
            ids.len(),
            POSTS.len() + 1,
            "{path}: an id per post and the feed"
        );
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(
            ids.len(),
            POSTS.len() + 1,
            "{path}: two entries share an id"
        );
        let mut at = 0;
        for post in POSTS {
            let link = format!("href=\"{SITE}{}\"", post.href(lang));
            let found = xml[at..]
                .find(&link)
                .unwrap_or_else(|| panic!("{path}: no {link}"));
            at += found;
        }
    }
}

/// The sitemap lists every page in every language, each with its address in the others, and
/// every address it lists answers; robots.txt names it.
#[tokio::test]
async fn the_sitemap_lists_every_page_and_robots_names_it() {
    let (_, _, body) = get("/sitemap.xml").await;
    let xml = String::from_utf8(body).expect("the sitemap should be UTF-8");
    let locs: Vec<&str> = xml
        .split("<loc>")
        .skip(1)
        .filter_map(|rest| rest.split("</loc>").next())
        .collect();
    assert_eq!(
        locs.len(),
        PAGES.len(),
        "the sitemap should list every page"
    );
    for (path, _, _) in PAGES {
        assert!(
            locs.contains(&format!("{SITE}{path}").as_str()),
            "no {path}"
        );
    }
    for loc in locs {
        let path = loc.strip_prefix(SITE).expect("an address of the site");
        let (status, _, _) = get(path).await;
        assert_eq!(status, StatusCode::OK, "{loc}");
    }
    let (_, _, robots) = get("/robots.txt").await;
    let robots = String::from_utf8(robots).expect("robots.txt should be UTF-8");
    assert!(
        robots.contains(&format!("Sitemap: {SITE}/sitemap.xml")),
        "{robots}"
    );
}

/// The files Cloudflare serves without the Worker carry the same security headers as the pages:
/// `public/_headers` repeats those of `src/security.rs`, and changing one alone fails here.
#[tokio::test]
async fn the_files_and_the_pages_share_the_security_headers() {
    let (_, page_headers, _) = page("/").await;
    let mut names: Vec<header::HeaderName> = vec![
        header::CONTENT_SECURITY_POLICY,
        header::X_CONTENT_TYPE_OPTIONS,
        header::REFERRER_POLICY,
        header::STRICT_TRANSPORT_SECURITY,
        header::X_FRAME_OPTIONS,
    ];
    names.push(header::HeaderName::from_static("permissions-policy"));
    let file_headers = crate::assets::headers_of("/style.css");
    for name in names {
        let value = header_of(&page_headers, &name);
        assert!(!value.is_empty(), "the pages lack {name}");
        assert_eq!(header_of(&file_headers, &name), value, "{name}");
    }
}

/// No address reads a file outside `public/`, nor the rules of the headers.
#[tokio::test]
async fn no_address_leaves_the_directory_of_the_files() {
    for path in [
        "/_headers",
        "/../Cargo.toml",
        "/images/../../README.md",
        "/images",
    ] {
        let (status, _, _) = get(path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
}

/// The film of a game plays on its page, without sound and with its controls, over its first
/// image; it answers the byte ranges Safari asks for, and stays light.
#[tokio::test]
async fn every_film_plays_on_the_page_of_its_game() {
    for game in GAMES {
        for lang in Lang::ALL {
            let path = game.page().path(lang);
            let (_, _, html) = page(path).await;
            let films = values(&html, "<video", "src");
            assert_eq!(films.len(), usize::from(game.film.is_some()), "{path}");
        }
        let Some(film) = &game.film else { continue };
        let (_, _, poster) = get(&film.poster()).await;
        assert_eq!(
            webp_size(&poster),
            (film.width, film.height),
            "{}",
            film.name
        );
        let (status, headers, whole) = get(&film.src()).await;
        assert_eq!(status, StatusCode::OK, "{}", film.name);
        assert_eq!(header_of(&headers, &header::CONTENT_TYPE), "video/mp4");
        assert_eq!(header_of(&headers, &header::ACCEPT_RANGES), "bytes");
        assert!(whole.len() < 3_000_000, "{} is heavy", film.name);
        let request = Request::get(film.src())
            .header(header::RANGE, "bytes=4-7")
            .body(Body::empty())
            .expect("should build the request");
        let answer = router().oneshot(request).await.expect("should answer");
        assert_eq!(answer.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            header_of(answer.headers(), &header::CONTENT_RANGE),
            format!("bytes 4-7/{}", whole.len())
        );
        let part = to_bytes(answer.into_body(), 100).await.expect("a part");
        assert_eq!(&part[..], b"ftyp", "{}: not an MP4", film.name);
    }
}

/// An article shows its title, every paragraph and its captures, leads to its game, and the
/// journal leads to it.
#[tokio::test]
async fn every_article_has_its_page() {
    let escape = |text: &str| text.replace('\'', "&#39;");
    for post in POSTS {
        let Some(article) = &post.article else {
            continue;
        };
        for lang in Lang::ALL {
            let path = article.path.get(lang);
            let (_, _, html) = page(path).await;
            for section in article.sections {
                for paragraph in section.paragraphs {
                    let text = format!("<p>{}</p>", escape(paragraph.get(lang)));
                    assert!(html.contains(&text), "{path}: no {text}");
                }
                if let Some(name) = section.capture {
                    let image = format!("<img src=\"/images/{name}.webp\"");
                    assert!(html.contains(&image), "{path}: no {image}");
                }
            }
            let (_, _, journal) = page(Page::Journal.path(lang)).await;
            assert!(journal.contains(&format!("href=\"{path}\"")), "{path}");
        }
    }
}
