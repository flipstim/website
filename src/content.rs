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
//!
//! Each game has its own page (`/games/last-cabin`, `/fr/jeux/last-cabin`): what is in it for a
//! player, its controls, its captures and its news. A capture is a real image of the game, never
//! a texture or an image made for the occasion; a game without one shows none.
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

/// The address of the site, before the path of a page: the links of the feeds and the sitemap,
/// the canonical address of a page and its sharing card name it.
pub(crate) const SITE: &str = "https://flipstim.xyz";

/// The width of the thumbnail of every capture, in pixels: `make capture` draws it.
pub(crate) const THUMBNAIL_WIDTH: u32 = 640;

/// An image of a game, taken from the game itself: its screens, its film. `name` gives its two
/// files in `assets/images/`, served under `/images/`: `{name}.webp`, `width` × `height` pixels,
/// and `{name}-small.webp`, [`THUMBNAIL_WIDTH`] pixels wide.
pub(crate) struct Capture {
    pub(crate) name: &'static str,
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// What it shows, for a reader who does not see it.
    pub(crate) alt: Tr,
    /// Where it comes from in the game, under it: `Loading screen`.
    pub(crate) caption: Tr,
}

impl Capture {
    /// The address of the full image.
    pub(crate) fn src(&self) -> String {
        format!("/images/{}.webp", self.name)
    }

    /// The address of the thumbnail.
    pub(crate) fn thumbnail(&self) -> String {
        format!("/images/{}-small.webp", self.name)
    }

    /// The height of the thumbnail, rounded as `cwebp -resize` rounds it.
    pub(crate) fn thumbnail_height(&self) -> u32 {
        (self.height * THUMBNAIL_WIDTH + self.width / 2) / self.width
    }
}

/// A control of a game: the keys, as the game itself names them, and what they do.
pub(crate) struct Control {
    pub(crate) keys: Tr,
    pub(crate) action: Tr,
}

/// A game of the studio.
pub(crate) struct Game {
    /// Its title, the same in every language.
    pub(crate) title: &'static str,
    /// The address of its page in each language: the catalogue, then its name.
    pub(crate) path: Tr,
    /// Its genre and platforms, in a few words. `None` until the studio describes the game.
    pub(crate) genre: Option<Tr>,
    /// Where it stands.
    pub(crate) stage: Stage,
    /// What it is about, in one or two sentences. `None` until the studio describes the game.
    pub(crate) pitch: Option<Tr>,
    /// What a player finds in it, one line each: never how it is made.
    pub(crate) features: &'static [Tr],
    /// Its keyboard controls, as the game shows them.
    pub(crate) controls: &'static [Control],
    /// Its captures, the first one on the catalogue and on its sharing card. Empty until the
    /// studio has one.
    pub(crate) captures: &'static [Capture],
}

impl Game {
    /// Its page. A game is one of [`GAMES`], which the title names: two games never share one.
    /// The address of a constant is not its identity, so the title is compared, never a pointer.
    pub(crate) fn page(&self) -> Page {
        let index = GAMES
            .iter()
            .position(|game| game.title == self.title)
            .expect("a game should be one of GAMES");
        Page::Game(index)
    }

    /// The capture the catalogue shows and the sharing card of its page, if it has one.
    pub(crate) fn cover(&self) -> Option<&'static Capture> {
        self.captures.first()
    }

    /// The posts of the journal about this game, the most recent first.
    pub(crate) fn posts(&self) -> impl Iterator<Item = &'static Post> {
        POSTS.iter().filter(|post| post.game == Some(self.title))
    }

    /// The other games of the catalogue, in its order.
    pub(crate) fn others(&self) -> impl Iterator<Item = &'static Game> {
        GAMES.iter().filter(|game| game.title != self.title)
    }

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

/// The controls every game shares, the keyboard aside.
const KEYBOARD_TOUCH_GAMEPAD: Tr = Tr {
    en: "Keyboard, touch screen or gamepad",
    fr: "Clavier, écran tactile ou manette",
};

/// The languages every game speaks.
const FOUR_LANGUAGES: Tr = Tr {
    en: "In French, English, Spanish and Basque",
    fr: "En français, anglais, espagnol et basque",
};

