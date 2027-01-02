// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! What the site shows: the destinations of the console, the games of the studio and the posts
//! of its journal, each one in every language. Nothing here is a placeholder: a game not yet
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
use crate::articles::{self, Article};
use crate::i18n::{Lang, Page, Tr};
use std::borrow::Borrow;
use std::collections::BTreeMap;

/// A destination of the console of the home page. Each one is a page of the site: without the
/// script of the console, its entry is a plain link to that page.
pub(crate) struct Destination {
    /// Name of its panel on the home page, read by `public/console.js`. The same in every language.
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
            es: "Juegos",
            eu: "Jokoak",
        },
        hint: Tr {
            en: "The catalogue",
            fr: "Le catalogue",
            es: "El catálogo",
            eu: "Katalogoa",
        },
    },
    Destination {
        id: "journal",
        number: "02",
        page: Page::Journal,
        label: Tr {
            en: "Journal",
            fr: "Journal",
            es: "Diario",
            eu: "Egunkaria",
        },
        hint: Tr {
            en: "Transmissions",
            fr: "Les transmissions",
            es: "Las transmisiones",
            eu: "Transmisioak",
        },
    },
    Destination {
        id: "studio",
        number: "03",
        page: Page::Studio,
        label: Tr {
            en: "Studio",
            fr: "Studio",
            es: "Estudio",
            eu: "Estudioa",
        },
        hint: Tr {
            en: "Made by AI",
            fr: "Fait par des IA",
            es: "Hecho por IA",
            eu: "AAk egina",
        },
    },
];

/// Where a game stands.
#[derive(Clone, Copy)]
pub(crate) enum Stage {
    /// The studio is making it: it cannot be played yet.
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
/// files in `public/images/`, served under `/images/`: `{name}.webp`, `width` × `height` pixels,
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

/// A short film of a game, taken from the game itself, without sound: it plays in a loop on the
/// page of the game. `name` gives its two files: `/videos/{name}.mp4` and its first image,
/// `/images/{name}.webp`, both `width` × `height` pixels.
pub(crate) struct Film {
    pub(crate) name: &'static str,
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// What it shows, for a reader who does not see it.
    pub(crate) alt: Tr,
}

impl Film {
    /// The address of the film.
    pub(crate) fn src(&self) -> String {
        format!("{}{}.mp4", crate::range::FILMS, self.name)
    }

