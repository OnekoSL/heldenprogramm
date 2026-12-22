// Freie Namensideen für die Biografie. Die Kennungen bestimmen nur die
// Vorauswahl im Generator, nie die Gültigkeit eines Namens oder einer Kultur.
type Form = "weiblich" | "maennlich";

export interface Namensstil {
  titel: string;
  kennungen: string[];
  weiblich: string;
  maennlich: string;
  zusatz: string | Record<Form, string>;
  verbinde?: (vorname: string, zusatz: string, form: Form) => string;
}

export const namensstile: Namensstil[] = [
  {
    titel: "Achaz",
    kennungen: [
      "archaische-achaz",
      "stammes-achaz",
      "echsensumpf-achaz",
      "regenwald-achaz",
    ],
    weiblich:
      "Isshira Sszala Chitli Yrsska Xilsha Zassh Ichtala Siirza Hsikka Tssila Chasri Yazsha",
    maennlich:
      "Chirrsk Sazrak Tzisk H'ssach Ozrik Ssilak Xirresh Tchazz Rassik Zisskr Achrak Yzchil",
    zusatz:
      "Schilfzahn Sonnenkamm Stillwasser Uferschatten Grünauge Schuppenglanz Flusskralle Moorläufer Nebelblick Steinrücken Schilfruf Schlammspur",
  },
  {
    titel: "Almada",
    kennungen: ["almada", "zahori"],
    weiblich:
      "Luciana Marisella Vedia Pilarona Celia Rondena Inesita Belisia Eliana Traviana Solina Amada",
    maennlich:
      "Raviano Alonzo Danilo Leandro Alvaro Fadrique Corvinio Lazaro Adario Lucan Hernaldo Tadeo",
    zusatz:
      "Montarés Valseda Almavero Serrano Cortada Vidales Salcedo Terrazza Robleda Ventano Miraflor Castares",
  },
  {
    titel: "Bornland",
    kennungen: ["bornland"],
    weiblich:
      "Aljewa Jadviga Danika Milena Irinjascha Nadjeska Alwina Belinka Katja Ilenka Marja Travinka",
    maennlich:
      "Jasko Olko Fjedor Iljan Wassilij Ludomir Alwin Kolja Laske Wenzlaus Jarek Brinjan",
    zusatz:
      "Frostweide Birkenstamm Drosselhof Jasskow Lindegard Walschin Grimsig Bärenfeld Kaltbach Sarnitz Kossow Firnholz",
  },
  {
    titel: "Elfen",
    kennungen: [
      "auelfische-sippe",
      "elfische-siedlung",
      "firnelfische-sippe",
      "steppenelfische-sippe",
      "waldelfische-sippe",
      "auelfen",
      "firnelfen",
      "waldelfen",
      "halbelfen",
    ],
    weiblich:
      "Aelira Feylin Sinaya Thaliel Isalva Lysari Elariel Maelinn Naivara Aliel Fianna Sylai",
    maennlich:
      "Alarion Leyrin Firiel Vaelian Nionel Elarin Tiondir Sayar Fialan Larion Ilvarion Rilion",
    zusatz:
      "Morgentau Windgesang Silberblatt Sternenpfad Schilftänzer Wellenklang Lichtspur Nachtwind Federfall Mondlicht Nebellied Sonnenfunke",
  },
  {
    titel: "Goblins",
    kennungen: ["goblinbande", "goblinstamm", "festumer-ghetto", "goblins"],
    weiblich:
      "Ruschka Glitza Burri Schirra Ugra Krikka Gulla Rakka Ziri Tuscha Kurrla Mikka",
    maennlich:
      "Gritsch Urluk Borko Runk Gratz Kurrik Turok Wuschko Drik Furruz Gromm Rakko",
    zusatz:
      "Rotschopf Wurzelzahn Knickohr Kesselklang Moosfell Funkenflug Krummfinger Rotpfote Schilfohr Nesselfuß Glutnase Borstenkamm",
  },
  {
    titel: "Horasreich",
    kennungen: ["horasreich"],
    weiblich:
      "Vionella Clarizia Fiorella Rahjandra Leonora Lucietta Silvana Estrella Valessia Bellina Cintia Felicita",
    maennlich:
      "Leomar Cosimo Valerio Darion Festo Aurelio Hesindian Jacopo Fiorenzo Silvan Lucian Tiziano",
    zusatz:
      "Corvelli Bellavino Fiorani Vespaldi Luriani Sorelli Vellaro Fontanella Vistari Montelli Salveri Lorenzini",
  },
  {
    titel: "Maraskan",
    kennungen: ["maraskan"],
    weiblich:
      "Rurinja Jidara Khesanya Lezidra Milhena Tazira Beljinde Dajina Yassira Harika Nardaya Zuljida",
    maennlich:
      "Rurijian Zaboron Tarlijin Dajin Yezir Kheslar Miljian Jandar Beljion Harijin Zardas Nardijian",
    zusatz:
      "Regenlied Zweiklang Jadewind Blattklinge Malachit Schwertlilie Seidenfalter Lichtspiel Kupferhand Morgenrot Sturmlied Perlmutt",
  },
  {
    titel: "Mittelreich",
    kennungen: [
      "mittellaendische-landbevoelkerung",
      "mittellaendische-staedte",
      "andergast-und-nostria",
      "amazonenburg",
      "svellttal-und-nordlande",
      "mittellaender",
    ],
    weiblich:
      "Adelinde Alwene Arwina Caya Elida Fenja Gerlind Hesindiane Ilva Irmel Jorinde Leudane Merle Perainja Selinde Traviane",
    maennlich:
      "Alrik Answin Berwin Corvin Darian Eberhelm Falk Gerion Hagen Haldan Jost Leomar Oswin Roderik Waldemar Wulfhelm",
    zusatz:
      "Falkenhain Gerber Eichhorn Steinacker Auenfeld Kupferbach Lindner Quellborn Tannengrund Weidenfels Wiesengrund Windisch Birkenau Finkenwerth Dornbusch Mühlenbeck",
  },
  {
    titel: "Nivesen",
    kennungen: ["nivesenstaemme", "nivesen"],
    weiblich:
      "Nijuuna Kaija Liska Ailja Seija Ylva Tuuli Jaani Kirja Maarit Liina Suuna",
    maennlich:
      "Nirka Joiku Lanko Kaarlo Tuuki Mikkju Vaiko Arvo Niiko Hanno Skaari Jukke",
    zusatz:
      "Schneespur Polarlicht Wolfsruf Nebelpfad Weißfell Rentierblick Nordlicht Eissee Abendstern Tauwind Reifgras Rotfuchs",
  },
  {
    titel: "Norbarden",
    kennungen: ["norbardensippe", "norbarden"],
    weiblich:
      "Danuscha Ljubinka Wolina Nadinka Mirjana Aljanka Somila Zorija Taissja Saljanka Ilenja Natascha",
    maennlich:
      "Bosko Isidor Janko Milosch Radosch Jermak Valjan Wito Borimir Aljoscha Jorik Salko",
    zusatz:
      "Kesselkin Drominski Balatschka Notjewa Sassarin Kolomir Woloschin Maljow Sorokin Wiesnik Kreschkin Selkow",
  },
  {
    titel: "Nordlande",
    kennungen: ["fjarninger", "gjalskerland", "trollzacken", "trollzacker"],
    weiblich:
      "Aska Hildra Enna Runa Skadi Hjelva Thora Brynda Gunnlind Livka Fjara Audra",
    maennlich:
      "Rask Hjalmar Grimdun Arkil Skjald Hrogar Gunnar Asgrim Fjordar Helgar Thorben Ulvar",
    zusatz:
      "Frosthand Wolfsblick Adlerflug Sturmruf Eisbrecher Bärenpranke Rabenschrei Schneefell Steinfaust Felsgrat Winterzahn Nordwind",
  },
  {
    titel: "Novadi",
    kennungen: ["novadi"],
    weiblich:
      "Alevya Fadime Nadiya Shalima Meriban Azila Nesra Zuleyka Hanim Elif Yasira Rafiya",
    maennlich:
      "Kadir Farsin Tarik Abdul Nadir Malik Rashad Selim Kasim Sahil Harun Zahir",
    zusatz: {
      weiblich:
        "Halima Sadiya Djamila Amina Rana Sahira Nedime Zaira Farah Latifa Jasmina Dunya",
      maennlich:
        "Farid Yussuf Kalil Omar Iskander Rafim Dschadir Amin Alim Basim Hakim Zayed",
    },
    verbinde: (name, elternteil, form) =>
      name + (form === "weiblich" ? " saba " : " ibn ") + elternteil,
  },
  {
    titel: "Orks",
    kennungen: ["orkland", "svellttal-besatzer", "yurach", "orks", "halborks"],
    weiblich:
      "Gharra Ushka Rhazga Kargra Shurka Murla Orga Rukha Azzra Gorrna Tschura Burrga",
    maennlich:
      "Arghuk Urrash Tairuk Korrach Zharrok Morruk Gharrak Ugrash Thrakk Kurgan Orraz Brukhar",
    zusatz:
      "Rußpelz Felszahn Nachtklinge Knochenhand Speerspitze Rotauge Schwarzdorn Eisenpranke Aschenfell Steppenwolf Splitterzahn Blutmond",
  },
  {
    titel: "Südaventurien",
    kennungen: ["suedaventurien", "bukanier"],
    weiblich:
      "Florencia Elaria Chayana Zulana Perla Isadora Lorena Neyra Savina Paloma Cataleya Alena",
    maennlich:
      "Boronio Ramon Eslamio Savio Iago Nerio Malvolio Zeno Patricio Delio Cassio Tero",
    zusatz:
      "Varano Aguila Sandoval Costera Morisco Valera Zorilla Portales Ferrano Salgado Candelas Sombra",
  },
  {
    titel: "Thorwal",
    kennungen: ["thorwal", "thorwaler"],
    weiblich:
      "Asleya Brynja Eilif Fenna Haldra Isgera Jorunn Liv Marada Ragna Sigrun Thurid Ylva Yrsa",
    maennlich:
      "Ari Beorn Eilert Finn Gardar Hjaldar Ingvar Jostein Leif Njal Ragnar Skorri Torben Ulf",
    zusatz:
      "Alriks Asgrims Eiriks Fjaruns Garhelts Hjalmars Jarls Leifurs Olafs Ragnvalds Tryggves Torvalds",
    verbinde: (name, stamm, form) =>
      name + " " + stamm + (form === "weiblich" ? "dottir" : "son"),
  },
  {
    titel: "Tulamidenlande",
    kennungen: [
      "aranien",
      "ferkina",
      "mhanadistan",
      "tulamidische-stadtstaaten",
      "tulamiden",
    ],
    weiblich:
      "Aylina Djamila Farah Jasmina Layla Maryam Nabila Parissa Rashida Sahira Shirin Zahrina",
    maennlich:
      "Aziz Dschafar Farid Hakim Iskander Karim Mehdi Nasir Omar Rafiq Samir Zaid",
    zusatz:
      "al-Karim al-Qamar el-Sahib al-Bahir al-Safir al-Mazir el-Hazar al-Halil al-Rasim al-Kabir el-Nadir al-Yamin",
  },
  {
    titel: "Waldmenschen und Utulus",
    kennungen: [
      "darna",
      "dschungelstaemme",
      "miniwatu",
      "nuanaa-lie",
      "tocamuyac-kultur",
      "verlorene-staemme",
      "waldinsel-utulus",
      "waldmenschen",
      "utulus",
    ],
    weiblich:
      "Anahi Yara Kairi Numa Taina Amaya Tika Naru Mairi Iriwa Naya Kiara",
    maennlich:
      "Araku Tahu Juma Tiago Yuko Kuari Naki Tairu Amaru Kanoa Haru Akiro",
    zusatz:
      "Sonnenfeder Regenruf Flussstein Wolkensprung Palmblatt Riffwind Jaguarauge Morgennebel Feuerblüte Meeresleuchten Sternenblick Kolibriflug",
  },
  {
    titel: "Zwerge",
    kennungen: [
      "ambosszwerg-kultur",
      "brillantzwerg-kultur",
      "brobim",
      "erzzwerg-kultur",
      "huegelzwerg-kultur",
      "erzzwerge",
      "huegelzwerge",
    ],
    weiblich:
      "Angra Bolina Dorna Finja Grolma Hagrina Ingra Jora Kordra Orna Rogara Xandra",
    maennlich:
      "Arbosch Balgrim Dorgin Fuldor Grombol Harbosch Ingar Kordox Morlin Orgrim Rombur Xorlin",
    zusatz: {
      weiblich:
        "Borlinde Angrima Dorgrina Elda Farlina Ingrimma Jorinde Korgrima Robina Tordra Ugrina Xorgrima",
      maennlich:
        "Angor Barosch Dromir Forgrimm Gorbax Halmar Ingerix Korgrimm Murgol Orbosch Rogrim Thorgrin",
    },
    verbinde: (name, elternteil, form) =>
      name +
      (form === "weiblich" ? " Tochter der " : " Sohn des ") +
      elternteil,
  },
  {
    titel: "Zyklopeninseln",
    kennungen: ["zyklopeninseln"],
    weiblich:
      "Arianthe Callista Dione Elaria Heliane Ianthe Kleona Melite Philora Rhea Thalia Xanthe",
    maennlich:
      "Alkion Berytos Dorian Erykos Heliandros Kalion Leandros Nikandros Phileon Syron Thalion Xenios",
    zusatz:
      "Kallides Melianos Asterion Delphos Therion Helikon Lyrakis Nereides Kalydon Phokas Asteris Perion",
  },
];
