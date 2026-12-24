// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The two languages of the site: English at the root, French under `/fr/`. Every page has one
//! address per language, given by [`Page::path`], which the router, the navigation and the
//! language switcher all read. The texts of the pages are one [`Texts`] constant per language,
//! in `en.rs` and `fr.rs`: a text missing in one language does not compile.
//!
//! The methods the templates call with a language take it as `impl Borrow<Lang>`: Askama passes
//! the arguments of a call by reference (`&self.lang`), Rust code by value.
mod en;
mod fr;

use std::borrow::Borrow;

/// A language of the site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lang {
    En,
    Fr,
}

impl Lang {
    /// Every language, the default one first.
    pub(crate) const ALL: [Self; 2] = [Self::En, Self::Fr];

    /// Its code, for the `lang` and `hreflang` attributes.
    pub(crate) const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
        }
    }

    /// Its name, written in itself: the language switcher shows it.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
        }
    }

    /// The other language: the one the switcher leads to.
    pub(crate) const fn other(self) -> Self {
        match self {
            Self::En => Self::Fr,
            Self::Fr => Self::En,
        }
    }

    /// The texts of the pages in this language.
    pub(crate) const fn texts(self) -> &'static Texts {
        match self {
            Self::En => &en::TEXTS,
            Self::Fr => &fr::TEXTS,
        }
    }

    /// The language of an address: French under `/fr/`, English anywhere else.
    pub(crate) fn of_path(path: &str) -> Self {
        if path.starts_with("/fr/") {
            Self::Fr
        } else {
            Self::En
        }
    }
}

/// A page of the site, in any language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Home,
    Games,
    Journal,
    Studio,
    Press,
}

impl Page {
    /// Every page of the site.
    pub(crate) const ALL: [Self; 5] = [
        Self::Home,
        Self::Games,
        Self::Journal,
        Self::Studio,
        Self::Press,
    ];

    /// The address of the page in `lang`.
    pub(crate) fn path(self, lang: impl Borrow<Lang>) -> &'static str {
        match (self, *lang.borrow()) {
            (Self::Home, Lang::En) => "/",
            (Self::Games, Lang::En) => "/games",
            (Self::Journal, Lang::En) => "/journal",
            (Self::Studio, Lang::En) => "/studio",
            (Self::Press, Lang::En) => "/press",
            (Self::Home, Lang::Fr) => "/fr/",
            (Self::Games, Lang::Fr) => "/fr/jeux",
            (Self::Journal, Lang::Fr) => "/fr/journal",
            (Self::Studio, Lang::Fr) => "/fr/studio",
            (Self::Press, Lang::Fr) => "/fr/presse",
        }
    }
}

/// A text of the content (a game, a destination, a post) in both languages, side by side: an
/// entry cannot exist in one language only.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tr {
    pub(crate) en: &'static str,
    pub(crate) fr: &'static str,
}

impl Tr {
    /// The text in `lang`.
    pub(crate) fn get(&self, lang: impl Borrow<Lang>) -> &'static str {
        match lang.borrow() {
            Lang::En => self.en,
            Lang::Fr => self.fr,
        }
    }
}

/// The texts of the pages in one language. No text holds markup: where a sentence holds an
/// element, such as `<cite>` or `<kbd>`, the template writes it between two texts.
pub(crate) struct Texts {
    pub(crate) frame: FrameTexts,
    pub(crate) home: HomeTexts,
    pub(crate) games: GamesTexts,
    pub(crate) journal: JournalTexts,
    pub(crate) studio: StudioTexts,
    pub(crate) press: PressTexts,
    pub(crate) not_found: NotFoundTexts,
}

/// The frame of every page: head, header and footer.
pub(crate) struct FrameTexts {
    /// What the studio is: the description of a page without its own, and the lead of the home
    /// page.
    pub(crate) description: &'static str,
    /// The link that skips to the content.
    pub(crate) skip: &'static str,
    /// The name of the main navigation.
    pub(crate) nav: &'static str,
    /// The entries of the navigation, also the start of the title of their page.
    pub(crate) games: &'static str,
    pub(crate) journal: &'static str,
    pub(crate) studio: &'static str,
    pub(crate) press: &'static str,
    pub(crate) console: &'static str,
    /// The line of the footer.
    pub(crate) footer: &'static str,
    /// The ticker under the system bar: what the studio is, before the status of each game.
    pub(crate) ticker: &'static str,
    /// The button of the system bar that stops and starts the animations of the frame: the
    /// ticker, the lights and the sweep of the output.
    pub(crate) motion: &'static str,
}

/// The home page: its heading and its console.
pub(crate) struct HomeTexts {
    pub(crate) kicker: &'static str,
    /// The heading, in two parts: `{title_start} {title_end}`. The second one is set in a block
    /// of the accent colour.
    pub(crate) title_start: &'static str,
    pub(crate) title_end: &'static str,
    /// The readouts beside the lead: the number of games, the number of playable games and the
    /// languages of the site.
    pub(crate) count_games: &'static str,
    pub(crate) count_playable: &'static str,
    pub(crate) count_languages: &'static str,
    /// The title bar of the console.
    pub(crate) console_title: &'static str,
    /// The question of the console, after its `>`.
    pub(crate) prompt: &'static str,
    pub(crate) placeholder: &'static str,
    /// Shown when the filter leaves no destination.
    pub(crate) no_match: &'static str,
    /// The tip of the shortcut, written around its keys: `{tip} ⌘K ({tip_or} Ctrl K) {tip_end}`.
    pub(crate) tip: &'static str,
    pub(crate) tip_or: &'static str,
    pub(crate) tip_end: &'static str,
    /// The name of the area where the chosen destination opens.
    pub(crate) output: &'static str,
    /// The links from the panels to their page.
    pub(crate) all_games: &'static str,
    pub(crate) all_journal: &'static str,
    pub(crate) read_more: &'static str,
    pub(crate) press_page: &'static str,
}

/// The games: their page and their panel of the home page.
pub(crate) struct GamesTexts {
    pub(crate) label: &'static str,
    pub(crate) title: &'static str,
    pub(crate) description: &'static str,
    /// Shown while there is no game.
    pub(crate) empty: &'static str,
    pub(crate) follow: &'static str,
    /// The status of a game: playable, before its version, or in the works.
    pub(crate) playable: &'static str,
    pub(crate) in_the_works: &'static str,
}

/// The journal: its page and its panel of the home page.
pub(crate) struct JournalTexts {
    pub(crate) label: &'static str,
    pub(crate) title: &'static str,
    pub(crate) description: &'static str,
    /// Shown while there is no post.
    pub(crate) empty: &'static str,
}

/// What the studio is: its page and its panel of the home page.
pub(crate) struct StudioTexts {
    pub(crate) label: &'static str,
    pub(crate) title: &'static str,
    pub(crate) lead: &'static str,
    /// Where the name comes from, written around the title of the book:
    /// `{origin} <cite>{book}</cite>{origin_end}`.
    pub(crate) origin: &'static str,
    pub(crate) book: &'static str,
    pub(crate) origin_end: &'static str,
    pub(crate) read_journal: &'static str,
}

/// The press kit: its page and its panel of the home page.
pub(crate) struct PressTexts {
    pub(crate) label: &'static str,
    pub(crate) title: &'static str,
    pub(crate) lead: &'static str,
    pub(crate) download: &'static str,
}

/// The page of an unknown address.
pub(crate) struct NotFoundTexts {
    pub(crate) label: &'static str,
    /// The title of the page, and its heading with a full stop.
    pub(crate) title: &'static str,
    pub(crate) lead: &'static str,
    pub(crate) back: &'static str,
}
