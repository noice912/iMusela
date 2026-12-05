//! Safe mode, for children: swearing in the lyrics masked ("f***"). Pure.

/// Roots that are swearing wherever they are in a word ("motherfucker",
/// "bullshit", "bitches").
const ROOTS: &[&str] = &[
    "fuck", "shit", "bitch", "cunt", "nigg",
    // The ways lyrics sites spell them to get past filters.
    "fuk", "fck", "phuck", "biatch", "biotch", "beyotch", "shyt",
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
];

/// Whether `word` (letters, perhaps with apostrophes) is swearing.
pub fn is_swearing(word: &str) -> bool {
    let plain: String = word.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
    !plain.is_empty() && (ROOTS.iter().any(|root| plain.contains(root)) || WORDS.contains(&plain.as_str()))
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
        let in_word = c.is_alphanumeric()
            || (matches!(c, '\'' | '\u{2019}') && !word.is_empty());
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
    if is_swearing(word) {
        let mut letters = 0;
        for c in word.chars() {
            if c.is_alphanumeric() {
                letters += 1;
                out.push(if letters == 1 { c } else { '*' });
            } else {
                out.push(c);
            }
        }
    } else {
        out.push_str(word);
    }
    word.clear();
}
