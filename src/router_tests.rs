// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The routes through `tower::ServiceExt::oneshot`, without a socket: the status, the headers and
//! what a page holds for a browser without JavaScript.
use crate::content::DESTINATIONS;
use crate::router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, StatusCode, header};
use tower::ServiceExt as _;

/// The pages of the site, each one with the text its `<h1>` holds.
const PAGES: &[(&str, &str)] = &[
    ("/", "Basculez dans d'autres sens."),
    ("/jeux", "Les jeux"),
    ("/journal", "Les transmissions"),
    ("/studio", "Fait par des IA"),
    ("/presse", "Kit presse"),
];

/// Asks the router for `path` and returns the status, the headers and the body of its answer.
async fn get(path: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let request = Request::get(path)
        .body(Body::empty())
        .expect("should build the request");
    let response = router()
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
async fn every_page_answers_its_html_with_the_security_headers() {
    for (path, heading) in PAGES {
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
            html.contains(&format!("<h1>{heading}</h1>")),
            "{path}: no <h1> {heading:?}"
        );
    }
}

#[tokio::test]
async fn the_page_of_an_unknown_address_is_a_404_never_kept() {
    let (status, headers, html) = page("/nulle-part").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(header_of(&headers, &header::CACHE_CONTROL), "no-store");
    assert_security_headers("/nulle-part", &headers);
    assert!(html.contains("Signal perdu."));
}

/// The policy forbids inline code: a `<script>` without `src` or a `style` attribute would be
/// blocked by the browser, so no page may hold one.
#[tokio::test]
async fn no_page_holds_inline_script_or_style() {
    for (path, _) in PAGES {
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

/// Without JavaScript, the console is a list of links: each destination reaches its page, and the
/// home page holds the panel the script opens for it.
#[tokio::test]
async fn the_console_works_without_javascript() {
    let (_, _, html) = page("/").await;
    for destination in DESTINATIONS {
        let link = format!(
            "<a class=\"destination\" href=\"{}\" data-panel=\"{}\"",
            destination.path, destination.id
        );
        assert!(html.contains(&link), "no link {link}");
        let panel = format!("class=\"panneau\" data-panel=\"{}\"", destination.id);
        assert!(html.contains(&panel), "no panel {panel}");
    }
    // The field and the tip need the script: hidden without it.
    assert!(html.contains("id=\"console-q\""));
    for line in html.lines().filter(|line| line.contains("data-js")) {
        assert!(line.contains(" hidden"), "shown without the script: {line}");
    }
}

/// A page whose destination is local answers: no link of the console leads to a 404.
#[tokio::test]
async fn every_local_destination_has_its_page() {
    for destination in DESTINATIONS
        .iter()
        .filter(|destination| destination.path.starts_with('/'))
    {
        let (status, _, _) = get(destination.path).await;
        assert_eq!(status, StatusCode::OK, "{}", destination.path);
    }
}

#[tokio::test]
async fn the_files_answer_with_their_type() {
    for (path, content_type) in [
        ("/style.css", "text/css; charset=utf-8"),
        ("/console.js", "text/javascript; charset=utf-8"),
        ("/logo.svg", "image/svg+xml"),
        ("/favicon.svg", "image/svg+xml"),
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
    assert_eq!(fonts.len(), 4, "the style sheet should name four fonts");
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

/// The page of the navigation is marked, and only that one.
#[tokio::test]
async fn the_navigation_marks_the_current_page() {
    let (_, _, html) = page("/journal").await;
    assert!(html.contains("<a href=\"/journal\" aria-current=\"page\">Journal</a>"));
    assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
    let (_, _, home) = page("/").await;
    assert!(!home.contains("aria-current=\"page\""));
}
