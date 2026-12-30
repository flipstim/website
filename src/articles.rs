// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The long posts of the journal, each one with its own page: how a game was made. A release gets
//! one line in the journal; an article tells a story, and only states what the history of the game
//! shows.
use crate::i18n::Tr;

/// A post with its own page.
pub(crate) struct Article {
    /// The address of its page in each language, under the journal.
    pub(crate) path: Tr,
    /// Its sections, in order. The first one, without a title, opens the article.
    pub(crate) sections: &'static [Section],
}

/// A section of an article.
pub(crate) struct Section {
    pub(crate) title: Option<Tr>,
    pub(crate) paragraphs: &'static [Tr],
    /// The capture shown under the paragraphs, by its name: one of those of the game of the post.
    pub(crate) capture: Option<&'static str>,
}

/// How Last Cabin was made, from the history of its repository.
pub(crate) const LAST_CABIN: Article = Article {
    path: Tr {
        en: "/journal/how-last-cabin-was-made",
        fr: "/fr/journal/comment-last-cabin-a-ete-fait",
        es: "/es/diario/como-se-hizo-last-cabin",
        eu: "/eu/egunkaria/nola-egin-zen-last-cabin",
    },
    sections: &[
        Section {
            title: None,
            paragraphs: &[
                Tr {
                    en: "Last Cabin fits in one sentence: there is one seat left in the last \
                         cabin, and your rival wants it too. The first playable version came \
                         on the morning of 24 December 2026. It was called “Dernière benne” \
                         and had a single piste.",
                    fr: "Last Cabin tient en une phrase : il reste une place dans la dernière \
                         cabine, et votre rival la veut aussi. La première version jouable \
                         est arrivée le 24 décembre 2026 au matin. Elle s'appelait « Dernière \
                         benne » et n'avait qu'une piste.",
                    es: "Last Cabin cabe en una frase: queda una plaza en la última cabina, y \
                         tu rival también la quiere. La primera versión jugable llegó la \
                         mañana del 24 de diciembre de 2026. Se llamaba «Dernière benne» y \
                         tenía una sola pista.",
                    eu: "Last Cabin esaldi batean sartzen da: leku bakarra geratzen da azken \
                         kabinan, eta zure aurkariak ere nahi du. Lehen bertsio jokagarria \
                         2026ko abenduaren 24ko goizean iritsi zen. «Dernière benne» zuen \
                         izena, eta pista bakarra zeukan.",
                },
                Tr {
                    en: "By the evening of the 27th, it had a new name, famous runs of the \
                         Alps and the Pyrenees, and four languages. Here is what happened in \
                         between.",
                    fr: "Le 27 au soir, le jeu avait un nouveau nom, des pistes célèbres des \
                         Alpes et des Pyrénées, et quatre langues. Voici ce qui s'est passé \
                         entre les deux.",
                    es: "La tarde del 27, el juego tenía un nombre nuevo, pistas famosas de \
                         los Alpes y los Pirineos, y cuatro idiomas. Esto es lo que pasó \
                         entre medias.",
                    eu: "27ko arratserako, jokoak izen berria, Alpeetako eta Pirinioetako \
                         pista ospetsuak eta lau hizkuntza zituen. Hona hemen tartean gertatu \
                         zena.",
                },
            ],
            capture: None,
        },
        Section {
            title: Some(Tr {
                en: "Who does what",
                fr: "Qui fait quoi",
                es: "Quién hace qué",
                eu: "Nork egiten du zer",
            }),
            paragraphs: &[
                Tr {
                    en: "Artificial intelligences write the game: the code, the scenery, the \
                         sounds, the texts. A person sets the direction, tries the result, \
                         keeps it or sends it back. The gondola of the logo is one of those \
                         choices.",
                    fr: "Des intelligences artificielles écrivent le jeu : le code, les \
                         décors, les sons, les textes. Une personne donne la direction, \
                         essaie, garde ou renvoie. La cabine du logo est un de ces choix.",
                    es: "Unas inteligencias artificiales escriben el juego: el código, los \
                         decorados, los sonidos, los textos. Una persona marca la dirección, \
                         prueba el resultado, lo acepta o lo devuelve. La cabina del logo es \
                         una de esas decisiones.",
                    eu: "Adimen artifizialek idazten dute jokoa: kodea, paisaiak, soinuak, \
                         testuak. Pertsona batek ematen du norabidea, emaitza probatzen du, \
                         eta onartu edo itzuli egiten du. Logoko kabina erabaki horietako bat \
                         da.",
                },
                Tr {
                    en: "Not everything starts from nothing. The characters, the firs and the \
                         rocks come from free libraries and were reworked for the game: new \
                         clothes, helmets, gear. The slow-motion replay at the finish takes \
                         its idea from Downhill, another free game.",
                    fr: "Tout ne part pas de rien. Les personnages, les sapins et les rochers \
                         viennent de bibliothèques libres et ont été retravaillés pour le jeu \
                         : tenues, casques, matériel. Le ralenti de l'arrivée reprend une \
                         idée de Downhill, un autre jeu libre.",
                    es: "No todo parte de cero. Los personajes, los abetos y las rocas vienen \
                         de bibliotecas libres y se han retocado para el juego: ropa, cascos, \
                         material. La repetición a cámara lenta de la llegada toma su idea de \
                         Downhill, otro juego libre.",
                    eu: "Dena ez da ezerezetik abiatzen. Pertsonaiak, izeiak eta arrokak \
                         liburutegi libreetatik datoz, eta jokorako moldatu dira: arropa, \
                         kaskoak, materiala. Helmugako kamera geldoko errepikapenak Downhill \
                         beste joko libre batetik hartu du ideia.",
                },
            ],
            capture: None,
        },
        Section {
            title: Some(Tr {
                en: "Real mountains",
                fr: "De vraies montagnes",
                es: "Montañas de verdad",
                eu: "Benetako mendiak",
            }),
            paragraphs: &[
                Tr {
                    en: "The first pistes were made up. On 25 December, real ones joined \
                         them: Face de Bellevarde, the Grand Couloir, l'Àliga. Their line \
                         follows the one OpenStreetMap contributors drew.",
                    fr: "Les premières pistes étaient inventées. Le 25 décembre, de vraies \
                         les rejoignent : la Face de Bellevarde, le Grand Couloir, l'Àliga. \
                         Leur tracé suit celui qu'ont dessiné les contributeurs \
                         d'OpenStreetMap.",
                    es: "Las primeras pistas eran inventadas. El 25 de diciembre se les unen \
                         otras de verdad: la Face de Bellevarde, el Grand Couloir, l'Àliga. \
                         Su trazado sigue el que dibujaron los colaboradores de \
                         OpenStreetMap.",
                    eu: "Lehen pistak asmatuak ziren. Abenduaren 25ean, benetakoak batu \
                         zitzaizkien: Face de Bellevarde, Grand Couloir, l'Àliga. \
                         OpenStreetMapeko laguntzaileek marraztutako ibilbideari jarraitzen \
                         diote.",
                },
                Tr {
                    en: "But the slopes still sat on made-up mountains. The next day, open \
                         terrain data replaced them. In France, the trees come from the \
                         aerial laser survey of the national mapping agency: a fir of the \
                         game stands where a tree was measured. Thirteen runs now have their \
                         real relief, their forests and their lifts.",
                    fr: "Mais les pistes reposaient encore sur des montagnes inventées. Dès \
                         le lendemain, des données ouvertes de relief les remplacent. En \
                         France, les arbres viennent du relevé laser aérien de l'IGN : un \
                         sapin du jeu se dresse là où un arbre a été mesuré. Treize descentes \
                         ont aujourd'hui leur vrai relief, leurs forêts et leurs remontées.",
                    es: "Pero las pistas seguían sobre montañas inventadas. Al día siguiente, \
                         datos abiertos de relieve las sustituyen. En Francia, los árboles \
                         vienen del levantamiento láser aéreo del instituto geográfico \
                         nacional: un abeto del juego se alza donde se midió un árbol. Trece \
                         descensos tienen hoy su relieve real, sus bosques y sus remontes.",
                    eu: "Baina pistak asmatutako mendien gainean zeuden oraindik. \
                         Biharamunean, erliebe-datu irekiek ordezkatu zituzten. Frantzian, \
                         zuhaitzak institutu geografiko nazionalaren aireko laser-neurketatik \
                         datoz: jokoko izei bat zuhaitz bat neurtu zen lekuan dago. Hamahiru \
                         jaitsierak dute gaur beren benetako erliebea, beren basoak eta beren \
                         igogailuak.",
                },
            ],
            capture: Some("last-cabin-aliga"),
        },
        Section {
            title: Some(Tr {
                en: "Snow that changes",
                fr: "Une neige qui change",
                es: "Una nieve que cambia",
                eu: "Aldatzen den elurra",
            }),
            paragraphs: &[Tr {
                en: "At first, a run had one weather and played the same every time. It now \
                     has four: hard snow in the morning, soft in the evening, fresh under the \
                     flakes, refrozen at night. Each one changes the glide, the grip and the \
                     balance. Your rival is no exception: they glide on the same snow, by the \
                     same rules as you.",
                fr: "Au début, une piste n'avait qu'un temps et se jouait toujours pareil. \
                     Elle en a maintenant quatre : neige dure le matin, molle le soir, \
                     fraîche sous les flocons, regelée la nuit. Chacune change la glisse, \
                     l'accroche et l'équilibre. Le rival n'y échappe pas : il glisse sur la \
                     même neige, avec les mêmes règles que vous.",
                es: "Al principio, una pista tenía un solo tiempo y se jugaba siempre igual. \
                     Ahora tiene cuatro: nieve dura por la mañana, blanda por la tarde, \
                     fresca bajo los copos, rehelada por la noche. Cada una cambia el \
                     deslizamiento, el agarre y el equilibrio. Tu rival no se libra: se \
                     desliza sobre la misma nieve, con las mismas reglas que tú.",
                eu: "Hasieran, pista batek eguraldi bakarra zuen, eta beti berdin jokatzen \
                     zen. Orain lau ditu: elur gogorra goizean, biguna arratsean, freskoa \
                     malutapean, berriz izoztua gauez. Bakoitzak irristatzea, heldulekua eta \
                     oreka aldatzen ditu. Aurkaria ere ez da libratzen: elur beraren gainean \
                     dabil, zure arau berekin.",
            }],
            capture: Some("last-cabin-night"),
        },
        Section {
            title: Some(Tr {
                en: "A robot goes down first",
                fr: "Un robot descend avant vous",
                es: "Un robot baja antes que tú",
                eu: "Robot bat zure aurretik jaisten da",
            }),
            paragraphs: &[Tr {
                en: "Nobody can ski every run again after every change. So a robot does it: \
                     it plays the real game, down each run, and reports a finish that does \
                     not work or a skier who is stuck. It also skis in three styles, from \
                     reckless to careful. Its times and its falls helped set those of the \
                     medals.",
                fr: "Personne ne peut redescendre toutes les pistes après chaque \
                     modification. Un robot s'en charge : il joue au vrai jeu, piste après \
                     piste, et signale une arrivée qui ne marche pas ou un skieur coincé. Il \
                     skie aussi de trois façons, de téméraire à prudente. Ses temps et ses \
                     chutes ont aidé à régler ceux des médailles.",
                es: "Nadie puede volver a bajar todas las pistas después de cada cambio. Lo \
                     hace un robot: juega al juego de verdad, pista tras pista, y avisa de \
                     una llegada que no funciona o de un esquiador atascado. También esquía \
                     de tres maneras, de temeraria a prudente. Sus tiempos y sus caídas \
                     ayudaron a ajustar los de las medallas.",
                eu: "Inork ezin ditu pista guztiak berriro jaitsi aldaketa bakoitzaren \
                     ondoren. Robot batek egiten du: benetako jokoan jokatzen du, pistaz \
                     pista, eta funtzionatzen ez duen helmuga bat edo harrapatuta geratu den \
                     eskiatzaile bat salatzen du. Hiru eratara ere eskiatzen du, ausartegitik \
                     zuhurrera. Haren denborek eta erorikoek dominenak doitzen lagundu zuten.",
            }],
            capture: None,
        },
        Section {
            title: Some(Tr {
                en: "What had to be done again",
                fr: "Ce qu'il a fallu refaire",
                es: "Lo que hubo que rehacer",
                eu: "Berriro egin behar izan zena",
            }),
            paragraphs: &[
                Tr {
                    en: "Little was right the first time. Up close, the scenery looked fake: \
                         rock too pale, spruces too squat, ski tracks across the cliffs. All \
                         of it was done again on 27 December.",
                    fr: "Peu de choses sont venues justes du premier coup. De près, le décor \
                         sonnait faux : une roche trop claire, des épicéas trop trapus, des \
                         traces de ski en pleine falaise. Tout a été repris le 27 décembre.",
                    es: "Pocas cosas salieron bien a la primera. De cerca, el decorado \
                         parecía falso: roca demasiado clara, píceas demasiado achaparradas, \
                         huellas de esquí en plena pared. Todo se rehízo el 27 de diciembre.",
                    eu: "Gauza gutxi atera ziren ondo lehen aldian. Gertutik, paisaiak \
                         faltsua zirudien: arroka argiegia, izei potoloegiak, eski-arrastoak \
                         amildegian. Dena berriro egin zen abenduaren 27an.",
                },
                Tr {
                    en: "The game had another flaw: you could go down any run flat out, in a \
                         tuck, without ever thinking about it. The extreme runs were born \
                         that day. In the narrow Couloir, between two walls of rock, whoever \
                         does not brake falls.",
                    fr: "Le jeu avait un autre défaut : on pouvait dévaler n'importe quelle \
                         piste à fond, en schuss, sans jamais réfléchir. Les pistes extrêmes \
                         sont nées ce jour-là. Dans l'étroit Couloir, entre deux parois, qui \
                         ne freine pas tombe.",
                    es: "El juego tenía otro defecto: se podía bajar cualquier pista a tope, \
                         en schuss, sin pensar nunca. Las pistas extremas nacieron ese día. \
                         En el estrecho Couloir, entre dos paredes de roca, quien no frena se \
                         cae.",
                    eu: "Jokoak beste akats bat zuen: edozein pista abiadura bizian jaits \
                         zitekeen, schuss jarreran, inoiz pentsatu gabe. Muturreko pistak \
                         egun hartan sortu ziren. Couloir estuan, bi arroka-hormaren artean, \
                         balaztatzen ez duena erori egiten da.",
                },
                Tr {
                    en: "The story goes on: the journal tells each new version, and the last \
                         cabin still has one seat left.",
                    fr: "L'histoire continue : le journal raconte chaque nouvelle version, et \
                         il reste toujours une place dans la dernière cabine.",
                    es: "La historia sigue: el diario cuenta cada nueva versión, y en la \
                         última cabina todavía queda una plaza.",
                    eu: "Istorioak aurrera jarraitzen du: egunkariak bertsio berri bakoitza \
                         kontatzen du, eta azken kabinan leku bat geratzen da oraindik.",
                },
            ],
            capture: Some("last-cabin-couloir"),
        },
    ],
};
