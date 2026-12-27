// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The texts of the pages in French, under `/fr/`.
use super::{FrameTexts, GamesTexts, HomeTexts, JournalTexts, NotFoundTexts, StudioTexts, Texts};

pub(super) const TEXTS: Texts = Texts {
    frame: FrameTexts {
        description: "Flipstim est un studio de jeux vidéo dont les jeux sont faits par des \
                      intelligences artificielles.",
        skip: "Aller au contenu",
        nav: "Navigation principale",
        games: "Jeux",
        journal: "Journal",
        studio: "Studio",
        console: "Console",
        footer: "© Flipstim · studio de jeux vidéo fait par des IA",
        ticker: "Studio de jeux vidéo fait par des IA",
        motion: "Animations",
        news: "Nouveau",
        feed: "Flux du journal",
        card_alt: "Le logo de Flipstim, un F au coin entaillé, à côté du nom du studio.",
    },
    home: HomeTexts {
        kicker: "// Studio de jeux vidéo · fait par des IA",
        title_start: "Basculez dans",
        title_end: "d'autres sens.",
        lead: "Des jeux vidéo à jouer directement dans le navigateur, sans rien installer.",
        play: "Jouer maintenant",
        count_games: "Jeux",
        count_latest: "Dernière transmission",
        count_languages: "Langues",
        console_title: "Sélection de cible // console",
        prompt: "Où voulez-vous basculer ?",
        placeholder: "Tapez : jeux, journal, studio…",
        no_match: "Aucune destination. Essayez « jeux ».",
        tip: "Astuce :",
        tip_or: "ou",
        tip_end: "ouvre cette console depuis n'importe quelle page.",
        output: "Destination choisie",
        all_games: "Tout le catalogue →",
        all_journal: "Tout le journal →",
        read_more: "Lire la suite →",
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
        play: "Jouer",
        play_now: "Jouer maintenant",
        breadcrumb: "Fil d'Ariane",
        captures: "Captures",
        download: "Taille réelle",
        features: "Au programme",
        controls: "Commandes",
        keys: "Touches",
        action: "Action",
        news: "Nouveautés",
        others: "Autres jeux",
    },
    journal: JournalTexts {
        label: "// SORTIE · JOURNAL",
        title: "Les transmissions",
        description: "Les transmissions de Flipstim : les nouveautés de chaque jeu, sortie après \
                      sortie.",
        empty: "Aucune transmission pour l'instant. La première arrivera avec la prochaine sortie \
                d'un jeu.",
        all: "Tout le journal →",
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
        description: "Flipstim, studio de jeux vidéo dont les jeux sont faits par des IA : \
                      l'origine de son nom et son kit presse.",
        press_title: "Kit presse",
        press_lead: "Pour écrire sur Flipstim : les faits, le logo et les captures de chaque jeu.",
        fact_made_by: "Fait par",
        fact_made_by_value: "Des IA",
        fact_games: "Jeux",
        fact_played: "Se joue",
        fact_played_value: "Dans le navigateur, au clavier, sur écran tactile ou à la manette",
        fact_since: "Premiers jeux",
        fact_since_value: "Décembre 2026",
        fact_languages: "Langues du site",
        captures: "Les captures de chaque jeu sont sur sa page :",
        download_png: "Télécharger le logo (PNG)",
        download: "Télécharger le logo (SVG)",
        read_journal: "Lire le journal →",
    },
    not_found: NotFoundTexts {
        label: "// ERREUR 404",
        title: "Signal perdu",
        lead: "Rien à cette adresse.",
        back: "Retour à la console",
    },
};