    /// The address of its first image.
    pub(crate) fn poster(&self) -> String {
        format!("/images/{}.webp", self.name)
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
    /// Its film, if the studio has one.
    pub(crate) film: Option<Film>,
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

    /// Its capture of this name, which an article shows.
    pub(crate) fn capture(&self, name: &str) -> Option<&'static Capture> {
        self.captures.iter().find(|capture| capture.name == name)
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
    es: "Teclado, pantalla táctil o mando",
    eu: "Teklatua, ukipen-pantaila edo agintea",
};

/// The languages every game speaks.
const FOUR_LANGUAGES: Tr = Tr {
    en: "In French, English, Spanish and Basque",
    fr: "En français, anglais, espagnol et basque",
    es: "En francés, inglés, español y euskera",
    eu: "Frantsesez, ingelesez, gaztelaniaz eta euskaraz",
};

/// The games of the studio, in the order the catalogue shows them.
pub(crate) const GAMES: &[Game] = &[
    Game {
        title: "Last Cabin",
        path: Tr {
            en: "/games/last-cabin",
            fr: "/fr/jeux/last-cabin",
            es: "/es/juegos/last-cabin",
            eu: "/eu/jokoak/last-cabin",
        },
        genre: Some(Tr {
            en: "3D ski and snowboard racing · browser",
            fr: "Course de ski et snowboard 3D · navigateur",
            es: "Carreras de esquí y snowboard en 3D · navegador",
            eu: "Eski- eta snowboard-lasterketak 3Dn · nabigatzailea",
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
            es: "Inès con esquís o Marius con snowboard: baja la pista a la hora dorada, \
                 adelanta a tu rival y coge la última cabina.",
            eu: "Inès eskiekin edo Marius snowboardarekin: jaitsi pista ilunabarreko argitan, \
                 aurreratu zure aurkaria eta hartu azken kabina.",
        }),
        features: &[
            Tr {
                en: "Two riders: Inès on skis, faster in a tuck, Marius on a snowboard, better at \
                     skidding",
                fr: "Deux personnages : Inès à skis, plus rapide en schuss, Marius en snowboard, \
                     meilleur en dérapage",
                es: "Dos personajes: Inès con esquís, más rápida en schuss, y Marius con \
                     snowboard, mejor derrapando",
                eu: "Bi pertsonaia: Inès eskiekin, azkarragoa schuss jarreran, eta Marius \
                     snowboardarekin, hobea irristatzen",
            },
            Tr {
                en: "Famous runs of the Alps and the Pyrenees, extreme runs and made-up ones",
                fr: "Des pistes célèbres des Alpes et des Pyrénées, des pistes extrêmes et des \
                     pistes inventées",
                es: "Pistas famosas de los Alpes y los Pirineos, pistas extremas y pistas \
                     inventadas",
                eu: "Alpeetako eta Pirinioetako pista ospetsuak, muturreko pistak eta \
                     asmatutakoak",
            },
            Tr {
                en: "Blue, red, black or extreme, in the morning, the evening, the snow or the \
                     night",
                fr: "Bleue, rouge, noire ou extrême, le matin, le soir, sous la neige ou de nuit",
                es: "Azul, roja, negra o extrema, por la mañana, por la tarde, con nieve o de \
                     noche",
                eu: "Urdina, gorria, beltza edo muturrekoa, goizez, arratsez, elurpean edo \
                     gauez",
            },
            Tr {
                en: "Jumps and tricks: spins, flips and grabs",
                fr: "Des sauts et des figures : vrilles, saltos et grabs",
                es: "Saltos y trucos: giros, mortales y grabs",
                eu: "Jauziak eta trikimailuak: biraketak, itzulipurdiak eta grabak",
            },
            Tr {
                en: "Beat your ghost or a rival for gold, silver or bronze",
                fr: "Battez votre fantôme ou un rival pour l'or, l'argent ou le bronze",
                es: "Gana a tu fantasma o a un rival por el oro, la plata o el bronce",
                eu: "Irabazi zure mamuari edo aurkari bati, urrea, zilarra edo brontzea \
                     lortzeko",
            },
            KEYBOARD_TOUCH_GAMEPAD,
            FOUR_LANGUAGES,
        ],
        controls: &[
            Control {
                keys: Tr {
                    en: "← →",
                    fr: "← →",
                    es: "← →",
                    eu: "← →",
                },
                action: Tr {
                    en: "turn",
                    fr: "tourner",
                    es: "girar",
                    eu: "biratu",
                },
            },
            Control {
                keys: Tr {
                    en: "↑",
                    fr: "↑",
                    es: "↑",
                    eu: "↑",
                },
                action: Tr {
                    en: "tuck",
                    fr: "schuss",
                    es: "schuss",
                    eu: "schuss",
                },
            },
            Control {
                keys: Tr {
                    en: "Space",
                    fr: "Espace",
                    es: "Espacio",
                    eu: "Zuriunea",
                },
                action: Tr {
                    en: "skid",
                    fr: "déraper",
                    es: "derrapar",
                    eu: "irristatu",
                },
            },
            Control {
                keys: Tr {
                    en: "↓",
                    fr: "↓",
                    es: "↓",
                    eu: "↓",
                },
                action: Tr {
                    en: "jump",
                    fr: "sauter",
                    es: "saltar",
                    eu: "jauzi egin",
                },
            },
            Control {
                keys: Tr {
                    en: "← → · ↑ · Space",
                    fr: "← → · ↑ · Espace",
                    es: "← → · ↑ · Espacio",
                    eu: "← → · ↑ · Zuriunea",
                },
                action: Tr {
                    en: "in the air: spin, flip, grab",
                    fr: "en l'air : vrille, salto, grab",
                    es: "en el aire: giro, mortal, grab",
                    eu: "airean: biraketa, itzulipurdia, graba",
                },
            },
            Control {
                keys: Tr {
                    en: "C",
                    fr: "C",
                    es: "C",
                    eu: "C",
                },
                action: Tr {
                    en: "camera",
                    fr: "caméra",
                    es: "cámara",
                    eu: "kamera",
                },
            },
            Control {
                keys: Tr {
                    en: "R",
                    fr: "R",
                    es: "R",
                    eu: "R",
                },
                action: Tr {
                    en: "restart",
                    fr: "recommencer",
                    es: "volver a empezar",
                    eu: "berriro hasi",
                },
            },
            Control {
                keys: Tr {
                    en: "P",
                    fr: "P",
                    es: "P",
                    eu: "P",
                },
                action: Tr {
                    en: "pause",
                    fr: "pause",
                    es: "pausa",
                    eu: "pausa",
                },
            },
            Control {
                keys: Tr {
                    en: "M",
                    fr: "M",
                    es: "M",
                    eu: "M",
                },
                action: Tr {
                    en: "sound",
                    fr: "son",
                    es: "sonido",
                    eu: "soinua",
                },
            },
        ],
        film: Some(Film {
            name: "last-cabin-film",
            width: 1280,
            height: 720,
            alt: Tr {
                en: "Inès skis fast between nets and firs at sunset and overtakes a skier in \
                     green.",
                fr: "Inès descend vite entre les filets et les sapins au soleil couchant, et \
                     double un skieur en vert.",
                es: "Inès baja deprisa entre redes y abetos al atardecer y adelanta a un \
                     esquiador de verde.",
                eu: "Inès azkar jaisten da sareen eta izeien artean ilunabarrean, eta berdez \
                     jantzitako eskiatzaile bat aurreratzen du.",
            },
        }),
        captures: &[
            Capture {
                name: "last-cabin-race",
                width: 1600,
                height: 900,
                alt: Tr {
                    en: "Inès skis at 100 km/h under a low sun and has just passed a skier in \
                         green.",
                    fr: "Inès file à 100 km/h sous un soleil bas et vient de doubler un \
                         skieur en vert.",
                    es: "Inès baja a 100 km/h bajo un sol bajo y acaba de adelantar a un \
                         esquiador de verde.",
                    eu: "Inès 100 km/h-ra doa eguzki baxuaren pean, eta berdez jantzitako \
                         eskiatzaile bat aurreratu berri du.",
                },
                caption: Tr {
                    en: "Red run, evening",
                    fr: "Piste rouge, le soir",
                    es: "Pista roja, por la tarde",
                    eu: "Pista gorria, arratsean",
                },
            },
            Capture {
                name: "last-cabin-night",
                width: 1600,
                height: 900,
                alt: Tr {
                    en: "Marius carves a turn on his snowboard at night, under the moon, \
                         between strings of lights.",
                    fr: "Marius taille une courbe en snowboard, de nuit, sous la lune, entre \
                         des guirlandes lumineuses.",
                    es: "Marius traza una curva con su snowboard de noche, bajo la luna, \
                         entre guirnaldas de luces.",
                    eu: "Mariusek bihurgune bat marrazten du snowboardarekin gauez, \
                         ilargipean, argi-girlanden artean.",
                },
                caption: Tr {
                    en: "Night run",
                    fr: "Piste de nuit",
                    es: "Pista nocturna",
                    eu: "Gaueko pista",
                },
            },
            Capture {
                name: "last-cabin-couloir",
                width: 1600,
                height: 900,
                alt: Tr {
                    en: "Inès skis between two walls of rock, under falling snow.",
                    fr: "Inès descend entre deux parois rocheuses, sous la neige.",
                    es: "Inès baja entre dos paredes de roca, bajo la nieve.",
                    eu: "Inès bi arroka-hormaren artean jaisten da, elurpean.",
                },
                caption: Tr {
                    en: "Le Couloir, in the snow",
                    fr: "Le Couloir, sous la neige",
                    es: "Le Couloir, bajo la nieve",
                    eu: "Le Couloir, elurpean",
                },
            },
            Capture {
                name: "last-cabin-aliga",
                width: 1600,
                height: 900,
                alt: Tr {
                    en: "Marius rides his snowboard on l'Àliga, in front of the mountains of \
                         Andorra and a line of firs.",
                    fr: "Marius en snowboard sur l'Àliga, face aux montagnes d'Andorre et à \
                         une lisière de sapins.",
                    es: "Marius con su snowboard en l'Àliga, frente a las montañas de Andorra \
                         y una hilera de abetos.",
                    eu: "Marius snowboardarekin l'Àligan, Andorrako mendien eta izei-lerro \
                         baten aurrean.",
                },
                caption: Tr {
                    en: "L'Àliga, Andorra",
                    fr: "L'Àliga, Andorre",
                    es: "L'Àliga, Andorra",
                    eu: "L'Àliga, Andorra",
                },
            },
            Capture {
                name: "last-cabin-title",
                width: 1600,
                height: 1092,
                alt: Tr {
                    en: "Le Couloir, a black run under falling snow, between fir trees and a gondola; \
                     Inès on skis is ready to go.",
                    fr: "Le Couloir, une piste noire sous la neige, entre les sapins et une \
                     télécabine ; Inès à skis est prête à partir.",
                    es: "Le Couloir, una pista negra bajo la nieve, entre abetos y un telecabina; \
                     Inès, con esquís, está lista para salir.",
                    eu: "Le Couloir, pista beltz bat elurpean, izeien eta telekabina baten \
                     artean; Inès, eskiekin, abiatzeko prest dago.",
                },
                caption: Tr {
                    en: "Title screen",
                    fr: "Écran titre",
                    es: "Pantalla de título",
                    eu: "Izenburu-pantaila",
                },
            },
        ],
    },
    Game {
        title: "Txapela",
        path: Tr {
            en: "/games/txapela",
            fr: "/fr/jeux/txapela",
            es: "/es/juegos/txapela",
            eu: "/eu/jokoak/txapela",
        },
        genre: Some(Tr {
            en: "3D Basque pelota arcade · browser",
            fr: "Pelote basque arcade 3D · navigateur",
            es: "Pelota vasca arcade en 3D · navegador",
            eu: "Euskal pilota arcadea 3Dn · nabigatzailea",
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
            es: "Dos contra dos, a mano, con pala corta, paleta o cesta: enfréntate a \
                 principiantes, expertos o campeones en el frontón del pueblo, en la pared \
                 izquierda, en el trinquete o en la cancha de jai alai.",
            eu: "Binaka, eskuz, pala motzarekin, paletarekin edo xisterarekin: jokatu \
                 hasiberrien, trebeen edo txapeldunen aurka herriko frontoian, ezker horman, \
                 trinketean edo jai alai kantxan.",
        }),
        features: &[
            Tr {
                en: "Four specialties: the village fronton, the mur à gauche, the trinquet and \
                     the jai alai cancha",
                fr: "Quatre spécialités : le fronton du village, le mur à gauche, le trinquet et \
                     la cancha de jai alai",
                es: "Cuatro modalidades: el frontón del pueblo, la pared izquierda, el \
                     trinquete y la cancha de jai alai",
                eu: "Lau modalitate: herriko frontoia, ezker horma, trinketa eta jai alai \
                     kantxa",
            },
            Tr {
                en: "Bare-handed, with a pala corta, a paleta or a chistera, depending on the \
                     specialty",
                fr: "À main nue, à la pala corta, à la paleta ou à la chistera, selon la \
                     spécialité",
                es: "A mano, con pala corta, paleta o cesta, según la modalidad",
                eu: "Eskuz, pala motzarekin, paletarekin edo xisterarekin, modalitatearen \
                     arabera",
            },
            Tr {
                en: "Three levels: beginner, skilled and champion",
                fr: "Trois niveaux : débutant, confirmé et champion",
                es: "Tres niveles: principiante, experto y campeón",
                eu: "Hiru maila: hasiberria, trebea eta txapelduna",
            },
            Tr {
                en: "Short matches or official ones, up to the txapela",
                fr: "Des matchs courts ou officiels, jusqu'à la txapela",
                es: "Partidos cortos u oficiales, hasta la txapela",
                eu: "Partida laburrak edo ofizialak, txapelaraino",
            },
            Tr {
                en: "Teams in the colours of the ikurriña, the Basque flag",
                fr: "Des équipes aux couleurs de l'ikurriña, le drapeau basque",
                es: "Equipos con los colores de la ikurriña, la bandera vasca",
                eu: "Taldeak ikurrinaren koloreetan",
            },
            KEYBOARD_TOUCH_GAMEPAD,
            FOUR_LANGUAGES,
        ],
        controls: &[
            Control {
                keys: Tr {
                    en: "← ↑ → ↓ or WASD",
                    fr: "← ↑ → ↓ ou ZQSD",
                    es: "← ↑ → ↓ o WASD",
                    eu: "← ↑ → ↓ edo WASD",
                },
                action: Tr {
                    en: "move and aim",
                    fr: "bouger et viser",
                    es: "mover y apuntar",
                    eu: "mugitu eta bideratu",
                },
            },
            Control {
                keys: Tr {
                    en: "Space",
                    fr: "Espace",
                    es: "Espacio",
                    eu: "Zuriunea",
                },
                action: Tr {
                    en: "hit: hold, then release",
                    fr: "frapper : maintenir puis relâcher",
                    es: "golpear: mantener y soltar",
                    eu: "jo: eutsi eta askatu",
                },
            },
            Control {
                keys: Tr {
                    en: "Shift",
                    fr: "Maj",
                    es: "Mayús",
                    eu: "Maius",
                },
                action: Tr {
                    en: "dive",
                    fr: "plonger",
                    es: "tirarse",
                    eu: "jauzi egin",
                },
            },
            Control {
                keys: Tr {
                    en: "Tab or E",
                    fr: "Tab ou E",
                    es: "Tab o E",
                    eu: "Tab edo E",
                },
                action: Tr {
                    en: "switch teammate",
                    fr: "changer d'équipier",
                    es: "cambiar de compañero",
                    eu: "taldekidez aldatu",
                },
            },
            Control {
                keys: Tr {
                    en: "H or Esc",
                    fr: "H ou Échap",
                    es: "H o Esc",
                    eu: "H edo Esc",
                },
                action: Tr {
                    en: "help and pause",
                    fr: "aide et pause",
                    es: "ayuda y pausa",
                    eu: "laguntza eta pausa",
                },
            },
        ],
        film: Some(Film {
            name: "txapela-film",
            width: 1280,
            height: 720,
            alt: Tr {
                en: "Four players rally on the village fronton, between white houses with red \
                     and green shutters.",
                fr: "Quatre pilotari échangent au fronton du village, entre des maisons \
                     blanches aux volets rouges et verts.",
                es: "Cuatro pelotaris pelotean en el frontón del pueblo, entre casas blancas \
                     con contraventanas rojas y verdes.",
                eu: "Lau pilotari herriko frontoian jokatzen, leiho-ohol gorri eta berdeko \
                     etxe zurien artean.",
            },
        }),
        captures: &[
            Capture {
                name: "txapela-fronton",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "Two against two on the village fronton: a player in a red beret hits \
                         the ball with a paleta.",
                    fr: "Deux contre deux au fronton du village : un joueur au béret rouge \
                         frappe la pelote à la paleta.",
                    es: "Dos contra dos en el frontón del pueblo: un jugador con txapela roja \
                         golpea la pelota con la paleta.",
                    eu: "Binaka herriko frontoian: txapel gorriko jokalari batek pilota \
                         jotzen du paletarekin.",
                },
                caption: Tr {
                    en: "The village fronton",
                    fr: "Le fronton du village",
                    es: "El frontón del pueblo",
                    eu: "Herriko frontoia",
                },
            },
            Capture {
                name: "txapela-jaialai",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "Four players with chisteras under the floodlights of the jai alai \
                         cancha, in front of a full stand.",
                    fr: "Quatre joueurs à la chistera sous les projecteurs de la cancha de \
                         jai alai, devant une tribune pleine.",
                    es: "Cuatro jugadores con cesta bajo los focos de la cancha de jai alai, \
                         ante una grada llena.",
                    eu: "Lau jokalari xisterarekin jai alai kantxako argien pean, harmaila \
                         betearen aurrean.",
                },
                caption: Tr {
                    en: "The jai alai cancha",
                    fr: "La cancha de jai alai",
                    es: "La cancha de jai alai",
                    eu: "Jai alai kantxa",
                },
            },
            Capture {
                name: "txapela-trinquet",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "Bare-handed in the trinquet: four players rally between the green \
                         walls, in front of the crowd.",
                    fr: "À main nue en trinquet : quatre joueurs échangent entre les murs \
                         verts, devant le public.",
                    es: "A mano en el trinquete: cuatro jugadores pelotean entre las paredes \
                         verdes, ante el público.",
                    eu: "Eskuz trinketean: lau jokalari jokatzen horma berdeen artean, \
                         ikusleen aurrean.",
                },
                caption: Tr {
                    en: "The trinquet",
                    fr: "Le trinquet",
                    es: "El trinquete",
                    eu: "Trinketa",
                },
            },
            Capture {
                name: "txapela-opening",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "A pelota and a black txapela on the floor of a court, two players behind them.",
                    fr: "Une pelote et une txapela noire au sol d'un fronton, deux joueurs derrière.",
                    es: "Una pelota y una txapela negra en el suelo de un frontón, con dos \
                     jugadores detrás.",
                    eu: "Pilota bat eta txapel beltz bat frontoi bateko lurrean, eta bi jokalari \
                     atzean.",
                },
                caption: Tr {
                    en: "Opening film",
                    fr: "Film d'ouverture",
                    es: "Película de apertura",
                    eu: "Hasierako filma",
                },
            },
        ],
    },
    Game {
        title: "Tuckline",
        path: Tr {
            en: "/games/tuckline",
            fr: "/fr/jeux/tuckline",
            es: "/es/juegos/tuckline",
            eu: "/eu/jokoak/tuckline",
        },
        genre: Some(Tr {
            en: "3D downhill longboarding · browser",
            fr: "Longboard de descente 3D · navigateur",
            es: "Descenso en longboard en 3D · navegador",
            eu: "Longboard-jaitsiera 3Dn · nabigatzailea",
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
            es: "Baja el Puerto de los Alerces, la Cuesta de la Lavanda y las Curvas de la \
                 Luna: esquiva coches y ovejas, derrapa en las curvas y llega abajo antes que \
                 tu rival.",
            eu: "Jaitsi Alertzeen mendatea, Izpilikuaren aldapa eta Ilargiaren bihurguneak: \
                 saihestu autoak eta ardiak, irristatu bihurguneetan eta iritsi behera zure \
                 aurkaria baino lehen.",
        }),
        features: &[
            Tr {
                en: "Three passes: Larch Pass, easy, Lavender Hill and its 7 switchbacks, \
                     Moonlight Hairpins and its 17",
                fr: "Trois cols : le Col des Mélèzes, facile, la Côte des Lavandes et ses 7 \
                     lacets, les Lacets de la Lune et leurs 17",
                es: "Tres puertos: el Puerto de los Alerces, fácil, la Cuesta de la Lavanda y \
                     sus 7 horquillas, las Curvas de la Luna y sus 17",
                eu: "Hiru mendate: Alertzeen mendatea, erraza, Izpilikuaren aldapa eta bere 7 \
                     bihurgune itxiak, Ilargiaren bihurguneak eta bere 17ak",
            },
            Tr {
                en: "Ride as a man or a woman, against a rival skater",
                fr: "Un homme ou une femme sur la planche, face à un rival",
                es: "Un hombre o una mujer sobre la tabla, contra un rival",
                eu: "Gizon bat edo emakume bat ohol gainean, aurkari baten kontra",
            },
            Tr {
                en: "Skim past cars to score points, and fill your boost to spend it on a straight",
                fr: "Frôlez les voitures pour marquer des points, et remplissez votre élan pour le \
                     dépenser en ligne droite",
                es: "Roza los coches para sumar puntos y llena tu impulso para gastarlo en \
                     una recta",
                eu: "Pasa autoen ondo-ondotik puntuak lortzeko, eta bete bultzada \
                     zuzenguneetan gastatzeko",
            },
            Tr {
                en: "Hold the slide through a hairpin: the longer you hold, the harder you launch",
                fr: "Tenez la glisse dans l'épingle : plus vous tenez, plus vous repartez fort",
                es: "Aguanta el derrape en la horquilla: cuanto más aguantas, más fuerte \
                     sales",
                eu: "Eutsi irristadari bihurgune itxian: zenbat eta gehiago eutsi, orduan eta \
                     indartsuago aterako zara",
            },
            Tr {
                en: "Easy, normal or hard",
                fr: "Facile, normale ou difficile",
                es: "Fácil, normal o difícil",
                eu: "Erraza, arrunta edo zaila",
            },
            KEYBOARD_TOUCH_GAMEPAD,
            FOUR_LANGUAGES,
        ],
        controls: &[
            Control {
                keys: Tr {
                    en: "← →",
                    fr: "← →",
                    es: "← →",
                    eu: "← →",
                },
                action: Tr {
                    en: "steer",
                    fr: "tourner",
                    es: "girar",
                    eu: "biratu",
                },
            },
            Control {
                keys: Tr {
                    en: "↑",
                    fr: "↑",
                    es: "↑",
                    eu: "↑",
                },
                action: Tr {
                    en: "tuck",
                    fr: "schuss",
                    es: "agacharse",
                    eu: "makurtu",
                },
            },
            Control {
                keys: Tr {
                    en: "↓",
                    fr: "↓",
                    es: "↓",
                    eu: "↓",
                },
                action: Tr {
                    en: "foot brake",
                    fr: "frein au pied",
                    es: "freno con el pie",
                    eu: "oinarekin balaztatu",
                },
            },
            Control {
                keys: Tr {
                    en: "Space",
                    fr: "Espace",
                    es: "Espacio",
                    eu: "Zuriunea",
                },
                action: Tr {
                    en: "slide",
                    fr: "glisser",
                    es: "derrapar",
                    eu: "irristatu",
                },
            },
            Control {
                keys: Tr {
                    en: "E",
                    fr: "E",
                    es: "E",
                    eu: "E",
                },
                action: Tr {
                    en: "boost",
                    fr: "élan",
                    es: "impulso",
                    eu: "bultzada",
                },
            },
            Control {
                keys: Tr {
                    en: "V",
                    fr: "V",
                    es: "V",
                    eu: "V",
                },
                action: Tr {
                    en: "view",
                    fr: "vue",
                    es: "vista",
                    eu: "ikuspegia",
                },
            },
            Control {
                keys: Tr {
                    en: "R",
                    fr: "R",
                    es: "R",
                    eu: "R",
                },
                action: Tr {
                    en: "restart",
                    fr: "recommencer",
                    es: "volver a empezar",
                    eu: "berriro hasi",
                },
            },
            Control {
                keys: Tr {
                    en: "P or Esc",
                    fr: "P ou Échap",
                    es: "P o Esc",
                    eu: "P edo Esc",
                },
                action: Tr {
                    en: "pause",
                    fr: "pause",
                    es: "pausa",
                    eu: "pausa",
                },
            },
            Control {
                keys: Tr {
                    en: "M",
                    fr: "M",
                    es: "M",
                    eu: "M",
                },
                action: Tr {
                    en: "sound",
                    fr: "son",
                    es: "sonido",
                    eu: "soinua",
                },
            },
        ],
        film: Some(Film {
            name: "tuckline-film",
            width: 1280,
            height: 720,
            alt: Tr {
                en: "A longboarder rides down a pass between autumn larches, skirts roadworks \
                     and closes in on her rival.",
                fr: "Une longboardeuse dévale un col entre des mélèzes d'automne, contourne \
                     un chantier et rattrape son rival.",
                es: "Una longboarder baja un puerto entre alerces de otoño, esquiva unas \
                     obras y alcanza a su rival.",
                eu: "Longboardlari bat mendate batean behera udazkeneko alertzeen artean, \
                     obra batzuk saihestu eta aurkariarengana hurbiltzen da.",
            },
        }),
        captures: &[
            Capture {
                name: "tuckline-larch",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "A longboarder in a red and white shirt skims past a car on a pass \
                         lined with autumn larches.",
                    fr: "Une longboardeuse en t-shirt rouge et blanc frôle une voiture sur un \
                         col bordé de mélèzes d'automne.",
                    es: "Una longboarder con camiseta roja y blanca roza un coche en un \
                         puerto bordeado de alerces de otoño.",
                    eu: "Longboardlari bat, kamiseta gorri-zuriarekin, auto baten \
                         ondo-ondotik igarotzen da udazkeneko alertzez inguratutako \
                         mendatean.",
                },
                caption: Tr {
                    en: "Larch Pass",
                    fr: "Col des Mélèzes",
                    es: "Puerto de los Alerces",
                    eu: "Alertzeen mendatea",
                },
            },
            Capture {
                name: "tuckline-lavender",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "The longboarder slides through a bend between a stone wall and rows \
                         of lavender.",
                    fr: "La longboardeuse glisse dans un virage, entre un muret de pierre et \
                         des rangs de lavande.",
                    es: "La longboarder derrapa en una curva, entre un muro de piedra e \
                         hileras de lavanda.",
                    eu: "Longboardlaria irristatzen doa bihurgune batean, harrizko horma \
                         baten eta izpiliku-ilaren artean.",
                },
                caption: Tr {
                    en: "Lavender Hill",
                    fr: "Côte des Lavandes",
                    es: "Cuesta de la Lavanda",
                    eu: "Izpilikuaren aldapa",
                },
            },
            Capture {
                name: "tuckline-moon",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "A longboarder in a red shirt rides a wet road at night, past a \
                         chalet with lit windows.",
                    fr: "Un longboardeur en t-shirt rouge descend une route mouillée, de \
                         nuit, devant un chalet aux fenêtres éclairées.",
                    es: "Un longboarder con camiseta roja baja de noche por una carretera \
                         mojada, junto a un chalé con las ventanas iluminadas.",
                    eu: "Longboardlari bat, kamiseta gorriarekin, errepide busti batean \
                         behera gauez, leihoak argituta dituen txalet baten ondoan.",
                },
                caption: Tr {
                    en: "Moonlight Hairpins",
                    fr: "Lacets de la Lune",
                    es: "Curvas de la Luna",
                    eu: "Ilargiaren bihurguneak",
                },
            },
            Capture {
                name: "tuckline-loading",
                width: 1600,
                height: 900,
                alt: Tr {
                    en: "Two longboarders race down a mountain road between autumn larches.",
                    fr: "Deux longboardeurs dévalent une route de col entre des mélèzes \
                         d'automne.",
                    es: "Dos longboarders bajan a toda velocidad por un puerto entre alerces \
                         de otoño.",
                    eu: "Bi longboardlari mendate batean behera, udazkeneko alertzeen artean.",
                },
                caption: Tr {
                    en: "Loading screen",
                    fr: "Écran de chargement",
                    es: "Pantalla de carga",
                    eu: "Kargatze-pantaila",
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
                    es: "Dos riders esperan bajo la pancarta de salida; el menú ofrece el \
                         rider, la dificultad y las tres carreteras.",
                    eu: "Bi rider zain irteerako pankartaren azpian; menuak riderra, \
                         zailtasuna eta hiru errepideak eskaintzen ditu.",
                },
                caption: Tr {
                    en: "Title screen",
                    fr: "Écran titre",
                    es: "Pantalla de título",
                    eu: "Izenburu-pantaila",
                },
            },
        ],
    },
    Game {
        title: "Postkart",
        path: Tr {
            en: "/games/postkart",
            fr: "/fr/jeux/postkart",
            es: "/es/juegos/postkart",
            eu: "/eu/jokoak/postkart",
        },
        genre: Some(Tr {
            en: "3D kart racing · browser",
            fr: "Course de karts 3D · navigateur",
            es: "Carreras de karts en 3D · navegador",
            eu: "Kart-lasterketak 3Dn · nabigatzailea",
        }),
        // Its site is not online yet. Once it is, it becomes `Stage::Playable`, with the
        // repository `flipstim/postkart`.
        stage: Stage::InTheWorks,
        pitch: Some(Tr {
            en: "Every race is a postcard from the South-West of France: tip into the \
                 reflection of Bordeaux, surf down the Dune of Pilat and take off from the \
                 Pic du Midi, against seven other drivers.",
            fr: "Chaque course est une carte postale du Sud-Ouest : basculez dans le reflet \
                 de Bordeaux, surfez sur la dune du Pilat et décollez du Pic du Midi, face à \
                 sept autres pilotes.",
            es: "Cada carrera es una postal del suroeste de Francia: salta al reflejo de \
                 Burdeos, surfea la duna de Pilat y despega desde el Pic du Midi, contra \
                 otros siete pilotos.",
            eu: "Lasterketa bakoitza Frantziako hego-mendebaldeko postal bat da: murgildu \
                 Bordeleko islan, egin surf Pilateko dunan eta hartu hegan Pic du Miditik, \
                 beste zazpi pilotuen aurka.",
        }),
        features: &[
            Tr {
                en: "Eight races, from the water mirror of Bordeaux to Espelette, each with \
                     its own shortcut",
                fr: "Huit courses, du miroir d'eau de Bordeaux à Espelette, chacune avec son \
                     raccourci",
                es: "Ocho carreras, del espejo de agua de Burdeos a Espelette, cada una con \
                     su atajo",
                eu: "Zortzi lasterketa, Bordeleko ur-ispilutik Ezpeletaraino, bakoitza bere \
                     lasterbidearekin",
            },
            Tr {
                en: "Races that change as you drive: the tide rises at Hossegor, cows run \
                     loose in Bayonne, a train cuts across the Landes forest",
                fr: "Des circuits qui changent en pleine course : la marée monte à Hossegor, \
                     les vaches sont lâchées à Bayonne, un train coupe la forêt des Landes",
                es: "Circuitos que cambian en plena carrera: la marea sube en Hossegor, \
                     sueltan las vacas en Bayona, un tren cruza el bosque de las Landas",
                eu: "Lasterketan bertan aldatzen diren zirkuituak: itsasoa igotzen da \
                     Hossegorren, behiak askatzen dituzte Baionan, tren batek Landetako basoa \
                     zeharkatzen du",
            },
            Tr {
                en: "Eight drivers, each with their own power and home race, all on the track \
                     together",
                fr: "Huit pilotes, chacun avec son pouvoir et sa course, tous ensemble sur la \
                     piste",
                es: "Ocho pilotos, cada uno con su poder y su carrera, todos juntos en la \
                     pista",
                eu: "Zortzi pilotu, bakoitza bere botere eta lasterketarekin, denak batera \
                     pistan",
            },
            Tr {
                en: "Single races or two cups of four races",
                fr: "Des courses seules ou deux coupes de quatre courses",
                es: "Carreras sueltas o dos copas de cuatro carreras",
                eu: "Lasterketa solteak edo lau lasterketako bi kopa",
            },
            Tr {
                en: "Three speeds: Éco, Prioritaire and Express",
                fr: "Trois vitesses : Éco, Prioritaire et Express",
                es: "Tres velocidades: Éco, Prioritaire y Express",
                eu: "Hiru abiadura: Éco, Prioritaire eta Express",
            },
            Tr {
                en: "Keyboard or touch screen",
                fr: "Clavier ou écran tactile",
                es: "Teclado o pantalla táctil",
                eu: "Teklatua edo ukipen-pantaila",
            },
            Tr {
                en: "In French",
                fr: "En français",
                es: "En francés",
                eu: "Frantsesez",
            },
        ],
        controls: &[
            Control {
                keys: Tr {
                    en: "← →",
                    fr: "← →",
                    es: "← →",
                    eu: "← →",
                },
                action: Tr {
                    en: "steer",
                    fr: "tourner",
                    es: "girar",
                    eu: "biratu",
                },
            },
            Control {
                keys: Tr {
                    en: "↑",
                    fr: "↑",
                    es: "↑",
                    eu: "↑",
                },
                action: Tr {
                    en: "accelerate",
                    fr: "accélérer",
                    es: "acelerar",
                    eu: "azeleratu",
                },
            },
            Control {
                keys: Tr {
                    en: "↓",
                    fr: "↓",
                    es: "↓",
                    eu: "↓",
                },
                action: Tr {
                    en: "brake, then reverse",
                    fr: "freiner, puis reculer",
                    es: "frenar y luego ir marcha atrás",
                    eu: "balaztatu, gero atzera egin",
                },
            },
            Control {
                keys: Tr {
                    en: "Space",
                    fr: "Espace",
                    es: "Espacio",
                    eu: "Zuriunea",
                },
                action: Tr {
                    en: "drift: hold, then release; in the air, a trick",
                    fr: "déraper : maintenir, puis relâcher ; en l'air, une figure",
                    es: "derrapar: mantener y soltar; en el aire, un truco",
                    eu: "irristatu: eutsi eta askatu; airean, trikimailu bat",
                },
            },
            Control {
                keys: Tr {
                    en: "F",
                    fr: "F",
                    es: "F",
                    eu: "F",
                },
                action: Tr {
                    en: "the move of the race: reflection, surf, wing…",
                    fr: "le geste du circuit : reflet, surf, aile…",
                    es: "el gesto del circuito: reflejo, surf, ala…",
                    eu: "zirkuituaren keinua: isla, surfa, hegala…",
                },
            },
            Control {
                keys: Tr {
                    en: "E",
                    fr: "E",
                    es: "E",
                    eu: "E",
                },
                action: Tr {
                    en: "use the item",
                    fr: "utiliser l'objet",
                    es: "usar el objeto",
                    eu: "objektua erabili",
                },
            },
            Control {
                keys: Tr {
                    en: "R",
                    fr: "R",
                    es: "R",
                    eu: "R",
                },
                action: Tr {
                    en: "power of the driver",
                    fr: "pouvoir du pilote",
                    es: "poder del piloto",
                    eu: "pilotuaren boterea",
                },
            },
            Control {
                keys: Tr {
                    en: "P or Esc",
                    fr: "P ou Échap",
                    es: "P o Esc",
                    eu: "P edo Esc",
                },
                action: Tr {
                    en: "pause",
                    fr: "pause",
                    es: "pausa",
                    eu: "pausa",
                },
            },
            Control {
                keys: Tr {
                    en: "M",
                    fr: "M",
                    es: "M",
                    eu: "M",
                },
                action: Tr {
                    en: "sound",
                    fr: "son",
                    es: "sonido",
                    eu: "soinua",
                },
            },
        ],
        film: Some(Film {
            name: "postkart-film",
            width: 1280,
            height: 720,
            alt: Tr {
                en: "Merlot's barrel kart crosses Place de la Bourse in Bordeaux at dusk, \
                     dodges a shooting star and comes back to daylight.",
                fr: "Le kart en barrique de Merlot traverse la place de la Bourse à Bordeaux \
                     au crépuscule, évite une étoile filante et revient au jour.",
                es: "El kart de Merlot, hecho con una barrica, cruza la plaza de la Bolsa de \
                     Burdeos al anochecer, esquiva una estrella fugaz y vuelve a la luz del \
                     día.",
                eu: "Merloten upelezko kartak Bordeleko Burtsa plaza zeharkatzen du \
                     ilunabarrean, izar iheskor bat saihestu eta egunaren argira itzultzen \
                     da.",
            },
        }),
        captures: &[
            Capture {
                name: "postkart-bordeaux",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "Merlot drives his barrel kart across Place de la Bourse in Bordeaux, \
                         lit up at dusk, behind three other karts.",
                    fr: "Merlot, dans son kart en barrique, traverse la place de la Bourse à \
                         Bordeaux, illuminée au crépuscule, derrière trois autres karts.",
                    es: "Merlot, en su kart hecho con una barrica, cruza la plaza de la Bolsa \
                         de Burdeos, iluminada al anochecer, detrás de otros tres karts.",
                    eu: "Merlotek, upelez egindako kartean, Bordeleko Burtsa plaza \
                         zeharkatzen du, ilunabarrean argiztatuta, beste hiru karten atzetik.",
                },
                caption: Tr {
                    en: "Bordeaux, in the reflection",
                    fr: "Bordeaux, dans le reflet",
                    es: "Burdeos, en el reflejo",
                    eu: "Bordele, islaren barruan",
                },
            },
            Capture {
                name: "postkart-bayonne",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "Two karts race at night between half-timbered houses, under garlands \
                         and fairy lights.",
                    fr: "Deux karts foncent de nuit entre des maisons à colombages, sous les \
                         fanions et les guirlandes.",
                    es: "Dos karts corren de noche entre casas con entramado de madera, bajo \
                         banderines y guirnaldas de luces.",
                    eu: "Bi kart gauez lasterka, egurrezko bilbadura duten etxeen artean, \
                         banderatxoen eta argi-girlanden azpian.",
                },
                caption: Tr {
                    en: "The Fêtes de Bayonne",
                    fr: "Les Fêtes de Bayonne",
                    es: "Las Fiestas de Bayona",
                    eu: "Baionako Bestak",
                },
            },
            Capture {
                name: "postkart-pilat",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "Maylis speeds along the beach at the foot of the dune, side by side \
                         with five karts.",
                    fr: "Maylis file sur la plage au pied de la dune, au coude-à-coude avec \
                         cinq karts.",
                    es: "Maylis corre por la playa al pie de la duna, codo con codo con cinco \
                         karts.",
                    eu: "Maylis hondartzan zehar doa, dunaren oinean, beste bost kartekin \
                         lehian.",
                },
                caption: Tr {
                    en: "The Dune of Pilat",
                    fr: "La dune du Pilat",
                    es: "La duna de Pilat",
                    eu: "Pilateko duna",
                },
            },
            Capture {
                name: "postkart-pic",
                width: 1280,
                height: 720,
                alt: Tr {
                    en: "Stella's kart glides under a pink wing above the firs and the clouds \
                         of the Pyrenees.",
                    fr: "Le kart de Stella plane sous une aile rose, au-dessus des sapins et \
                         des nuages des Pyrénées.",
                    es: "El kart de Stella planea bajo un ala rosa, sobre los abetos y las \
                         nubes de los Pirineos.",
                    eu: "Stellaren kartak hegal arrosa baten azpian planeatzen du, \
                         Pirinioetako izeien eta hodeien gainetik.",
                },
                caption: Tr {
                    en: "Pic du Midi",
                    fr: "Pic du Midi",
                    es: "Pic du Midi",
                    eu: "Pic du Midi",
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
    /// Its article, for a post with its own page. A release has none.
    pub(crate) article: Option<Article>,
    /// Its title.
    pub(crate) title: Tr,
    /// What it tells, in one line.
    pub(crate) summary: Tr,
}

impl Post {
    /// The game it is about, if any.
    pub(crate) fn subject(&self) -> Option<&'static Game> {
        GAMES.iter().find(|game| Some(game.title) == self.game)
    }

    /// Its address in `lang`: the page of its article, or else its entry in the journal.
    pub(crate) fn href(&self, lang: impl Borrow<Lang>) -> String {
        let lang = *lang.borrow();
        match &self.article {
            Some(article) => article.path.get(lang).to_owned(),
            None => format!("{}#{}", Page::Journal.path(lang), self.slug),
        }
    }
}

