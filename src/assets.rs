// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The files embedded in the binary and their routes: the style sheet, the script of the console,
//! the logos, the icon of the iOS home screen, the sharing card, the captures of the games and
//! the fonts.
//!
//! Every file is part of the Worker, so the captures stay few and small: WebP, 1600 pixels wide
//! at most, with a 640-pixel thumbnail (`make capture`).
use axum::{
    extract::Path,
    http::{HeaderName, StatusCode, header},
};

/// `Cache-Control` of a file whose address does not change with its content.
const CACHE_SITE: &str = "public, max-age=300";

/// `Cache-Control` of a logo.
const CACHE_DAY: &str = "public, max-age=86400";

/// `Cache-Control` of a font: its file name holds its version, so a new version changes address
/// and the browser may keep a file a year without asking again.
const CACHE_YEAR: &str = "public, max-age=31536000, immutable";

/// A file embedded in the binary, with its `Content-Type` and `Cache-Control` headers.
pub(crate) type File<T> = ([(HeaderName, &'static str); 2], T);

fn text(content_type: &'static str, cache: &'static str, body: &'static str) -> File<&'static str> {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, cache),
        ],
        body,
    )
}

/// GET /style.css
pub(crate) async fn style() -> File<&'static str> {
    text(
        "text/css; charset=utf-8",
        CACHE_SITE,
        include_str!("../web/style.css"),
    )
}

/// GET /console.js
pub(crate) async fn console_script() -> File<&'static str> {
    text(
        "text/javascript; charset=utf-8",
        CACHE_SITE,
        include_str!("../web/console.js"),
    )
}

/// GET /logo.svg
pub(crate) async fn logo() -> File<&'static str> {
    text(
        "image/svg+xml",
        CACHE_DAY,
        include_str!("../assets/logo/flipstim.svg"),
    )
}

/// A PNG file, kept a day.
fn png(bytes: &'static [u8]) -> File<&'static [u8]> {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, CACHE_DAY),
        ],
        bytes,
    )
}

/// GET /logo.png: the logo for the press, 512 pixels wide. `make icons` draws it from
/// `assets/logo/flipstim.svg`.
pub(crate) async fn logo_png() -> File<&'static [u8]> {
    png(include_bytes!("../assets/logo/flipstim.png"))
}

/// GET /og.png: the sharing card of the pages without a capture, 1200 × 630. `make card` draws it
/// from `assets/logo/og-card.svg`.
pub(crate) async fn card() -> File<&'static [u8]> {
    png(include_bytes!("../assets/logo/og.png"))
}

/// GET /images/{file}: a capture of a game or its thumbnail, as `src/content.rs` declares them.
pub(crate) async fn image(Path(file): Path<String>) -> Result<File<&'static [u8]>, StatusCode> {
    let bytes: &'static [u8] = match file.as_str() {
        "last-cabin-title.webp" => include_bytes!("../assets/images/last-cabin-title.webp"),
        "last-cabin-title-small.webp" => {
            include_bytes!("../assets/images/last-cabin-title-small.webp")
        }
        "tuckline-loading.webp" => include_bytes!("../assets/images/tuckline-loading.webp"),
        "tuckline-loading-small.webp" => {
            include_bytes!("../assets/images/tuckline-loading-small.webp")
        }
        "tuckline-title.webp" => include_bytes!("../assets/images/tuckline-title.webp"),
        "tuckline-title-small.webp" => include_bytes!("../assets/images/tuckline-title-small.webp"),
        "txapela-opening.webp" => include_bytes!("../assets/images/txapela-opening.webp"),
        "txapela-opening-small.webp" => {
            include_bytes!("../assets/images/txapela-opening-small.webp")
        }
        _ => return Err(StatusCode::NOT_FOUND),
    };
    Ok((
        [
            (header::CONTENT_TYPE, "image/webp"),
            (header::CACHE_CONTROL, CACHE_DAY),
        ],
        bytes,
    ))
}

/// GET /favicon.svg
pub(crate) async fn favicon() -> File<&'static str> {
    text(
        "image/svg+xml",
        CACHE_DAY,
        include_str!("../assets/logo/favicon.svg"),
    )
}

/// GET /apple-touch-icon.png: the icon of the site on an iOS home screen. iOS ignores the SVG
/// favicon: without this PNG it draws the first letter of the title on a plain tile. The PNG is
/// opaque, since iOS paints transparent pixels black, and square, since iOS rounds the corners
/// itself. `make icons` draws it from `assets/logo/apple-touch-icon.svg`.
pub(crate) async fn apple_touch_icon() -> File<&'static [u8]> {
    png(include_bytes!("../assets/logo/apple-touch-icon.png"))
}

/// GET /fonts/{file}: the fonts of the pages, served by the site, so the browser never calls
/// Google Fonts. Their licence is in `assets/fonts/`.
pub(crate) async fn font(Path(file): Path<String>) -> Result<File<&'static [u8]>, StatusCode> {
    let bytes: &'static [u8] = match file.as_str() {
        "oxanium-v21-latin.woff2" => include_bytes!("../assets/fonts/oxanium-v21-latin.woff2"),
        "ibm-plex-mono-v23-latin-400.woff2" => {
            include_bytes!("../assets/fonts/ibm-plex-mono-v23-latin-400.woff2")
        }
        "ibm-plex-mono-v23-latin-500.woff2" => {
            include_bytes!("../assets/fonts/ibm-plex-mono-v23-latin-500.woff2")
        }
        _ => return Err(StatusCode::NOT_FOUND),
    };
    Ok((
        [
            (header::CONTENT_TYPE, "font/woff2"),
            (header::CACHE_CONTROL, CACHE_YEAR),
        ],
        bytes,
    ))
}
