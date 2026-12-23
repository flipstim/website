// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! What the site shows: the destinations of the console, the games of the studio and the posts
//! of its journal. The games and the posts are empty until the first of each: the pages then say
//! so, instead of showing placeholders.

/// A destination of the console of the home page. Each one is a page of its own: without the
/// script of the console, its entry is a plain link.
pub(crate) struct Destination {
    /// Name of its panel on the home page, read by `web/console.js`.
    pub(crate) id: &'static str,
    /// Number shown before the label.
    pub(crate) number: &'static str,
    /// Address of its page.
    pub(crate) path: &'static str,
    /// Name shown in the console.
    pub(crate) label: &'static str,
    /// What the destination holds, in a few words.
    pub(crate) hint: &'static str,
}

/// The destinations of the console, in the order it lists them. The first one is the panel the
/// home page opens on.
pub(crate) const DESTINATIONS: &[Destination] = &[
    Destination {
        id: "jeux",
        number: "01",
        path: "/jeux",
        label: "Jeux",
        hint: "Le catalogue",
    },
    Destination {
        id: "journal",
        number: "02",
        path: "/journal",
        label: "Journal",
        hint: "Les transmissions",
    },
    Destination {
        id: "studio",
        number: "03",
        path: "/studio",
        label: "Studio",
        hint: "Fait par des IA",
    },
    Destination {
        id: "presse",
        number: "04",
        path: "/presse",
        label: "Presse",
        hint: "Kit presse",
    },
    Destination {
        id: "code",
        number: "05",
        path: "https://github.com/flipstim/website",
        label: "Code source",
        hint: "Écrit en Rust",
    },
];

/// A game of the studio.
pub(crate) struct Game {
    /// Its title.
    pub(crate) title: &'static str,
    /// Its genre and platforms, in a few words.
    pub(crate) genre: &'static str,
    /// Where it stands: in progress, released…
    pub(crate) status: &'static str,
    /// What it is about, in one or two sentences.
    pub(crate) pitch: &'static str,
}

/// The games of the studio, the most recent first. None yet.
pub(crate) const GAMES: &[Game] = &[];

/// A post of the journal: a "transmission".
pub(crate) struct Post {
    /// Its date, written as it is shown (`23.12.2026`).
    pub(crate) date: &'static str,
    /// Its title.
    pub(crate) title: &'static str,
    /// What it tells, in one line.
    pub(crate) summary: &'static str,
}

/// The posts of the journal, the most recent first. None yet.
pub(crate) const POSTS: &[Post] = &[];
