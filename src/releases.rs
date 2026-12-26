// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The latest version of each playable game, read by the Worker from the releases of its GitHub
//! repository (`GET /repos/{repo}/releases/latest`), so a game released shows its new version
//! without a new build of the site.
//!
//! GitHub never fails a page: a game whose release cannot be read keeps the version read before,
//! or else the one this build knows (see [`crate::content::Versions`]). The Worker keeps what it
//! read for [`KEEP_SECONDS`] in the memory of its isolate, so a page seldom waits for GitHub; it
//! also asks Cloudflare to keep the answers of GitHub as long, which may spare other isolates a
//! request. Without the `GITHUB_TOKEN` secret, GitHub answers 60 requests an hour to an address
//! that Workers share: the versions are then read when GitHub allows it.
//!
//! The parsing is plain Rust, tested natively; the requests are only compiled for WebAssembly.
use crate::content::Versions;

/// How long the Worker keeps the versions it read, in seconds: an isolate asks GitHub once per
/// game every five minutes at most. A browser may keep a page five minutes more (`CACHE_PAGE` of
/// `src/pages.rs`), so a new release shows within about ten minutes.
#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(dead_code, reason = "only the Worker asks GitHub")
)]
const KEEP_SECONDS: u16 = 300;

/// The version a release tag names: `v0.2.0` → `0.2.0`. `None` for any other tag than numbers
/// separated by dots, with or without a leading `v`: a page never shows a tag it cannot vouch for.
pub(crate) fn version_of_tag(tag: &str) -> Option<&str> {
    let version = tag.strip_prefix('v').unwrap_or(tag);
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    version.split('.').all(is_number).then_some(version)
}

/// The version of the release GitHub describes in `json`, its answer to
/// `GET /repos/{repo}/releases/latest`. `None` when the answer holds no valid `tag_name`.
pub(crate) fn version_of_release(json: &str) -> Option<String> {
    let release: serde_json::Value = serde_json::from_str(json).ok()?;
    let tag = release.get("tag_name")?.as_str()?;
    version_of_tag(tag).map(str::to_owned)
}

