//! Safe mode, for children: swearing in the lyrics masked ("f***"). Pure.

/// Roots that are swearing wherever they are in a word ("motherfucker",
/// "bullshit", "bitches").
const ROOTS: &[&str] = &[
    "fuck", "shit", "bitch", "cunt", "nigg",
    // The ways lyrics sites spell them to get past filters.
    "fuk", "fck", "phuck", "biatch", "biotch", "beyotch", "shyt",
    // Korean roots, swearing in any word they are part of ("씨발놈").
    "씨발", "씨팔", "개새끼", "병신", "지랄", "좆",
    // Polish roots, which take many endings ("kurwa", "skurwysyn",
    // "spierdalaj", "zajebisty").
    "kurw", "chuj", "pierdol", "pierdal", "jeba", "jebi",
    // Turkish roots ("siktirgit", "orospuçocuğu").
    "siktir", "orospu",
    // Hindi and Urdu, as lyrics write them in Latin letters ("chutiyapa",
    // "madarchod", "bhosdike").
    "chutiy", "chootiy", "madarchod", "maderchod", "behenchod", "bhenchod", "bhosd",
    // Russian roots, with their many endings ("нахуй", "пиздец", "ёбаный",
    // "блядь").
    "хуй", "хуе", "хуё", "хуя", "пизд", "ебан", "ебат", "ебал", "ёба", "ёбн", "бляд", "блят", "мудак", "мудил",
    "залуп", "пидор", "пидар",
    // Ukrainian, where it is spelled its own way ("їбати", "йобаний",
    // "піздець", "курва").
    "єба", "їба", "йоба", "йобн", "пізд", "підор", "підар", "курв",
    // Serbian in its own letters, with the "ј" Russian does not have
    // ("јебем", "јеботе").
    "јеб",
    // Greek, without its accents ("γαμώτο", "γαμήσου", "γαμιέσαι",
    // "γαμημένο"); not "γαμ" alone, which is a wedding ("γάμος").
    "γαμω", "γαμησ", "γαμιε", "γαμημεν", "γαμηθ",
];