/// The posts of the journal, the most recent first. Each release of a game gets one, written for
/// players from its changelog, in one line: the features a player notices, never the tools that
/// made the game (rendering, build, deployment, continuous integration, data sources). Its title
/// reads `<game> <major>.<minor>: <hook>`; the first releases of the three launch games share the
/// first post. An article (`src/articles.rs`) is a post with its own page, which may tell how a game
/// was made. The same change sets the `version` of the game in [`GAMES`] to that release, so
/// the site never shows an older version than its journal.
pub(crate) const POSTS: &[Post] = &[
    Post {
        slug: "how-last-cabin-was-made",
        date: "2026-12-30",
        game: Some("Last Cabin"),
        article: Some(articles::LAST_CABIN),
        title: Tr {
            en: "How Last Cabin was made",
            fr: "Comment Last Cabin a été fait",
            es: "Cómo se hizo Last Cabin",
            eu: "Nola egin zen Last Cabin",
        },
        summary: Tr {
            en: "From a made-up piste to real mountains, in four days: what the artificial \
                 intelligences did, what a person chose, and what had to be done again.",
            fr: "D'une piste inventée à de vraies montagnes, en quatre jours : ce qu'ont fait les \
                 intelligences artificielles, ce qu'une personne a choisi, et ce qu'il a fallu \
                 refaire.",
            es: "De una pista inventada a montañas de verdad, en cuatro días: lo que hicieron las \
                 inteligencias artificiales, lo que eligió una persona y lo que hubo que rehacer.",
            eu: "Asmatutako pista batetik benetako mendietara, lau egunetan: adimen artifizialek \
                 egin zutena, pertsona batek aukeratu zuena eta berriro egin behar izan zena.",
        },
    },
    Post {
        slug: "tuckline-0-3",
        date: "2026-12-27",
        game: Some("Tuckline"),
        article: None,
        title: Tr {
            en: "Tuckline 0.3: boost and gamepad",
            fr: "Tuckline 0.3 : l'élan et la manette",
            es: "Tuckline 0.3: el impulso y el mando",
            eu: "Tuckline 0.3: bultzada eta agintea",
        },
        summary: Tr {
            en: "Skim cars and slide to fill your boost, nail the start on the signal, hold a \
                 slide longer to launch harder, and play with a gamepad, in Spanish or Basque too.",
            fr: "Frôlez les voitures et glissez pour remplir votre élan, partez pile au signal, \
                 tenez la glisse pour repartir plus fort, et jouez à la manette, aussi en espagnol \
                 ou en basque.",
            es: "Roza los coches y derrapa para llenar tu impulso, sal justo con la señal, \
                 aguanta el derrape para salir más fuerte y juega con mando, también en \
                 español o en euskera.",
            eu: "Pasa autoen ondotik eta irristatu bultzada betetzeko, atera seinalearekin \
                 batera, eutsi irristadari indartsuago ateratzeko, eta jokatu agintearekin, \
                 gaztelaniaz edo euskaraz ere.",
        },
    },
    Post {
        slug: "last-cabin-0-4",
        date: "2026-12-27",
        game: Some("Last Cabin"),
        article: None,
        title: Tr {
            en: "Last Cabin 0.4: extreme runs",
            fr: "Last Cabin 0.4 : les pistes extrêmes",
            es: "Last Cabin 0.4: las pistas extremas",
            eu: "Last Cabin 0.4: muturreko pistak",
        },
        summary: Tr {
            en: "Extreme runs and a giant slalom arrive, mountains, forests and clouds look truer, \
                 and the game now speaks English, Spanish and Basque.",
            fr: "Des pistes extrêmes et un slalom géant arrivent, montagnes, forêts et nuages sont \
                 plus vrais, et le jeu parle désormais anglais, espagnol et basque.",
            es: "Llegan pistas extremas y un eslalon gigante, las montañas, los bosques y las \
                 nubes son más reales, y el juego ya habla inglés, español y euskera.",
            eu: "Muturreko pistak eta slalom erraldoi bat iritsi dira, mendiak, basoak eta \
                 hodeiak errealagoak dira, eta jokoak orain ingelesez, gaztelaniaz eta \
                 euskaraz hitz egiten du.",
        },
    },
    Post {
        slug: "txapela-0-3",
        date: "2026-12-27",
        game: Some("Txapela"),
        article: None,
        title: Tr {
            en: "Txapela 0.3: in the colours of the ikurriña",
            fr: "Txapela 0.3 : aux couleurs de l'ikurriña",
            es: "Txapela 0.3: con los colores de la ikurriña",
            eu: "Txapela 0.3: ikurrinaren koloreetan",
        },
        summary: Tr {
            en: "Teams and courts wear the red, green and white of the Basque flag, the pilotari \
                 have a new look, and the game now speaks Spanish, English and Basque.",
            fr: "Équipes et terrains portent le rouge, le vert et le blanc du drapeau basque, les \
                 pilotari changent d'allure, et le jeu parle désormais espagnol, anglais et \
                 basque.",
            es: "Equipos y canchas llevan el rojo, el verde y el blanco de la bandera vasca, \
                 los pelotaris cambian de aspecto y el juego ya habla español, inglés y \
                 euskera.",
            eu: "Taldeek eta kantxek ikurrinaren gorria, berdea eta zuria daramatzate, \
                 pilotariek itxura berria dute, eta jokoak orain gaztelaniaz, ingelesez eta \
                 euskaraz hitz egiten du.",
        },
    },
    Post {
        slug: "last-cabin-0-3",
        date: "2026-12-26",
        game: Some("Last Cabin"),
        article: None,
        title: Tr {
            en: "Last Cabin 0.3: its name and real mountains",
            fr: "Last Cabin 0.3 : son nom et de vraies montagnes",
            es: "Last Cabin 0.3: su nombre y montañas de verdad",
            eu: "Last Cabin 0.3: bere izena eta benetako mendiak",
        },
        summary: Tr {
            en: "The game now shows its name and logo, and every famous run lies on its real \
                 relief, with its forests and lifts.",
            fr: "Le jeu affiche désormais son nom et son logo, et chaque piste célèbre court sur \
                 son vrai relief, avec ses forêts et ses remontées.",
            es: "El juego ya muestra su nombre y su logo, y cada pista famosa discurre sobre \
                 su relieve real, con sus bosques y sus remontes.",
            eu: "Jokoak bere izena eta logoa erakusten ditu orain, eta pista ospetsu bakoitza \
                 bere benetako erliebearen gainean dago, bere baso eta igogailuekin.",
        },
    },
    Post {
        slug: "txapela-0-2",
        date: "2026-12-26",
        game: Some("Txapela"),
        article: None,
        title: Tr {
            en: "Txapela 0.2: four specialties, real matches",
            fr: "Txapela 0.2 : quatre spécialités, de vrais matchs",
            es: "Txapela 0.2: cuatro modalidades, partidos de verdad",
            eu: "Txapela 0.2: lau modalitate, benetako partidak",
        },
        summary: Tr {
            en: "The mur à gauche and jai alai join the fronton and the trinquet. Play official \
                 matches, on phones too, and win the txapela.",
            fr: "Le mur à gauche et le jai alai rejoignent le fronton et le trinquet. Jouez des \
                 matchs officiels, aussi sur téléphone, et gagnez la txapela.",
            es: "La pared izquierda y el jai alai se unen al frontón y al trinquete. Juega \
                 partidos oficiales, también en el móvil, y gana la txapela.",
            eu: "Ezker horma eta jai alaia frontoiari eta trinketari batu zaizkie. Jokatu \
                 partida ofizialak, mugikorrean ere bai, eta irabazi txapela.",
        },
    },
    Post {
        slug: "last-cabin-0-2",
        date: "2026-12-26",
        game: Some("Last Cabin"),
        article: None,
        title: Tr {
            en: "Last Cabin 0.2: the real pistes",
            fr: "Last Cabin 0.2 : les vraies pistes",
            es: "Last Cabin 0.2: las pistas de verdad",
            eu: "Last Cabin 0.2: benetako pistak",
        },
        summary: Tr {
            en: "Pick your piste, among them famous runs of the Alps and the Pyrenees traced from \
                 the real ones, and beat your ghost or a rival of three levels to win medals.",
            fr: "Choisissez votre piste, dont des descentes célèbres des Alpes et des Pyrénées \
                 tracées d'après les vraies, et battez votre fantôme ou un rival à trois niveaux \
                 pour gagner des médailles.",
            es: "Elige tu pista, entre ellas descensos famosos de los Alpes y los Pirineos \
                 trazados a partir de los reales, y gana a tu fantasma o a un rival de tres \
                 niveles para conseguir medallas.",
            eu: "Aukeratu zure pista, tartean Alpeetako eta Pirinioetako jaitsiera ospetsuak, \
                 benetakoetatik marraztuak, eta irabazi zure mamuari edo hiru mailatako \
                 aurkari bati dominak lortzeko.",
        },
    },
    Post {
        slug: "tuckline-0-2",
        date: "2026-12-26",
        game: Some("Tuckline"),
        article: None,
        title: Tr {
            en: "Tuckline 0.2: the road comes alive",
            fr: "Tuckline 0.2 : la route s'anime",
            es: "Tuckline 0.2: la carretera cobra vida",
            eu: "Tuckline 0.2: errepidea bizirik",
        },
        summary: Tr {
            en: "Cars brake and honk, each road has its own music, three difficulty levels, truer \
                 falls and new switchbacks on Lavender Hill and Moonlight Hairpins.",
            fr: "Les voitures freinent et klaxonnent, chaque route a sa musique, trois niveaux de \
                 difficulté, des chutes plus vraies et de nouveaux lacets sur la Côte des Lavandes \
                 et les Lacets de la Lune.",
            es: "Los coches frenan y pitan, cada carretera tiene su música, tres niveles de \
                 dificultad, caídas más reales y nuevas horquillas en la Cuesta de la Lavanda \
                 y las Curvas de la Luna.",
            eu: "Autoek balaztatu eta klaxona jotzen dute, errepide bakoitzak bere musika du, \
                 hiru zailtasun-maila, erorketa errealagoak eta bihurgune itxi berriak \
                 Izpilikuaren aldapan eta Ilargiaren bihurguneetan.",
        },
    },
    Post {
        slug: "three-games",
        date: "2026-12-24",
        game: None,
        article: None,
        title: Tr {
            en: "Three games to begin with",
            fr: "Trois jeux pour commencer",
            es: "Tres juegos para empezar",
            eu: "Hiru joko hasteko",
        },
        summary: Tr {
            en: "Last Cabin, Tuckline and Txapela can be played in the browser: a ski race, a \
                 longboard descent and a game of Basque pelota.",
            fr: "Last Cabin, Tuckline et Txapela se jouent dans le navigateur : une course de ski, \
                 une descente en longboard et une partie de pelote basque.",
            es: "Last Cabin, Tuckline y Txapela se juegan en el navegador: una carrera de \
                 esquí, un descenso en longboard y un partido de pelota vasca.",
            eu: "Last Cabin, Tuckline eta Txapela nabigatzailean jokatzen dira: \
                 eski-lasterketa bat, longboard-jaitsiera bat eta euskal pilota partida bat.",
        },
    },
];
