// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The films of the games in parts. Safari only plays a film whose server answers a `Range`
//! request with a 206 and the bytes it asked for, and Cloudflare answers the files of a Worker
//! whole, with a 200. So the Worker runs for the films (`run_worker_first` of `wrangler.jsonc`),
//! reads the file from Cloudflare and cuts it here. The local server does the same.
use axum::{
    body::Body,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};

/// Where the films are: the addresses that start with it.
pub(crate) const FILMS: &str = "/videos/";

/// What a `Range` header asks of a file.
#[derive(Debug, PartialEq, Eq)]
enum Part {
    /// The whole file: no range, or one this site does not cut (several ranges, another unit),
    /// which HTTP allows a server to ignore.
    Whole,
    /// The bytes from the first to the last one, both included.
    Bytes(usize, usize),
    /// A range that starts after the end of the file.
    Outside,
}

/// The part of a file of `length` bytes that `range`, the value of a `Range` header, asks for.
fn part(range: Option<&str>, length: usize) -> Part {
    let Some((first, last)) = range
        .and_then(|range| range.strip_prefix("bytes="))
        .filter(|range| !range.contains(','))
        .and_then(|range| range.split_once('-'))
    else {
        return Part::Whole;
    };
    let end = length.saturating_sub(1);
    match (first.trim().parse::<usize>(), last.trim().parse::<usize>()) {
        // `bytes=-500`: the last 500 bytes.
        (Err(_), Ok(count)) if first.trim().is_empty() => match count {
            0 => Part::Outside,
            _ if length == 0 => Part::Outside,
            _ => Part::Bytes(length.saturating_sub(count), end),
        },
        (Ok(first), _) if first >= length => Part::Outside,
        // `bytes=500-`: from there to the end.
        (Ok(first), Err(_)) if last.trim().is_empty() => Part::Bytes(first, end),
        (Ok(first), Ok(last)) if first <= last => Part::Bytes(first, last.min(end)),
        _ => Part::Whole,
    }
}

/// The answer to a request for the film `bytes`: the part its `Range` asks for, or the whole
/// film, with `headers`.
pub(crate) fn answer(request: &HeaderMap, mut headers: HeaderMap, mut bytes: Vec<u8>) -> Response {
    let length = bytes.len();
    let range = request
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok());
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    // The length is the one of the part: the body sets it.
    headers.remove(header::CONTENT_LENGTH);
    let content_range = |text: String| {
        HeaderValue::from_str(&text).expect("numbers and ASCII should make a header value")
    };
    match part(range, length) {
        Part::Whole => (StatusCode::OK, headers, Body::from(bytes)).into_response(),
        Part::Bytes(first, last) => {
            headers.insert(
                header::CONTENT_RANGE,
                content_range(format!("bytes {first}-{last}/{length}")),
            );
            bytes.truncate(last + 1);
            bytes.drain(..first);
            (StatusCode::PARTIAL_CONTENT, headers, Body::from(bytes)).into_response()
        }
        Part::Outside => {
            headers.insert(
                header::CONTENT_RANGE,
                content_range(format!("bytes */{length}")),
            );
            (StatusCode::RANGE_NOT_SATISFIABLE, headers).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_gives_the_bytes_it_asks_for() {
        for (range, expected) in [
            // What Safari asks first.
            ("bytes=0-1", Part::Bytes(0, 1)),
            ("bytes=0-", Part::Bytes(0, 99)),
            ("bytes=40-59", Part::Bytes(40, 59)),
            ("bytes=40-1000", Part::Bytes(40, 99)),
            ("bytes=-10", Part::Bytes(90, 99)),
            ("bytes=-1000", Part::Bytes(0, 99)),
            ("bytes=100-", Part::Outside),
            ("bytes=-0", Part::Outside),
        ] {
            assert_eq!(part(Some(range), 100), expected, "{range}");
        }
    }

    #[test]
    fn a_range_this_site_does_not_cut_gives_the_whole_file() {
        assert_eq!(part(None, 100), Part::Whole);
        for range in [
            "",
            "bytes=",
            "bytes=-",
            "bytes=a-b",
            "bytes=5-2",
            "bytes=0-1,4-5",
            "lines=0-1",
        ] {
            assert_eq!(part(Some(range), 100), Part::Whole, "{range}");
        }
    }
}