/// Words that are swearing only as themselves (so "class", "Dickens",
/// "cocktail" and "shoes" are left alone).
const WORDS: &[&str] = &[
    "ass", "asses", "asshole", "assholes", "dick", "dicks", "dickhead", "pussy", "pussies", "cock", "cocks", "whore",
    "whores", "slut", "sluts", "hoe", "hoes", "bastard", "bastards", "fag", "fags", "faggot", "faggots", "tits",
    "titties", "twat", "wank", "wanker", "prick", "jizz", "cum",
    // Slurs.
    "retard", "retards", "retarded", "spic", "spics", "chink", "chinks", "kike", "kikes", "wetback", "wetbacks",
    "tranny", "trannies", "dyke", "dykes", "coon", "coons",
    // Swearing said in letters.
    "wtf", "stfu", "mf", "mfs", "mfer", "mfers", "lmfao",
    // Spanish, with and without its accents.
    "mierda", "puta", "putas", "puto", "putos", "pendejo", "pendejos", "pendeja", "pendejas", "cabrón",
    "cabron", "cabrones", "coño", "joder", "jodido", "jodida", "chingar", "chingada", "chingado", "verga",
    "culero", "pinche", "perra", "perras", "zorra", "zorras", "maricón", "maricon",
    // Portuguese.
    "porra", "caralho", "foda", "foder", "fodido", "fodida", "merda", "buceta", "viado", "viados",
    "arrombado", "arrombada",
    // French.
    "merde", "putain", "putains", "connard", "connards", "connasse", "salope", "salopes", "enculé", "encule",
    "enculés", "nique", "niquer", "pute", "putes", "pétasse", "petasse", "bâtard", "batard",
    // German.
    "scheiße", "scheisse", "scheiß", "scheiss", "arschloch", "arschlöcher", "fotze", "wichser", "ficken",
    "fick", "fickt", "hure", "huren", "hurensohn", "schlampe",
    // Italian.
    "cazzo", "cazzi", "stronzo", "stronza", "stronzi", "vaffanculo", "fanculo", "puttana", "puttane",
    "minchia", "coglione", "coglioni", "bastardo", "bastardi",
    // Korean.
    "시발", "존나", "졸라",
    // Dutch.
    "kut", "klootzak", "klootzakken", "lul", "hoer", "hoeren", "teef", "neuken", "neukt", "neuk", "mongool",
    "mongolen", "flikker", "flikkers", "kutwijf", "kankerlijer",
    // Polish.
    "pizda", "pizdy", "dziwka", "dziwki", "cipa", "pedał", "pedały",
    // Turkish.
    "sikerim", "sikeyim", "sikik", "piç", "piçler", "yarrak", "yarak", "göt", "götveren", "amk", "pezevenk",
    "kahpe", "ibne", "ibneler",
    // Russian.
    "бля", "сука", "суки", "суку", "сучка", "сучара", "шлюха", "шлюхи", "гандон", "гондон", "долбоёб",
    "долбоеб",
    // Swedish.
    "jävla", "jävlar", "jävligt", "jävel", "fitta", "fittan", "fittor", "kuk", "kuken", "kukar", "knulla",
    "knullar", "knullade", "horunge", "rövhål", "subba",
    // Norwegian and Danish.
    "faen", "faens", "jævla", "jævlig", "jævel", "jævler", "fitte", "pikk", "pik", "pikken",
    "knulle", "kneppe", "røvhul", "rasshøl", "luder", "ludder",
    // Hindi and Urdu, in Latin letters.
    "gaand", "gandu", "harami", "haramkhor", "haraamkhor", "lavde", "lawde", "jhaat", "jhaatu",
    // Tagalog.
    "putangina", "putanginamo", "putang", "tangina", "tanginamo", "tangna", "gago", "gagong", "ulol", "pakyu",
    "pakshet", "kantot", "kupal", "punyeta", "hindot", "tarantado",
    // Indonesian and Malay.
    "bangsat", "bajingan", "kontol", "memek", "ngentot", "entot", "jancok", "jancuk", "pantek", "pukimak",
    "puki", "lancau", "sundal", "pelacur",
    // Czech and Slovak.
    "kurva", "kurvo", "kurvy", "kurvě", "kurevsky", "kurevský", "kurevsko", "hovno", "hovna", "prdel",
    "prdele", "zmrd", "zmrde", "zmrdi", "čurák", "čuráku", "curak", "kokot", "kokote", "kokoti", "kokotina",
    "píča", "piča", "píčo", "pičo", "sračka", "sráč", "jebem",
    // Romanian.
    "căcat", "cacat", "muie", "muist", "futu", "futui", "futut", "fututi", "pulă", "pulii", "pizdă", "curvă",
    "curvelor", "târfă", "tarfa", "târfe", "tarfe", "bulangiu", "poponar", "labagiu",
    // Hungarian.
    "geci", "gecis", "fasz", "faszom", "faszfej", "faszt", "faszság", "faszsag", "bazmeg", "baszd", "baszdmeg",
    "baszott", "baszni", "baszok", "kibaszott", "kibaszni", "picsa", "picsába", "picsaba", "szar", "szaros",
    "szarság", "szarsag", "segg", "seggfej", "buzi", "buzik", "köcsög", "kocsog", "ribanc", "ribancok", "kurvaanyád",
    "kurvaanyad", "kurvára", "kurvara",
    // Finnish.
    "vittu", "vitun", "vittuun", "vitut", "vituttaa", "vitutus", "vittumainen", "perkele", "perkeleen", "saatana",
    "saatanan", "paska", "paskaa", "paskat", "paskan", "paskiainen", "kusipää", "kusipaa", "huora", "huorat",
    "huoran", "mulkku", "mulkut", "kyrpä", "kyrpa", "runkkari", "jumalauta",
    // Greek.
    "μαλακα", "μαλακας", "μαλακες", "μαλακια", "μαλακιες", "μαλακισμενε", "μαλακισμενος", "πουτανα", "πουτανες",
    "πουτανας", "σκατα", "σκατο", "πουστη", "πουστης", "πουστηδες", "μουνι", "μουνια", "αρχιδι", "αρχιδια",
    "καριολη", "καριολης", "καριολα", "κωλος", "κωλο", "malakas", "malakes", "gamoto", "gamw", "gamiese", "gamisou",
    "poutana", "poutanes", "skata", "pousti", "poustis", "mouni", "arxidia", "kariolis", "kariola",
    // Ukrainian.
    "гівно", "гівна", "гівні", "дупа", "дупу", "дупи", "срака", "сраку", "сраки",
    // Vietnamese.
    "địt", "đụ", "đéo", "đĩ", "cặc", "lồn", "đm", "đmm", "đcm", "vcl", "vkl", "dkm", "clgt",
    // Croatian, Serbian and Bosnian.
    "jebo", "jebote", "jebeno", "jebena", "pička", "picka", "pičke", "picke", "pičku", "picku", "kurac", "kurca",
    "kurcu", "kurčina", "kurcina", "govno", "govna", "sranje", "sranja", "peder", "pederu", "pederi", "šupak",
    "supak", "drkadžija", "drkadzija", "kurvin", "пичка", "пичку", "курац", "курца", "говно", "срање", "педер",
    "шупак",
    // Bulgarian.
    "путка", "путки", "путката", "майната", "шибан", "шибана", "шибано", "шибаняк", "шибай", "копеле", "копелета",
    "лайно", "лайна", "гъз", "гъза", "педераст", "еба", "ебе", "ебеш",
];

