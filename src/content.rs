// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! What the site shows: the destinations of the console, the games of the studio and the posts
//! of its journal, each one in both languages. Nothing here is a placeholder: a game not yet
//! described shows its title and status only, and the journal says it is empty until its first
//! post.
//!
//! The version of a playable game is the latest release of its GitHub repository, which the
//! Worker reads at each request ([`Versions`]). The version written here is the one this build
//! knows: the site shows it when GitHub does not answer, and the local server always does.
use crate::i18n::{Lang, Page, Tr};
use std::borrow::Borrow;
use std::collections::BTreeMap;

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
    /// It can be played on its own site at `url` (`https://last-cabin.flipstim.xyz/`). Its
    /// version is the latest release of the GitHub repository `repo` (`flipstim/last-cabin`),
    /// never shown; `version` (`0.1.0`) is the one this build knows, shown when GitHub does not
    /// answer.
    Playable {
        version: &'static str,
        url: &'static str,
        repo: &'static str,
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

    /// The GitHub repository whose latest release gives its version. `None` while it is in the
    /// works.
    #[cfg_attr(
        not(any(test, target_arch = "wasm32")),
        expect(dead_code, reason = "only the Worker and the tests read GitHub")
    )]
    pub(crate) fn repo(&self) -> Option<&'static str> {
        match self.stage {
            Stage::Playable { repo, .. } => Some(repo),
            Stage::InTheWorks => None,
        }
    }

    /// Its version: the latest release that `versions` holds for it, or else the one this build
    /// knows. `None` while it is in the works.
    pub(crate) fn version<'a>(&self, versions: &'a Versions) -> Option<&'a str> {
        match self.stage {
            Stage::Playable { version, repo, .. } => Some(versions.of(repo).unwrap_or(version)),
            Stage::InTheWorks => None,
        }
    }

    /// Where it stands, in `lang`, with the versions of `versions`: `Playable · v0.2.0`,
    /// `In the works`.
    pub(crate) fn status(&self, lang: impl Borrow<Lang>, versions: &Versions) -> String {
        let texts = &lang.borrow().texts().games;
        match self.version(versions) {
            Some(version) => format!("{} · v{version}", texts.playable),
            None => texts.in_the_works.to_owned(),
        }
    }
}