/// `kept`, the versions read before, with each version just `read`: a game whose release could
/// not be read (`None`) keeps the version read before it.
pub(crate) fn updated(
    kept: Versions,
    read: impl IntoIterator<Item = (&'static str, Option<String>)>,
) -> Versions {
    read.into_iter()
        .fold(kept, |versions, (repo, version)| match version {
            Some(version) => versions.with(repo, version),
            None => versions,
        })
}

/// The requests to GitHub, from the Worker.
#[cfg(target_arch = "wasm32")]
mod github {
    use super::{KEEP_SECONDS, updated, version_of_release};
    use crate::content::{GAMES, Game, Versions};
    use futures_util::future::{Either, join_all, select};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::pin::pin;
    use std::time::Duration;
    use worker::{CfProperties, Date, Delay, Fetch, Headers, Request, RequestInit};

    /// How long a request to GitHub may take before the page goes on without it.
    const TIMEOUT: Duration = Duration::from_millis(1500);

    /// The client GitHub sees: it refuses any request without a `User-Agent`.
    const USER_AGENT: &str = "flipstim-website";

    thread_local! {
        /// The versions read last and when, in milliseconds since the epoch. The isolate of a
        /// Worker runs one thread and serves many requests: what it read stays for the next ones.
        static KEPT: RefCell<Option<(u64, Versions)>> = const { RefCell::new(None) };
    }

    /// The latest version of each playable game: the versions kept when they are recent, or else
    /// read again from GitHub, with `token` when the Worker has one.
    pub(crate) async fn latest(token: Option<&str>) -> Versions {
        let now = Date::now().as_millis();
        let kept = KEPT.with_borrow(|kept| kept.clone());
        if let Some((read_at, versions)) = &kept
            && now.saturating_sub(*read_at) < u64::from(KEEP_SECONDS) * 1000
        {
            return versions.clone();
        }
        let repos: Vec<&'static str> = GAMES.iter().filter_map(Game::repo).collect();
        let read = join_all(repos.iter().map(|repo| read(repo, token))).await;
        let versions = updated(
            kept.map(|(_, versions)| versions).unwrap_or_default(),
            repos.into_iter().zip(read),
        );
        // A failed read is kept too: GitHub is not asked again before KEEP_SECONDS.
        KEPT.set(Some((now, versions.clone())));
        versions
    }

    /// The version of the latest release of `repo`, or `None`, written to the log, when GitHub
    /// does not give one in time.
    async fn read(repo: &str, token: Option<&str>) -> Option<String> {
        let asked = pin!(ask(repo, token));
        let timeout = pin!(Delay::from(TIMEOUT));
        let answer = select(asked, timeout).await;
        let failure = match answer {
            Either::Left((Ok(version), _)) => return Some(version),
            Either::Left((Err(error), _)) => error.to_string(),
            Either::Right(_) => format!("no answer within {} ms", TIMEOUT.as_millis()),
        };
        crate::log_error(&format!("latest release of {repo}: {failure}"));
        None
    }

    /// Asks GitHub for the latest release of `repo`. It asks Cloudflare to keep a successful
    /// answer [`KEEP_SECONDS`] and never an error, such as the 403 of a spent rate limit: a
    /// request may still reach GitHub, and the memory of the isolate is what bounds them.
    async fn ask(repo: &str, token: Option<&str>) -> worker::Result<String> {
        let headers = Headers::new();
        headers.set("Accept", "application/vnd.github+json")?;
        headers.set("User-Agent", USER_AGENT)?;
        headers.set("X-GitHub-Api-Version", "2022-11-28")?;
        if let Some(token) = token {
            headers.set("Authorization", &format!("Bearer {token}"))?;
        }
        let mut init = RequestInit::new();
        init.with_headers(headers).with_cf_properties(CfProperties {
            cache_everything: Some(true),
            cache_ttl_by_status: Some(HashMap::from([
                ("200-299".to_owned(), i32::from(KEEP_SECONDS)),
                ("300-599".to_owned(), -1),
            ])),
            ..CfProperties::default()
        });
        let url = format!("https://api.github.com/repos/{repo}/releases/latest");
        let mut response = Fetch::Request(Request::new_with_init(&url, &init)?)
            .send()
            .await?;
        let status = response.status_code();
        if status != 200 {
            return Err(worker::Error::RustError(format!(
                "GitHub answered {status}"
            )));
        }
        version_of_release(&response.text().await?)
            .ok_or_else(|| worker::Error::RustError("no valid tag in the release".to_owned()))
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use github::latest;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_gives_its_version_with_or_without_its_v() {
        assert_eq!(version_of_tag("v0.2.0"), Some("0.2.0"));
        assert_eq!(version_of_tag("1.10.3"), Some("1.10.3"));
        assert_eq!(version_of_tag("v2"), Some("2"));
    }

    #[test]
    fn a_tag_that_is_not_a_version_gives_none() {
        for tag in [
            "",
            "v",
            "vv1.0.0",
            "v1..0",
            ".1.0",
            "1.0.",
            "v0.3.0-rc.1",
            "latest",
            "v1.0.0<script>",
            " 1.0.0",
        ] {
            assert_eq!(version_of_tag(tag), None, "{tag:?}");
        }
    }

    #[test]
    fn a_release_gives_the_version_of_its_tag() {
        let json = r#"{"tag_name":"v0.2.0","name":"v0.2.0","draft":false,"prerelease":false}"#;
        assert_eq!(version_of_release(json).as_deref(), Some("0.2.0"));
    }

    #[test]
    fn an_answer_without_a_valid_tag_gives_none() {
        for json in [
            "",
            "not json",
            r#"{"message":"API rate limit exceeded"}"#,
            r#"{"tag_name":42}"#,
            r#"{"tag_name":"nightly"}"#,
        ] {
            assert_eq!(version_of_release(json), None, "{json:?}");
        }
    }

    #[test]
    fn a_release_not_read_keeps_the_version_read_before() {
        let kept = Versions::default()
            .with("flipstim/last-cabin", "0.1.0".to_owned())
            .with("flipstim/tuckline", "0.1.0".to_owned());
        let versions = updated(
            kept,
            [
                ("flipstim/last-cabin", None),
                ("flipstim/tuckline", Some("0.2.0".to_owned())),
                ("flipstim/txapela", None),
            ],
        );
        assert_eq!(versions.of("flipstim/last-cabin"), Some("0.1.0"));
        assert_eq!(versions.of("flipstim/tuckline"), Some("0.2.0"));
        assert_eq!(versions.of("flipstim/txapela"), None);
    }
}