/// Signs and digits that stand in for letters to get past filters ("sh!t",
/// "a$$", "b1tch"), and the letters they stand for.
const STAND_INS: &[(char, char)] =
    &[('!', 'i'), ('@', 'a'), ('$', 's'), ('0', 'o'), ('1', 'i'), ('3', 'e'), ('4', 'a'), ('5', 's'), ('7', 't')];

/// The signs that join a word when they follow a letter ("sh!t", "a$$") or
/// come before one ("$hit", "@ss").
fn joins_word(c: char) -> bool {
    matches!(c, '!' | '@' | '$')
}

/// An accent or other mark written apart from its letter ("o" and "◌́" for
/// "ó"), as some lyrics keep them: part of the word it is in.
fn is_mark(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}' | '\u{FE20}'..='\u{FE2F}')
}

fn stands_for(c: char) -> Option<char> {
    STAND_INS.iter().find(|(sign, _)| *sign == c).map(|(_, letter)| *letter)
}

/// A Greek vowel without its accent: lyrics in capitals leave them off
/// ("ΜΑΛΑΚΑ" for "μαλάκα").
fn greek_unaccented(c: char) -> char {
    match c {
        'ά' => 'α',
        'έ' => 'ε',
        'ή' => 'η',
        'ί' | 'ϊ' | 'ΐ' => 'ι',
        'ό' => 'ο',
        'ύ' | 'ϋ' | 'ΰ' => 'υ',
        'ώ' => 'ω',
        _ => c,
    }
}

/// `word` in lower case and letters only; with `read_signs`, the signs and
/// digits that stand in for letters read as those letters.
fn plain(word: &str, read_signs: bool) -> String {
    let mut plain: String = word
        .chars()
        .filter_map(|c| match (read_signs, stands_for(c)) {
            (true, Some(letter)) => Some(letter),
            _ => c.is_alphanumeric().then_some(c),
        })
        .flat_map(char::to_lowercase)
        .map(greek_unaccented)
        .collect();
    // A capital "Σ" ending a word is a final "ς" in lower case.
    if plain.ends_with('σ') {
        plain.pop();
        plain.push('ς');
    }
    plain
}

fn swearing_plain(plain: &str) -> bool {
    !plain.is_empty() && (ROOTS.iter().any(|root| plain.contains(root)) || WORDS.contains(&plain))
}

/// Whether `word` (letters, perhaps with apostrophes) is swearing.
pub fn is_swearing(word: &str) -> bool {
    swearing_plain(&plain(word, false)) || swearing_plain(&plain(word, true))
}

/// `text` with every swear word masked: its first letter kept and its other
/// letters made stars ("f***in'"). Everything else is left as it was.
pub fn masked(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        // An apostrophe is part of a word when a letter is on its either side
        // ("don't") or it ends one ("fuckin'").
        // A sign joins one after a letter ("sh!t"), or starts one before a
        // letter ("$hit", "@ss").
        let in_word = c.is_alphanumeric()
            || ((matches!(c, '\'' | '\u{2019}') || is_mark(c)) && !word.is_empty())
            || (joins_word(c) && (!word.is_empty() || chars.peek().is_some_and(|next| next.is_alphabetic())));
        if in_word {
            word.push(c);
            if chars.peek().is_some() {
                continue;
            }
        }
        flush(&mut out, &mut word);
        if !in_word {
            out.push(c);
        }
    }
    flush(&mut out, &mut word);
    out
}

fn flush(out: &mut String, word: &mut String) {
    if word.is_empty() {
        return;
    }
    // Swearing as its letters ("shit!"): the letters are masked and the signs
    // kept. Swearing only with its signs read as letters ("sh!t", "a$$"): the
    // signs are masked too.
    let signs_too = !swearing_plain(&plain(word, false));
    if is_swearing(word) {
        let mut letters = 0;
        for c in word.chars() {
            if c.is_alphanumeric() || (signs_too && joins_word(c)) {
                letters += 1;
                out.push(if letters == 1 { c } else { '*' });
            } else if is_mark(c) {
                // A mark stays on the first letter, and goes with the others.
                if letters == 1 {
                    out.push(c);
                }
            } else {
                out.push(c);
            }
        }
    } else {
        out.push_str(word);
    }
    word.clear();
}
