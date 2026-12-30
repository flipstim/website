// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The languages of the site, the four its games speak: English at the root, French under `/fr/`,
//! Spanish under `/es/` and Basque under `/eu/`. Every page has one address per language, given by
//! [`Page::path`], which the router, the navigation and the language switcher all read. The texts
//! of the pages are one [`Texts`] constant per language, in `en.rs`, `fr.rs`, `es.rs` and `eu.rs`:
//! a text missing in one language does not compile.
//!
//! The methods the templates call with a language take it as `impl Borrow<Lang>`: Askama passes
//! the arguments of a call by reference (`&self.lang`), Rust code by value.
mod en;
mod es;
mod eu;
mod fr;

use crate::content::{GAMES, Game, POSTS, Post};
use std::borrow::Borrow;

/// A language of the site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lang {
    En,
    Fr,
    Es,
    Eu,
}

impl Lang {
    /// Every language, the default one first.
    pub(crate) const ALL: [Self; 4] = [Self::En, Self::Fr, Self::Es, Self::Eu];

    /// Its code, for the `lang` and `hreflang` attributes.
    pub(crate) const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::Eu => "eu",
        }
    }

    /// Its name, written in itself: the language switcher shows it.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::Eu => "Euskara",
        }
    }

    /// Its locale for Open Graph: `en_US`, `fr_FR`.
    pub(crate) const fn locale(self) -> &'static str {
        match self {
            Self::En => "en_US",
            Self::Fr => "fr_FR",
            Self::Es => "es_ES",
            Self::Eu => "eu_ES",
        }
    }

    /// The address of the Atom feed of its journal.
    pub(crate) const fn feed_path(self) -> &'static str {
        match self {
            Self::En => "/feed.xml",
            Self::Fr => "/fr/feed.xml",
            Self::Es => "/es/feed.xml",
            Self::Eu => "/eu/feed.xml",
        }
    }

    /// The texts of the pages in this language.
    pub(crate) const fn texts(self) -> &'static Texts {
        match self {
            Self::En => &en::TEXTS,
            Self::Fr => &fr::TEXTS,
            Self::Es => &es::TEXTS,
            Self::Eu => &eu::TEXTS,
        }
    }

    /// The start of its addresses: `/fr/`. English has none: it is the rest of the site.
    pub(crate) const fn prefix(self) -> Option<&'static str> {
        match self {
            Self::En => None,
            Self::Fr => Some("/fr/"),
            Self::Es => Some("/es/"),
            Self::Eu => Some("/eu/"),
        }
    }

    /// The language of an address: French under `/fr/`, English under no other prefix.
    pub(crate) fn of_path(path: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|lang| lang.prefix().is_some_and(|prefix| path.starts_with(prefix)))
            .unwrap_or(Self::En)
    }
}

/// A page of the site, in any language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Home,
    Games,
    Journal,
    Studio,
    /// The page of a game: its index in [`GAMES`]. [`Game::page`] gives it.
    Game(usize),
    /// The page of a post of the journal that has an article: its index in [`POSTS`].
    Article(usize),
}

impl Page {
    /// Every page of the site: the pages of the navigation, then the page of each game and of each
    /// article.
    pub(crate) fn all() -> impl Iterator<Item = Self> {
        [Self::Home, Self::Games, Self::Journal, Self::Studio]
            .into_iter()
            .chain((0..GAMES.len()).map(Self::Game))
            .chain(Self::articles())
    }

    /// The page of each article of the journal.
    fn articles() -> impl Iterator<Item = Self> {
        POSTS
            .iter()
            .enumerate()
            .filter(|(_, post)| post.article.is_some())
            .map(|(index, _)| Self::Article(index))
    }

    /// The post of the page, for the page of an article.
    pub(crate) fn post(self) -> Option<&'static Post> {
        match self {
            Self::Article(index) => POSTS.get(index),
            _ => None,
        }
    }

    /// The game of the page, for the page of a game.
    pub(crate) fn game(self) -> Option<&'static Game> {
        match self {
            Self::Game(index) => GAMES.get(index),
            _ => None,
        }
    }

    /// The address of the page in `lang`.
    pub(crate) fn path(self, lang: impl Borrow<Lang>) -> &'static str {
        match (self, *lang.borrow()) {
            (Self::Home, Lang::En) => "/",
            (Self::Games, Lang::En) => "/games",
            (Self::Journal, Lang::En) => "/journal",
            (Self::Studio, Lang::En) => "/studio",
            (Self::Home, Lang::Fr) => "/fr/",
            (Self::Games, Lang::Fr) => "/fr/jeux",
            (Self::Journal, Lang::Fr) => "/fr/journal",
            (Self::Studio, Lang::Fr) => "/fr/studio",
            (Self::Home, Lang::Es) => "/es/",
            (Self::Games, Lang::Es) => "/es/juegos",
            (Self::Journal, Lang::Es) => "/es/diario",
            (Self::Studio, Lang::Es) => "/es/estudio",
            (Self::Home, Lang::Eu) => "/eu/",
            (Self::Games, Lang::Eu) => "/eu/jokoak",
            (Self::Journal, Lang::Eu) => "/eu/egunkaria",
            (Self::Studio, Lang::Eu) => "/eu/estudioa",
            (Self::Game(index), lang) => GAMES[index].path.get(lang),
            (Self::Article(index), lang) => match &POSTS[index].article {
                Some(article) => article.path.get(lang),
                None => Self::Journal.path(lang),
            },
        }
    }
}

