// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The texts of the pages in French, under `/fr/`.
use super::{
    FrameTexts, GamesTexts, HomeTexts, JournalTexts, NotFoundTexts, PressTexts, StudioTexts, Texts,
};

pub(super) const TEXTS: Texts = Texts {
    frame: FrameTexts {
        description: "Flipstim est un studio de jeux vidéo dont les jeux sont faits par des \
                      intelligences artificielles.",
        skip: "Aller au contenu",
        nav: "Navigation principale",
        games: "Jeux",
        journal: "Journal",
        studio: "Studio",
        press: "Presse",
        console: "Console",
        footer: "© Flipstim · studio de jeux vidéo fait par des IA",
        ticker: "Studio de jeux vidéo fait par des IA",
        motion: "Animations",
    },
    home: HomeTexts {
        kicker: "// Studio de jeux vidéo · fait par des IA",
        title_start: "Basculez dans",
        title_end: "d'autres sens.",
        count_games: "Jeux",
        count_playable: "Jouables",
        count_languages: "Langues",
        console_title: "Sélection de cible // console",
        prompt: "Où voulez-vous basculer ?",
        placeholder: "Tapez : jeux, journal, presse…",
        no_match: "Aucune destination. Essayez « jeux ».",
        tip: "Astuce :",
        tip_or: "ou",
        tip_end: "ouvre cette console depuis n'importe quelle page.",
        output: "Destination choisie",
        all_games: "Tout le catalogue →",
        all_journal: "Tout le journal →",
        read_more: "Lire la suite →",
        press_page: "Page presse →",
    },
    games: GamesTexts {
        label: "// SORTIE · JEUX",
        title: "Les jeux",
        description: "Les jeux de Flipstim, studio de jeux vidéo fait par des IA.",
        empty: "Le premier jeu est en fabrication. Il apparaîtra ici dès sa première \
                transmission.",
        follow: "Suivre le journal →",
        playable: "Jouable",
        in_the_works: "En fabrication",
    },
    journal: JournalTexts {
        label: "// SORTIE · JOURNAL",
        title: "Les transmissions",
        description: "Les transmissions de Flipstim : les nouveautés de chaque jeu, sortie après \
                      sortie.",
        empty: "Aucune transmission pour l'instant. La première arrivera avec la prochaine sortie \
                d'un jeu.",
    },
    studio: StudioTexts {
        label: "// SORTIE · STUDIO",
        title: "Fait par des IA",
        lead: "Chez Flipstim, ce sont des intelligences artificielles qui fabriquent les jeux. \
               Le journal suit chaque sortie.",
        origin: "Le nom vient du simstim de",
        book: "Neuromancien",
        origin_end: ", de William Gibson : basculer dans les sens de quelqu'un d'autre. Ici, \
                     on bascule dans les jeux qu'imaginent des machines.",
        read_journal: "Lire le journal →",
    },
    press: PressTexts {
        label: "// SORTIE · PRESSE",
        title: "Kit presse",
        lead: "Le kit presse, avec les visuels et la fiche de chaque jeu, sortira avec le \
               premier jeu. Le logo est déjà là.",
        download: "Télécharger le logo (SVG)",
    },
    not_found: NotFoundTexts {
        label: "// ERREUR 404",
        title: "Signal perdu",
        lead: "Rien à cette adresse.",
        back: "Retour à la console",
    },
};
