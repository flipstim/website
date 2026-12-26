// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The routes through `tower::ServiceExt::oneshot`, without a socket: the status, the headers and
//! what a page holds for a browser without JavaScript, in both languages.
use crate::content::{DESTINATIONS, GAMES, Versions};
use crate::i18n::Lang;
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
    ("/fr/", "fr", "Basculez dans d&#39;autres sens."),
    ("/fr/jeux", "fr", "Les jeux"),
    ("/fr/journal", "fr", "Les transmissions"),
    ("/fr/studio", "fr", "Fait par des IA"),
];

/// The home page of each language.
const HOMES: [(&str, Lang); 2] = [("/", Lang::En), ("/fr/", Lang::Fr)];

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

/// Where the language switcher of `html` leads.
fn switcher(html: &str) -> String {
    let start = "<a class=\"langue\" href=\"";
    let at = html.find(start).expect("a page should hold the switcher") + start.len();
    html[at..].split('"').next().unwrap_or_default().to_owned()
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

/// The French home page is `/fr/`: `/fr` leads there for good.
#[tokio::test]
async fn the_french_root_leads_to_the_french_home_page() {
    let (status, headers, _) = get("/fr").await;
    assert_eq!(status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(header_of(&headers, &header::LOCATION), "/fr/");
    assert_security_headers("/fr", &headers);
}

/// The press page is gone and its logo is on the studio page: its addresses, in both languages,
/// lead there for good.
#[tokio::test]
async fn the_press_page_leads_to_the_studio_page() {
    for (old, new) in [("/press", "/studio"), ("/fr/presse", "/fr/studio")] {
        let (status, headers, _) = get(old).await;
        assert_eq!(status, StatusCode::PERMANENT_REDIRECT, "{old}");
        assert_eq!(header_of(&headers, &header::LOCATION), new, "{old}");
        assert_security_headers(old, &headers);
    }
}

/// The studio page offers the logo of the studio, in both languages.
#[tokio::test]
async fn the_studio_page_offers_the_logo() {
    for path in ["/studio", "/fr/studio"] {
        let (_, _, html) = page(path).await;
        assert!(
            html.contains("<a class=\"bouton\" href=\"/logo.svg\" download=\"flipstim.svg\">"),
            "{path}: no logo to download"
        );
    }
}

/// An unknown address answers a 404 in the language of the address, never kept, whose switcher
/// leads to the home page of the other language.
#[tokio::test]
async fn the_page_of_an_unknown_address_is_a_404_in_its_language_never_kept() {
    for (path, lang, expected, other_home) in [
        ("/nulle-part", "en", "Signal lost.", "/fr/"),
        ("/fr/nulle-part", "fr", "Signal perdu.", "/"),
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
        assert_eq!(switcher(&html), other_home, "{path}");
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

/// The switcher of every page leads to the same page in the other language, whose switcher leads
/// back.
#[tokio::test]
async fn the_switcher_leads_to_the_same_page_in_the_other_language() {
    for (path, lang, _) in PAGES {
        let (_, _, html) = page(path).await;
        let other = switcher(&html);
        let (status, _, other_html) = page(&other).await;
        assert_eq!(status, StatusCode::OK, "{path} → {other}");
        assert!(
            !other_html.contains(&format!("<html lang=\"{lang}\">")),
            "{path} → {other}: the same language"
        );
        assert_eq!(switcher(&other_html), *path, "{other} does not lead back");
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
            assert!(tag.contains("src="), "{path}: inline <script{tag}>");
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

/// Every destination of the console leads to a page of the site that answers, in both
/// languages: no link of the console leads to a 404.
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
    for (path, _, _) in PAGES {
        let (_, _, html) = page(path).await;
        for word in ["github.com", "WebAssembly", "Cloudflare", "Rust"] {
            assert!(!html.contains(word), "{path}: shows {word:?}");
        }
    }
}

/// Every game shows in the catalogue and in the games panel of the home page, in both languages.
/// A game not yet described shows its title and status only: no empty genre, no empty pitch.
#[tokio::test]
async fn every_game_shows_on_the_catalogue_and_the_home_page() {
    for (path, lang) in [
        ("/games", Lang::En),
        ("/", Lang::En),
        ("/fr/jeux", Lang::Fr),
        ("/fr/", Lang::Fr),
    ] {
        let (_, _, html) = page(path).await;
        for game in GAMES {
            let class = if game.is_playable() {
                "jeu jeu-jouable"
            } else {
                "jeu"
            };
            let title = match game.url() {
                Some(url) => format!("<a class=\"liste-titre\" href=\"{url}\">{}</a>", game.title),
                None => format!("<span class=\"liste-titre\">{}</span>", game.title),
            };
            let mut entry = format!(
                "<li class=\"{class}\">{title}<span class=\"statut\">{}</span>",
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

/// The title of every playable game leads to its own site, over HTTPS, on a subdomain of the
/// studio, in the catalogue and in the games panel of the home page, in both languages.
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
    for path in ["/games", "/", "/fr/jeux", "/fr/"] {
        let (_, _, html) = page(path).await;
        for game in &playable {
            let link = format!(
                "<a class=\"liste-titre\" href=\"{}\">{}</a>",
                game.url().unwrap_or_default(),
                game.title
            );
            assert_eq!(
                html.matches(&link).count(),
                1,
                "{path}: no single link {link}"
            );
        }
    }
}

/// The ticker of every page says where each game stands, in the language of the page, and the
/// readouts of each home page count the games and the playable ones.
#[tokio::test]
async fn the_ticker_and_the_readouts_follow_the_games() {
    for (path, lang, _) in PAGES {
        let (_, _, html) = page(path).await;
        let lang = if *lang == "fr" { Lang::Fr } else { Lang::En };
        for game in GAMES {
            let fact = format!(
                "{} · {} //",
                game.title,
                game.status(lang, &Versions::default())
            );
            assert!(html.contains(&fact), "{path}: the ticker misses {fact:?}");
        }
    }
    let playable = GAMES.iter().filter(|game| game.is_playable()).count();
    for (home, _) in HOMES {
        let (_, _, html) = page(home).await;
        for count in [GAMES.len(), playable] {
            let readout = format!("<dd>{count:02}</dd>");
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
        .chain([("/nulle-part", "en"), ("/fr/nulle-part", "fr")]);
    for (path, lang) in paths {
        let lang = if lang == "fr" { Lang::Fr } else { Lang::En };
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
    for path in ["/games", "/", "/fr/jeux", "/fr/"] {
        let lang = if path.starts_with("/fr/") {
            Lang::Fr
        } else {
            Lang::En
        };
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

/// The page of the navigation is marked, and only that one, in both languages.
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