/// The games of the studio, in the order the catalogue shows them.
pub(crate) const GAMES: &[Game] = &[
    Game {
        title: "Last Cabin",
        path: Tr {
            en: "/games/last-cabin",
            fr: "/fr/jeux/last-cabin",
        },
        genre: Some(Tr {
            en: "3D ski and snowboard racing · browser",
            fr: "Course de ski et snowboard 3D · navigateur",
        }),
        stage: Stage::Playable {
            version: "0.4.0",
            url: "https://last-cabin.flipstim.xyz/",
            repo: "flipstim/last-cabin",
        },
        pitch: Some(Tr {
            en: "Inès on skis or Marius on a snowboard: race down the piste at golden hour, pass \
                 your rival and catch the last gondola.",
            fr: "Inès à skis ou Marius en snowboard : dévalez la piste à l'heure dorée, doublez \
                 votre rival et attrapez la dernière benne.",
        }),
        features: &[
            Tr {
                en: "Two riders: Inès on skis, faster in a tuck, Marius on a snowboard, better at \
                     skidding",
                fr: "Deux personnages : Inès à skis, plus rapide en schuss, Marius en snowboard, \
                     meilleur en dérapage",
            },
            Tr {
                en: "Famous runs of the Alps and the Pyrenees, extreme runs and made-up ones",
                fr: "Des pistes célèbres des Alpes et des Pyrénées, des pistes extrêmes et des \
                     pistes inventées",
            },
            Tr {
                en: "Blue, red, black or extreme, in the morning, the evening, the snow or the \
                     night",
                fr: "Bleue, rouge, noire ou extrême, le matin, le soir, sous la neige ou de nuit",
            },
            Tr {
                en: "Jumps and tricks: spins, flips and grabs",
                fr: "Des sauts et des figures : vrilles, saltos et grabs",
            },
            Tr {
                en: "Beat your ghost or a rival for gold, silver or bronze",
                fr: "Battez votre fantôme ou un rival pour l'or, l'argent ou le bronze",
            },
            KEYBOARD_TOUCH_GAMEPAD,
            FOUR_LANGUAGES,
        ],
        controls: &[
            Control {
                keys: Tr {
                    en: "← →",
                    fr: "← →",
                },
                action: Tr {
                    en: "turn",
                    fr: "tourner",
                },
            },
            Control {
                keys: Tr {
                    en: "↑", fr: "↑"
                },
                action: Tr {
                    en: "tuck",
                    fr: "schuss",
                },
            },
            Control {
                keys: Tr {
                    en: "Space",
                    fr: "Espace",
                },
                action: Tr {
                    en: "skid",
                    fr: "déraper",
                },
            },
            Control {
                keys: Tr {
                    en: "↓", fr: "↓"
                },
                action: Tr {
                    en: "jump",
                    fr: "sauter",
                },
            },
            Control {
                keys: Tr {
                    en: "← → · ↑ · Space",
                    fr: "← → · ↑ · Espace",
                },
                action: Tr {
                    en: "in the air: spin, flip, grab",
                    fr: "en l'air : vrille, salto, grab",
                },
            },
            Control {
                keys: Tr { en: "C", fr: "C" },
                action: Tr {
                    en: "camera",
                    fr: "caméra",
                },
            },
            Control {
                keys: Tr { en: "R", fr: "R" },
                action: Tr {
                    en: "restart",
                    fr: "recommencer",
                },
            },
            Control {
                keys: Tr { en: "P", fr: "P" },
                action: Tr {
                    en: "pause",
                    fr: "pause",
                },
            },
            Control {
                keys: Tr { en: "M", fr: "M" },
                action: Tr {
                    en: "sound",
                    fr: "son",
                },
            },
        ],
        captures: &[Capture {
            name: "last-cabin-title",
            width: 1600,
            height: 1092,
            alt: Tr {
                en: "Le Couloir, a black run under falling snow, between fir trees and a gondola; \
                     Inès on skis is ready to go.",
                fr: "Le Couloir, une piste noire sous la neige, entre les sapins et une \
                     télécabine ; Inès à skis est prête à partir.",
            },
            caption: Tr {
                en: "Title screen",
                fr: "Écran titre",
            },
        }],
    },
    Game {
        title: "Txapela",
        path: Tr {
            en: "/games/txapela",
            fr: "/fr/jeux/txapela",
        },
        genre: Some(Tr {
            en: "3D Basque pelota arcade · browser",
            fr: "Pelote basque arcade 3D · navigateur",
        }),
        stage: Stage::Playable {
            version: "0.3.0",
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
        features: &[
            Tr {
                en: "Four specialties: the village fronton, the mur à gauche, the trinquet and \
                     the jai alai cancha",
                fr: "Quatre spécialités : le fronton du village, le mur à gauche, le trinquet et \
                     la cancha de jai alai",
            },
            Tr {
                en: "Bare-handed, with a pala corta, a paleta or a chistera, depending on the \
                     specialty",
                fr: "À main nue, à la pala corta, à la paleta ou à la chistera, selon la \
                     spécialité",
            },
            Tr {
                en: "Three levels: beginner, skilled and champion",
                fr: "Trois niveaux : débutant, confirmé et champion",
            },
            Tr {
                en: "Short matches or official ones, up to the txapela",
                fr: "Des matchs courts ou officiels, jusqu'à la txapela",
            },
            Tr {
                en: "Teams in the colours of the ikurriña, the Basque flag",
                fr: "Des équipes aux couleurs de l'ikurriña, le drapeau basque",
            },
            KEYBOARD_TOUCH_GAMEPAD,
            FOUR_LANGUAGES,
        ],
        controls: &[
            Control {
                keys: Tr {
                    en: "← ↑ → ↓ or WASD",
                    fr: "← ↑ → ↓ ou ZQSD",
                },
                action: Tr {
                    en: "move and aim",
                    fr: "bouger et viser",
                },
            },
            Control {
                keys: Tr {
                    en: "Space",
                    fr: "Espace",
                },
                action: Tr {
                    en: "hit: hold, then release",
                    fr: "frapper : maintenir puis relâcher",
                },
            },
            Control {
                keys: Tr {
                    en: "Shift",
                    fr: "Maj",
                },
                action: Tr {
                    en: "dive",
                    fr: "plonger",
                },
            },
            Control {
                keys: Tr {
                    en: "Tab or E",
                    fr: "Tab ou E",
                },
                action: Tr {
                    en: "switch teammate",
                    fr: "changer d'équipier",
                },
            },
            Control {
                keys: Tr {
                    en: "H or Esc",
                    fr: "H ou Échap",
                },
                action: Tr {
                    en: "help and pause",
                    fr: "aide et pause",
                },
            },
        ],
        captures: &[Capture {
            name: "txapela-opening",
            width: 1280,
            height: 720,
            alt: Tr {
                en: "A pelota and a black txapela on the floor of a court, two players behind them.",
                fr: "Une pelote et une txapela noire au sol d'un fronton, deux joueurs derrière.",
            },
            caption: Tr {
                en: "Opening film",
                fr: "Film d'ouverture",
            },
        }],
    },
    Game {
        title: "Tuckline",
        path: Tr {
            en: "/games/tuckline",
            fr: "/fr/jeux/tuckline",
        },
        genre: Some(Tr {
            en: "3D downhill longboarding · browser",
            fr: "Longboard de descente 3D · navigateur",
        }),
        stage: Stage::Playable {
            version: "0.3.0",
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
        features: &[
            Tr {
                en: "Three passes: Larch Pass, easy, Lavender Hill and its 7 switchbacks, \
                     Moonlight Hairpins and its 17",
                fr: "Trois cols : le Col des Mélèzes, facile, la Côte des Lavandes et ses 7 \
                     lacets, les Lacets de la Lune et leurs 17",
            },
            Tr {
                en: "Ride as a man or a woman, against a rival skater",
                fr: "Un homme ou une femme sur la planche, face à un rival",
            },
            Tr {
                en: "Skim past cars to score points, and fill your boost to spend it on a straight",
                fr: "Frôlez les voitures pour marquer des points, et remplissez votre élan pour le \
                     dépenser en ligne droite",
            },
            Tr {
                en: "Hold the slide through a hairpin: the longer you hold, the harder you launch",
                fr: "Tenez la glisse dans l'épingle : plus vous tenez, plus vous repartez fort",
            },
            Tr {
                en: "Easy, normal or hard",
                fr: "Facile, normale ou difficile",
            },
            KEYBOARD_TOUCH_GAMEPAD,
            FOUR_LANGUAGES,
        ],
        controls: &[
            Control {
                keys: Tr {
                    en: "← →",
                    fr: "← →",
                },
                action: Tr {
                    en: "steer",
                    fr: "tourner",
                },
            },
            Control {
                keys: Tr {
                    en: "↑", fr: "↑"
                },
                action: Tr {
                    en: "tuck",
                    fr: "schuss",
                },
            },
            Control {
                keys: Tr {
                    en: "↓", fr: "↓"
                },
                action: Tr {
                    en: "foot brake",
                    fr: "frein au pied",
                },
            },
            Control {
                keys: Tr {
                    en: "Space",
                    fr: "Espace",
                },
                action: Tr {
                    en: "slide",
                    fr: "glisser",
                },
            },
            Control {
                keys: Tr { en: "E", fr: "E" },
                action: Tr {
                    en: "boost",
                    fr: "élan",
                },
            },
            Control {
                keys: Tr { en: "V", fr: "V" },
                action: Tr {
                    en: "view",
                    fr: "vue",
                },
            },
            Control {
                keys: Tr { en: "R", fr: "R" },
                action: Tr {
                    en: "restart",
                    fr: "recommencer",
                },
            },
            Control {
                keys: Tr {
                    en: "P or Esc",
                    fr: "P ou Échap",
                },
                action: Tr {
                    en: "pause",
                    fr: "pause",
                },
            },
            Control {
                keys: Tr { en: "M", fr: "M" },
                action: Tr {
                    en: "sound",
                    fr: "son",
                },
            },
        ],
        captures: &[
            Capture {
                name: "tuckline-loading",
                width: 1600,
                height: 900,
                alt: Tr {
                    en: "Two longboarders race down a mountain road between autumn larches.",
                    fr: "Deux longboardeurs dévalent une route de col entre des mélèzes \
                         d'automne.",
                },
                caption: Tr {
                    en: "Loading screen",
                    fr: "Écran de chargement",
                },
            },
            Capture {
                name: "tuckline-title",
                width: 1600,
                height: 917,
                alt: Tr {
                    en: "Two riders wait under the start banner; the menu offers the rider, the \
                         difficulty and the three roads.",
                    fr: "Deux riders attendent sous la banderole de départ ; le menu propose le \
                         rider, la difficulté et les trois routes.",
                },
                caption: Tr {
                    en: "Title screen",
                    fr: "Écran titre",
                },
            },
        ],
    },
];

/// A post of the journal: a "transmission".
pub(crate) struct Post {
    /// Its name in the addresses: the anchor of its entry in the journal (`/journal#tuckline-0-3`)
    /// and its entry in the feeds. Unique: two posts may share a date.
    pub(crate) slug: &'static str,
    /// Its date, written as it is shown in both languages (`2026-12-23`).
    pub(crate) date: &'static str,
    /// The title of the game it is about, as [`GAMES`] writes it; `None` for a post about the
    /// studio or several games. The page of the game lists it.
    pub(crate) game: Option<&'static str>,
    /// Its title.
    pub(crate) title: Tr,
    /// What it tells, in one line.
    pub(crate) summary: Tr,
}

impl Post {
    /// Its address in the journal of `lang`.
    pub(crate) fn href(&self, lang: impl Borrow<Lang>) -> String {
        format!("{}#{}", Page::Journal.path(lang), self.slug)
    }
}

/// The posts of the journal, the most recent first. Each release of a game gets one, written for
/// players from its changelog, in one line: the features a player notices, never the tools that
/// made the game (rendering, build, deployment, continuous integration, data sources). Its title
/// reads `<game> <major>.<minor>: <hook>`; the first releases of the three launch games share the
/// first post. The same change sets the `version` of the game in [`GAMES`] to that release, so
/// the site never shows an older version than its journal.
pub(crate) const POSTS: &[Post] = &[
    Post {
        slug: "tuckline-0-3",
        date: "2026-12-27",
        game: Some("Tuckline"),
        title: Tr {
            en: "Tuckline 0.3: boost and gamepad",
            fr: "Tuckline 0.3 : l'élan et la manette",
        },
        summary: Tr {
            en: "Skim cars and slide to fill your boost, nail the start on the signal, hold a \
                 slide longer to launch harder, and play with a gamepad, in Spanish or Basque too.",
            fr: "Frôlez les voitures et glissez pour remplir votre élan, partez pile au signal, \
                 tenez la glisse pour repartir plus fort, et jouez à la manette, aussi en espagnol \
                 ou en basque.",
        },
    },
    Post {
        slug: "last-cabin-0-4",
        date: "2026-12-27",
        game: Some("Last Cabin"),
        title: Tr {
            en: "Last Cabin 0.4: extreme runs",
            fr: "Last Cabin 0.4 : les pistes extrêmes",
        },
        summary: Tr {
            en: "Extreme runs and a giant slalom arrive, mountains, forests and clouds look truer, \
                 and the game now speaks English, Spanish and Basque.",
            fr: "Des pistes extrêmes et un slalom géant arrivent, montagnes, forêts et nuages sont \
                 plus vrais, et le jeu parle désormais anglais, espagnol et basque.",
        },
    },
    Post {
        slug: "txapela-0-3",
        date: "2026-12-27",
        game: Some("Txapela"),
        title: Tr {
            en: "Txapela 0.3: in the colours of the ikurriña",
            fr: "Txapela 0.3 : aux couleurs de l'ikurriña",
        },
        summary: Tr {
            en: "Teams and courts wear the red, green and white of the Basque flag, the pilotari \
                 have a new look, and the game now speaks Spanish, English and Basque.",
            fr: "Équipes et terrains portent le rouge, le vert et le blanc du drapeau basque, les \
                 pilotari changent d'allure, et le jeu parle désormais espagnol, anglais et \
                 basque.",
        },
    },
    Post {
        slug: "last-cabin-0-3",
        date: "2026-12-26",
        game: Some("Last Cabin"),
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
        slug: "txapela-0-2",
        date: "2026-12-26",
        game: Some("Txapela"),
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
        slug: "last-cabin-0-2",
        date: "2026-12-26",
        game: Some("Last Cabin"),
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
        slug: "tuckline-0-2",
        date: "2026-12-26",
        game: Some("Tuckline"),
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
        slug: "three-games",
        date: "2026-12-24",
        game: None,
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
