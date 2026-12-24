// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The texts of the pages in English, the default language, at the root of the site.
use super::{
    FrameTexts, GamesTexts, HomeTexts, JournalTexts, NotFoundTexts, PressTexts, StudioTexts, Texts,
};

pub(super) const TEXTS: Texts = Texts {
    frame: FrameTexts {
        description: "Flipstim is a video game studio whose games are made by AI.",
        skip: "Skip to content",
        nav: "Main navigation",
        games: "Games",
        journal: "Journal",
        studio: "Studio",
        press: "Press",
        console: "Console",
        footer: "© Flipstim · a video game studio made by AI",
        ticker: "Video game studio made by AI",
        motion: "Animations",
    },
    home: HomeTexts {
        kicker: "// Video game studio · made by AI",
        title_start: "Flip into",
        title_end: "other senses.",
        count_games: "Games",
        count_playable: "Playable",
        count_languages: "Languages",
        console_title: "Target select // console",
        prompt: "Where do you want to flip to?",
        placeholder: "Type: games, journal, press…",
        no_match: "No destination. Try “games”.",
        tip: "Tip:",
        tip_or: "or",
        tip_end: "opens this console from any page.",
        output: "Chosen destination",
        all_games: "Full catalogue →",
        all_journal: "Full journal →",
        read_more: "Read more →",
        press_page: "Press page →",
    },
    games: GamesTexts {
        label: "// OUTPUT · GAMES",
        title: "Games",
        description: "Games by Flipstim, a video game studio made by AI.",
        empty: "The first game is in the works. It will appear here with its first \
                transmission.",
        follow: "Follow the journal →",
        playable: "Playable",
        in_the_works: "In the works",
    },
    journal: JournalTexts {
        label: "// OUTPUT · JOURNAL",
        title: "Transmissions",
        description: "Flipstim's transmissions: how the studio makes its games.",
        empty: "No transmissions yet. The first one will tell how the first game came to life.",
    },
    studio: StudioTexts {
        label: "// OUTPUT · STUDIO",
        title: "Made by AI",
        lead: "At Flipstim, the games are made by AI. The studio's journal will tell how, game \
               after game.",
        origin: "The name comes from the simstim of",
        book: "Neuromancer",
        origin_end: ", by William Gibson: flipping into someone else's senses. Here, you flip \
                     into games imagined by machines.",
        read_journal: "Read the journal →",
    },
    press: PressTexts {
        label: "// OUTPUT · PRESS",
        title: "Press kit",
        lead: "The press kit, with visuals and a fact sheet for each game, will come out with \
               the first game. The logo is already here.",
        download: "Download the logo (SVG)",
    },
    not_found: NotFoundTexts {
        label: "// ERROR 404",
        title: "Signal lost",
        lead: "Nothing at this address.",
        back: "Back to the console",
    },
};