/// The latest version of the playable games, by GitHub repository: `flipstim/tuckline` →
/// `0.2.0`. The Worker fills it from GitHub; it stays empty for the local server and the
/// router tests, and a game it lacks shows the version this build knows.
#[derive(Clone, Debug, Default)]
pub(crate) struct Versions(BTreeMap<&'static str, String>);

impl Versions {
    /// The same versions, with `version` for the game of `repo`.
    #[cfg_attr(
        not(any(test, target_arch = "wasm32")),
        expect(dead_code, reason = "only the Worker and the tests read GitHub")
    )]
    pub(crate) fn with(mut self, repo: &'static str, version: String) -> Self {
        self.0.insert(repo, version);
        self
    }

    /// The latest version of the game of `repo`, when it is known.
    pub(crate) fn of(&self, repo: &str) -> Option<&str> {
        self.0.get(repo).map(String::as_str)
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
            version: "0.3.0",
            url: "https://last-cabin.flipstim.xyz/",
            repo: "flipstim/last-cabin",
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
        genre: Some(Tr {
            en: "3D Basque pelota arcade · browser",
            fr: "Pelote basque arcade 3D · navigateur",
        }),
        stage: Stage::Playable {
            version: "0.2.0",
            url: "https://txapela.flipstim.xyz/",
            repo: "flipstim/txapela",
        },
        pitch: Some(Tr {
            en: "Two against two, bare-handed or with a pala corta, a paleta or a chistera: take on \
                 beginners, seasoned players or champions on the village fronton, in the mur à \
                 gauche, in the trinquet or on the jai alai cancha.",
            fr: "Deux contre deux, à main nue, à la pala corta, à la paleta ou à la chistera : \
                 affrontez débutants, confirmés ou champions au fronton du village, au mur à \
                 gauche, en trinquet ou sur la cancha de jai alai.",
        }),
    },
    Game {
        title: "Tuckline",
        genre: Some(Tr {
            en: "3D downhill longboarding · browser",
            fr: "Longboard de descente 3D · navigateur",
        }),
        stage: Stage::Playable {
            version: "0.2.0",
            url: "https://tuckline.flipstim.xyz/",
            repo: "flipstim/tuckline",
        },
        pitch: Some(Tr {
            en: "Ride down Larch Pass, Lavender Hill and Moonlight Hairpins: dodge cars and sheep, \
                 slide through the bends and reach the bottom before your rival.",
            fr: "Dévalez le Col des Mélèzes, la Côte des Lavandes et les Lacets de la Lune : évitez \
                 voitures et moutons, glissez dans les épingles et arrivez en bas avant votre \
                 rival.",
        }),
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

/// The posts of the journal, the most recent first. Each release of a game gets one, written for
/// players from its changelog, in one line: the features a player notices, never the tools that
/// made the game (rendering, build, deployment, continuous integration, data sources). Its title
/// reads `<game> <major>.<minor>: <hook>`; the first releases of the three launch games share the
/// first post. The same change sets the `version` of the game in [`GAMES`] to that release, so
/// the site never shows an older version than its journal.
pub(crate) const POSTS: &[Post] = &[
    Post {
        date: "2026-12-26",
        title: Tr {
            en: "Last Cabin 0.3: its name and real mountains",
            fr: "Last Cabin 0.3 : son nom et de vraies montagnes",
        },
        summary: Tr {
            en: "The game now shows its name and logo, and every famous run lies on its real \
                 relief, with its forests and lifts.",
            fr: "Le jeu affiche désormais son nom et son logo, et chaque piste célèbre court sur \
                 son vrai relief, avec ses forêts et ses remontées.",
        },
    },
    Post {
        date: "2026-12-26",
        title: Tr {
            en: "Txapela 0.2: four specialties, real matches",
            fr: "Txapela 0.2 : quatre spécialités, de vrais matchs",
        },
        summary: Tr {
            en: "The mur à gauche and jai alai join the fronton and the trinquet. Play official \
                 matches, on phones too, and win the txapela.",
            fr: "Le mur à gauche et le jai alai rejoignent le fronton et le trinquet. Jouez des \
                 matchs officiels, aussi sur téléphone, et gagnez la txapela.",
        },
    },
    Post {
        date: "2026-12-26",
        title: Tr {
            en: "Last Cabin 0.2: the real pistes",
            fr: "Last Cabin 0.2 : les vraies pistes",
        },
        summary: Tr {
            en: "Pick your piste, among them famous runs of the Alps and the Pyrenees traced from \
                 the real ones, and beat your ghost or a rival of three levels to win medals.",
            fr: "Choisissez votre piste, dont des descentes célèbres des Alpes et des Pyrénées \
                 tracées d'après les vraies, et battez votre fantôme ou un rival à trois niveaux \
                 pour gagner des médailles.",
        },
    },
    Post {
        date: "2026-12-26",
        title: Tr {
            en: "Tuckline 0.2: the road comes alive",
            fr: "Tuckline 0.2 : la route s'anime",
        },
        summary: Tr {
            en: "Cars brake and honk, each road has its own music, three difficulty levels, truer \
                 falls and new switchbacks on Lavender Hill and Moonlight Hairpins.",
            fr: "Les voitures freinent et klaxonnent, chaque route a sa musique, trois niveaux de \
                 difficulté, des chutes plus vraies et de nouveaux lacets sur la Côte des Lavandes \
                 et les Lacets de la Lune.",
        },
    },
    Post {
        date: "2026-12-24",
        title: Tr {
            en: "Three games to begin with",
            fr: "Trois jeux pour commencer",
        },
        summary: Tr {
            en: "Last Cabin, Tuckline and Txapela can be played in the browser: a ski race, a \
                 longboard descent and a game of Basque pelota.",
            fr: "Last Cabin, Tuckline et Txapela se jouent dans le navigateur : une course de ski, \
                 une descente en longboard et une partie de pelote basque.",
        },
    },
];
