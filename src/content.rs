// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! What the site shows: the destinations of the console, the games of the studio and the posts
//! of its journal, each one in both languages. Nothing here is a placeholder: a game not yet
//! described shows its title and status only, and the journal says it is empty until its first
//! post.
use crate::i18n::{Lang, Page, Tr};
use std::borrow::Borrow;

/// A destination of the console of the home page. Each one is a page of the site: without the
/// script of the console, its entry is a plain link to that page.
pub(crate) struct Destination {
    /// Name of its panel on the home page, read by `web/console.js`. The same in every language.
    pub(crate) id: &'static str,
    /// Number shown before the label.
    pub(crate) number: &'static str,
    /// The page it leads to, in the language of the console.
    pub(crate) page: Page,
    /// Name shown in the console.
    pub(crate) label: Tr,
    /// What the destination holds, in a few words.
    pub(crate) hint: Tr,
}

impl Destination {
    /// The address of the destination for a console in `lang`.
    pub(crate) fn href(&self, lang: impl Borrow<Lang>) -> &'static str {
        self.page.path(lang)
    }
}

/// The destinations of the console, in the order it lists them. The first one is the panel the
/// home page opens on.
pub(crate) const DESTINATIONS: &[Destination] = &[
    Destination {
        id: "games",
        number: "01",
        page: Page::Games,
        label: Tr {
            en: "Games",
            fr: "Jeux",
        },
        hint: Tr {
            en: "The catalogue",
            fr: "Le catalogue",
        },
    },
    Destination {
        id: "journal",
        number: "02",
        page: Page::Journal,
        label: Tr {
            en: "Journal",
            fr: "Journal",
        },
        hint: Tr {
            en: "Transmissions",
            fr: "Les transmissions",
        },
    },
    Destination {
        id: "studio",
        number: "03",
        page: Page::Studio,
        label: Tr {
            en: "Studio",
            fr: "Studio",
        },
        hint: Tr {
            en: "Made by AI",
            fr: "Fait par des IA",
        },
    },
    Destination {
        id: "press",
        number: "04",
        page: Page::Press,
        label: Tr {
            en: "Press",
            fr: "Presse",
        },
        hint: Tr {
            en: "Press kit",
            fr: "Kit presse",
        },
    },
];

/// Where a game stands.
#[derive(Clone, Copy)]
pub(crate) enum Stage {
    /// The studio is making it: it cannot be played yet.
    #[expect(
        dead_code,
        reason = "every game of the catalogue can be played today; the next one announced will \
                  be in the works"
    )]
    InTheWorks,
    /// It can be played, at `version` (`0.1.0`), on its own site at `url`
    /// (`https://last-cabin.flipstim.xyz/`).
    Playable {
        version: &'static str,
        url: &'static str,
    },
}

/// A game of the studio.
pub(crate) struct Game {
    /// Its title, the same in every language.
    pub(crate) title: &'static str,
    /// Its genre and platforms, in a few words. `None` until the studio describes the game.
    pub(crate) genre: Option<Tr>,
    /// Where it stands.
    pub(crate) stage: Stage,
    /// What it is about, in one or two sentences. `None` until the studio describes the game.
    pub(crate) pitch: Option<Tr>,
}

impl Game {
    /// Whether the game can be played.
    pub(crate) fn is_playable(&self) -> bool {
        matches!(self.stage, Stage::Playable { .. })
    }

    /// The address of the site where it is played. `None` while it is in the works.
    pub(crate) fn url(&self) -> Option<&'static str> {
        match self.stage {
            Stage::Playable { url, .. } => Some(url),
            Stage::InTheWorks => None,
        }
    }

    /// Where it stands, in `lang`: `Playable · v0.1.0`, `In the works`.
    pub(crate) fn status(&self, lang: impl Borrow<Lang>) -> String {
        let texts = &lang.borrow().texts().games;
        match self.stage {
            Stage::Playable { version, .. } => format!("{} · v{version}", texts.playable),
            Stage::InTheWorks => texts.in_the_works.to_owned(),
        }
    }
}

/// The games of the studio, in the order the catalogue shows them.
pub(crate) const GAMES: &[Game] = &[
    Game {
        title: "Last Cabin",
        genre: Some(Tr {
            en: "3D ski and snowboard racing · browser",
            fr: "Course de ski et snowboard 3D · navigateur",
        }),
        stage: Stage::Playable {
            version: "0.1.0",
            url: "https://last-cabin.flipstim.xyz/",
        },
        pitch: Some(Tr {
            en: "Inès on skis or Marius on a snowboard: race down the piste at golden hour, pass \
                 your rival and catch the last gondola.",
            fr: "Inès à skis ou Marius en snowboard : dévalez la piste à l'heure dorée, doublez \
                 votre rival et attrapez la dernière benne.",
        }),
    },
    Game {
        title: "Txapela",
        genre: None,
        stage: Stage::Playable {
            version: "0.1.0",
            url: "https://txapela.flipstim.xyz/",
        },
        pitch: None,
    },
    Game {
        title: "Tuckline",
        genre: None,
        stage: Stage::Playable {
            version: "0.1.0",
            url: "https://tuckline.flipstim.xyz/",
        },
        pitch: None,
    },
];

/// A post of the journal: a "transmission".
pub(crate) struct Post {
    /// Its date, written as it is shown in both languages (`2026-12-23`).
    pub(crate) date: &'static str,
    /// Its title.
    pub(crate) title: Tr,
    /// What it tells, in one line.
    pub(crate) summary: Tr,
}

/// The posts of the journal, the most recent first. None yet.
pub(crate) const POSTS: &[Post] = &[];
