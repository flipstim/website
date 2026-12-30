// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The texts of the pages in Spanish, under `/es/`.
use super::{FrameTexts, GamesTexts, HomeTexts, JournalTexts, NotFoundTexts, StudioTexts, Texts};

pub(super) const TEXTS: Texts = Texts {
    frame: FrameTexts {
        description: "Flipstim es un estudio de videojuegos cuyos juegos están hechos por \
                      inteligencias artificiales.",
        skip: "Ir al contenido",
        nav: "Navegación principal",
        languages: "Idiomas",
        games: "Juegos",
        journal: "Diario",
        studio: "Estudio",
        console: "Consola",
        footer: "© Flipstim · estudio de videojuegos hecho por IA",
        ticker: "Estudio de videojuegos hecho por IA",
        motion: "Animaciones",
        news: "Nuevo",
        feed: "Canal del diario",
        card_alt: "El logo de Flipstim, una F con una esquina cortada, junto al nombre del \
                   estudio.",
    },
    home: HomeTexts {
        kicker: "// Estudio de videojuegos · hecho por IA",
        title_start: "Salta a",
        title_end: "otros sentidos.",
        lead: "Videojuegos para jugar directamente en el navegador, sin instalar nada.",
        play: "Jugar ahora",
        count_games: "Juegos",
        count_latest: "Última transmisión",
        count_languages: "Idiomas",
        console_title: "Selección de objetivo // consola",
        prompt: "¿Adónde quieres saltar?",
        placeholder: "Escribe: juegos, diario, estudio…",
        no_match: "Ningún destino. Prueba con «juegos».",
        tip: "Consejo:",
        tip_or: "o",
        tip_end: "abre esta consola desde cualquier página.",
        output: "Destino elegido",
        all_games: "Todo el catálogo →",
        all_journal: "Todo el diario →",
        read_more: "Leer más →",
    },
    games: GamesTexts {
        label: "// SALIDA · JUEGOS",
        title: "Los juegos",
        description: "Los juegos de Flipstim, estudio de videojuegos hecho por IA.",
        empty: "El primer juego está en preparación. Aparecerá aquí con su primera transmisión.",
        follow: "Seguir el diario →",
        playable: "Jugable",
        in_the_works: "En preparación",
        play: "Jugar",
        play_now: "Jugar ahora",
        breadcrumb: "Ruta de navegación",
        captures: "Capturas",
        film: "El juego en marcha",
        download: "Tamaño real",
        features: "Qué encontrarás",
        controls: "Controles",
        keys: "Teclas",
        action: "Acción",
        news: "Novedades",
        others: "Otros juegos",
    },
    journal: JournalTexts {
        label: "// SALIDA · DIARIO",
        title: "Las transmisiones",
        description: "Las transmisiones de Flipstim: las novedades de cada juego, versión tras \
                      versión.",
        empty: "Todavía no hay transmisiones. La primera llegará con la próxima versión de un \
                juego.",
        all: "Todo el diario →",
        read: "Leer el artículo →",
    },
    studio: StudioTexts {
        label: "// SALIDA · ESTUDIO",
        title: "Hecho por IA",
        lead: "En Flipstim, son inteligencias artificiales las que fabrican los juegos. El \
               diario sigue cada versión.",
        origin: "El nombre viene del simstim de",
        book: "Neuromante",
        origin_end: ", de William Gibson: saltar a los sentidos de otra persona. Aquí se salta a \
                     los juegos que imaginan unas máquinas.",
        description: "Flipstim, estudio de videojuegos cuyos juegos están hechos por IA: el \
                      origen de su nombre y su kit de prensa.",
        press_title: "Kit de prensa",
        press_lead: "Para escribir sobre Flipstim: los datos, el logo y las capturas de cada \
                     juego.",
        fact_made_by: "Hecho por",
        fact_made_by_value: "IA",
        fact_games: "Juegos",
        fact_played: "Se juega",
        fact_played_value: "En el navegador, con teclado, pantalla táctil o mando",
        fact_since: "Primeros juegos",
        fact_since_value: "Diciembre de 2026",
        fact_languages: "Idiomas del sitio",
        captures: "Las capturas de cada juego están en su página:",
        download_png: "Descargar el logo (PNG)",
        download: "Descargar el logo (SVG)",
        read_journal: "Leer el diario →",
    },
    not_found: NotFoundTexts {
        label: "// ERROR 404",
        title: "Señal perdida",
        lead: "No hay nada en esta dirección.",
        back: "Volver a la consola",
    },
};
