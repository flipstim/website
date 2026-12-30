// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The files of `public/`: the style sheet, the script of the console, the logos, the icons, the
//! sharing card, the captures and films of the games, and the fonts.
//!
//! In production Cloudflare serves them itself (`assets` of `wrangler.jsonc`): they are not in the
//! WebAssembly module and, the films aside, a request for one does not run the Worker. This
//! module stands in for Cloudflare in the local server and the tests: it reads the same
//! directory, applies the same `public/_headers`, and never compiles for WebAssembly.
use axum::{
    body::Body,
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use std::path::{Component, Path, PathBuf};

/// The directory of the files, in the sources of the site.
const PUBLIC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/public");

/// The rules of the headers of the files, as Cloudflare reads them.
const HEADERS: &str = include_str!("../public/_headers");

/// The file of `public/` at the address `path`, or `None` when there is none: the router then
/// answers as it does for any unknown address.
pub(crate) fn file(path: &str, request: &HeaderMap) -> Option<Response> {
    let relative = Path::new(path.strip_prefix('/')?);
    // Only plain names: an address never leaves the directory. `_headers` is not served.
    let plain = relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if !plain || path == "/_headers" {
        return None;
    }
    let file: PathBuf = Path::new(PUBLIC).join(relative);
    let content_type = content_type(file.extension()?.to_str()?)?;
    let bytes = std::fs::read(&file).ok()?;
    let mut headers = headers_of(path);
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    if path.starts_with(crate::range::FILMS) {
        return Some(crate::range::answer(request, headers, bytes));
    }
    Some((StatusCode::OK, headers, Body::from(bytes)).into_response())
}

/// The `Content-Type` Cloudflare gives a file, by its extension.
fn content_type(extension: &str) -> Option<&'static str> {
    Some(match extension {
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "mp4" => "video/mp4",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "txt" => "text/plain; charset=utf-8",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        _ => return None,
    })
}

/// The headers `public/_headers` gives the file at `path`: those of every rule whose pattern is
/// the path, or a prefix of it when the pattern ends with `*`.
pub(crate) fn headers_of(path: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    let mut applies = false;
    for line in HEADERS.lines() {
        let rule = line.trim();
        if rule.is_empty() || rule.starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') {
            applies = match rule.strip_suffix('*') {
                Some(prefix) => path.starts_with(prefix),
                None => rule == path,
            };
        } else if applies {
            let (name, value) = rule.split_once(": ").expect("a header should have a value");
            let name: HeaderName = name.parse().expect("a header should have a valid name");
            // Cloudflare joins the values of two rules with a comma: a mistake for these headers.
            let twice = headers.insert(name, HeaderValue::from_static(value));
            assert!(twice.is_none(), "{path}: two rules set {rule}");
        }
    }
    headers
}
