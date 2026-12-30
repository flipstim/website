// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The latest version of each playable game, read by the Worker from the releases of its GitHub
//! repository (`GET /repos/{repo}/releases/latest`), so a game released shows its new version
//! without a new build of the site.
//!
//! No page waits for GitHub. The Worker answers with the versions it knows, and when they are older
//! than [`KEEP_SECONDS`] it reads the new ones after the answer (`wait_until`), for the next
//! pages. What it read stays in the memory of its isolate and in the cache of its data centre,
//! where an isolate that has just started finds it; until something was read, a page shows the
//! versions this build knows (see [`crate::content::Versions`]). A game whose release cannot be read
//! keeps the version read before. Without the `GITHUB_TOKEN` secret, GitHub answers 60 requests an
//! hour to an address that Workers share: the versions are then read when GitHub allows it.
//!
//! The parsing is plain Rust, tested natively; the requests are only compiled for WebAssembly.
use crate::content::{GAMES, Game, Versions};

/// How old the versions may be, in seconds, before the Worker reads them again: an isolate asks
/// GitHub once per game every five minutes at most, and only when a page is asked for. A browser
/// may keep a page five minutes more (`CACHE_PAGE` of `src/pages.rs`).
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

/// `versions` and when they were read, in milliseconds since the epoch, as the cache of the data
/// centre keeps them: `{"read_at":1,"versions":{"flipstim/tuckline":"0.3.0"}}`.
pub(crate) fn to_cache(read_at: u64, versions: &Versions) -> String {
    let known: serde_json::Map<String, serde_json::Value> = GAMES
        .iter()
        .filter_map(Game::repo)
        .filter_map(|repo| Some((repo.to_owned(), versions.of(repo)?.into())))
        .collect();
    serde_json::json!({ "read_at": read_at, "versions": known }).to_string()
}

/// What [`to_cache`] wrote, or `None` when `json` is something else. A game that left the
/// catalogue since is ignored, and so is a version that is not one.
pub(crate) fn of_cache(json: &str) -> Option<(u64, Versions)> {
    let kept: serde_json::Value = serde_json::from_str(json).ok()?;
    let read_at = kept.get("read_at")?.as_u64()?;
    let known = kept.get("versions")?;
    let read = GAMES.iter().filter_map(Game::repo).map(|repo| {
        let version = known.get(repo).and_then(serde_json::Value::as_str);
        (repo, version.and_then(version_of_tag).map(str::to_owned))
    });
    Some((read_at, updated(Versions::default(), read)))
}

/// The requests to GitHub, from the Worker.
#[cfg(target_arch = "wasm32")]
mod github {
    use super::{KEEP_SECONDS, of_cache, to_cache, updated, version_of_release};
    use crate::content::{GAMES, Game, SITE, Versions};
    use futures_util::future::{Either, join_all, select};
    use std::cell::RefCell;
    use std::pin::pin;
    use std::time::Duration;
    use worker::{Cache, Context, Date, Delay, Fetch, Headers, Request, RequestInit, Response};

    /// How long a request to GitHub may take.
    const TIMEOUT: Duration = Duration::from_secs(5);

    /// The client GitHub sees: it refuses any request without a `User-Agent`.
    const USER_AGENT: &str = "flipstim-website";

    /// How long the cache of the data centre keeps the versions, old ones being better than those
    /// of the build: a day.
    const CACHE_CONTROL: &str = "max-age=86400";

    thread_local! {
        /// The versions read last and when, in milliseconds since the epoch. The isolate of a
        /// Worker runs one thread and serves many requests: what it read stays for the next ones.
        static KEPT: RefCell<Option<(u64, Versions)>> = const { RefCell::new(None) };
    }

    /// The name of the versions in the cache: an address of the site that no page has.
    fn cache_key() -> String {
        format!("{SITE}/_versions")
    }

    /// The latest known version of each playable game, at once. When they are old, reads the new
    /// ones from GitHub once the page is sent, with `token` when the Worker has one.
    pub(crate) async fn latest(context: &Context, token: Option<String>) -> Versions {
        let now = Date::now().as_millis();
        let kept = match KEPT.with_borrow(|kept| kept.clone()) {
            Some(kept) => Some(kept),
            None => cached().await,
        };
        let (read_at, versions) = kept.unwrap_or_default();
        if now.saturating_sub(read_at) < u64::from(KEEP_SECONDS) * 1000 {
            KEPT.set(Some((read_at, versions.clone())));
            return versions;
        }
        // Dated now, before the read ends: the requests that come meanwhile do not ask again, and
        // after a failure GitHub is not asked before KEEP_SECONDS.
        KEPT.set(Some((now, versions.clone())));
        context.wait_until(refresh(now, versions.clone(), token));
        versions
    }

    /// Reads the versions from GitHub and keeps them, in the isolate and in the data centre.
    async fn refresh(now: u64, kept: Versions, token: Option<String>) {
        let repos: Vec<&'static str> = GAMES.iter().filter_map(Game::repo).collect();
        let read = join_all(repos.iter().map(|repo| read(repo, token.as_deref()))).await;
        let versions = updated(kept, repos.into_iter().zip(read));
        KEPT.set(Some((now, versions.clone())));
        if let Err(error) = keep(now, &versions).await {
            crate::log_error(&format!("cache of the versions: {error}"));
        }
    }

    /// The versions the cache of the data centre holds, if any.
    async fn cached() -> Option<(u64, Versions)> {
        let mut answer = Cache::default().get(cache_key(), false).await.ok()??;
        of_cache(&answer.text().await.ok()?)
    }

    /// Keeps `versions`, read at `now`, in the cache of the data centre.
    async fn keep(now: u64, versions: &Versions) -> worker::Result<()> {
        let headers = Headers::new();
        headers.set("Cache-Control", CACHE_CONTROL)?;
        let answer = Response::ok(to_cache(now, versions))?.with_headers(headers);
        Cache::default().put(cache_key(), answer).await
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

    /// Asks GitHub for the latest release of `repo`.
    async fn ask(repo: &str, token: Option<&str>) -> worker::Result<String> {
        let headers = Headers::new();
        headers.set("Accept", "application/vnd.github+json")?;
        headers.set("User-Agent", USER_AGENT)?;
        headers.set("X-GitHub-Api-Version", "2022-11-28")?;
        if let Some(token) = token {
            headers.set("Authorization", &format!("Bearer {token}"))?;
        }
        let mut init = RequestInit::new();
        init.with_headers(headers);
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

    #[test]
    fn the_cache_gives_back_the_versions_it_keeps() {
        let versions = Versions::default().with("flipstim/tuckline", "0.4.0".to_owned());
        let (read_at, kept) = of_cache(&to_cache(42, &versions)).expect("should read the cache");
        assert_eq!(read_at, 42);
        assert_eq!(kept.of("flipstim/tuckline"), Some("0.4.0"));
        assert_eq!(kept.of("flipstim/last-cabin"), None);
    }

    #[test]
    fn a_cache_that_holds_something_else_gives_no_version() {
        for json in ["", "[]", r#"{"versions":{}}"#, r#"{"read_at":1}"#] {
            assert!(of_cache(json).is_none(), "{json:?}");
        }
        let json = r#"{"read_at":1,"versions":{"flipstim/tuckline":"<b>","flipstim/gone":"1.0"}}"#;
        let (_, kept) = of_cache(json).expect("should read the cache");
        assert_eq!(kept.of("flipstim/tuckline"), None);
        assert_eq!(kept.of("flipstim/gone"), None);
    }
}