/// A text of the content (a game, a destination, a post) in every language, side by side: an
/// entry cannot miss one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tr {
    pub(crate) en: &'static str,
    pub(crate) fr: &'static str,
    pub(crate) es: &'static str,
    pub(crate) eu: &'static str,
}

impl Tr {
    /// The text in `lang`.
    pub(crate) fn get(&self, lang: impl Borrow<Lang>) -> &'static str {
        match lang.borrow() {
            Lang::En => self.en,
            Lang::Fr => self.fr,
            Lang::Es => self.es,
            Lang::Eu => self.eu,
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
    /// The name of the language switcher.
    pub(crate) languages: &'static str,
    /// The entries of the navigation, also the start of the title of their page.
    pub(crate) games: &'static str,
    pub(crate) journal: &'static str,
    pub(crate) studio: &'static str,
    pub(crate) console: &'static str,
    /// The line of the footer.
    pub(crate) footer: &'static str,
    /// The ticker under the system bar: what the studio is, before the status of each game.
    pub(crate) ticker: &'static str,
    /// The button of the system bar that stops and starts the animations of the frame: the
    /// ticker, the lights and the sweep of the output.
    pub(crate) motion: &'static str,
    /// The label of the latest post in the system bar, before its title.
    pub(crate) news: &'static str,
    /// The link of the footer to the feed of the journal.
    pub(crate) feed: &'static str,
    /// What the sharing card of a page without a capture shows.
    pub(crate) card_alt: &'static str,
}

/// The home page: its heading and its console.
pub(crate) struct HomeTexts {
    pub(crate) kicker: &'static str,
    /// The heading, in two parts: `{title_start} {title_end}`. The second one is set in a block
    /// of the accent colour.
    pub(crate) title_start: &'static str,
    pub(crate) title_end: &'static str,
    /// What a visitor finds here, in one sentence, under the heading.
    pub(crate) lead: &'static str,
    /// The button under the lead, to the catalogue.
    pub(crate) play: &'static str,
    /// The readouts beside the lead: the number of games, the date of the latest post and the
    /// languages of the site.
    pub(crate) count_games: &'static str,
    pub(crate) count_latest: &'static str,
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
    /// The link of a playable game to its site: short in the lists, long on its page.
    pub(crate) play: &'static str,
    pub(crate) play_now: &'static str,
    /// The page of a game: the name of its breadcrumb, then the headings of its sections.
    pub(crate) breadcrumb: &'static str,
    pub(crate) captures: &'static str,
    /// The name of the film of the game.
    pub(crate) film: &'static str,
    /// The link under a capture to its full image.
    pub(crate) download: &'static str,
    pub(crate) features: &'static str,
    pub(crate) controls: &'static str,
    /// The headers of the table of the controls.
    pub(crate) keys: &'static str,
    pub(crate) action: &'static str,
    pub(crate) news: &'static str,
    pub(crate) others: &'static str,
}

/// The journal: its page and its panel of the home page.
pub(crate) struct JournalTexts {
    pub(crate) label: &'static str,
    pub(crate) title: &'static str,
    pub(crate) description: &'static str,
    /// Shown while there is no post.
    pub(crate) empty: &'static str,
    /// The link from the page of a game to the whole journal.
    pub(crate) all: &'static str,
    /// The link from the journal to the page of an article.
    pub(crate) read: &'static str,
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
    /// The description of the page, for search engines and sharing.
    pub(crate) description: &'static str,
    /// The press kit, a section of the page: its heading, its lead, then its fact sheet, a label
    /// and a value per line. The list of the games and the languages of the site come from the
    /// content.
    pub(crate) press_title: &'static str,
    pub(crate) press_lead: &'static str,
    pub(crate) fact_made_by: &'static str,
    pub(crate) fact_made_by_value: &'static str,
    pub(crate) fact_games: &'static str,
    pub(crate) fact_played: &'static str,
    pub(crate) fact_played_value: &'static str,
    pub(crate) fact_since: &'static str,
    pub(crate) fact_since_value: &'static str,
    pub(crate) fact_languages: &'static str,
    /// Where the captures of the games are, before the links to their pages.
    pub(crate) captures: &'static str,
    pub(crate) download_png: &'static str,
    /// The button that downloads the logo of the studio.
    pub(crate) download: &'static str,
    pub(crate) read_journal: &'static str,
}

/// The page of an unknown address.
pub(crate) struct NotFoundTexts {
    pub(crate) label: &'static str,
    /// The title of the page, and its heading with a full stop.
    pub(crate) title: &'static str,
    pub(crate) lead: &'static str,
    pub(crate) back: &'static str,
}
