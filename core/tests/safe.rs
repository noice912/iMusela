use app_core::safe::{is_swearing, masked};

#[test]
fn swear_words_are_masked_keeping_their_first_letter() {
    assert_eq!(masked("What the fuck"), "What the f***");
    assert_eq!(masked("Fuckin' right, bitches!"), "F*****' right, b******!");
    assert_eq!(masked("this bullshit, motherfucker"), "this b*******, m***********");
    assert_eq!(masked("Shit"), "S***");
}

#[test]
fn everything_else_is_left_as_it_was() {
    let clean = "Class is in session, don't pass the cocktail (Dickens' shoes) — 100%";
    assert_eq!(masked(clean), clean);
    assert_eq!(masked(""), "");
    assert_eq!(masked("  spaced   out  "), "  spaced   out  ");
}

#[test]
fn whole_word_swearing_is_only_the_word_itself() {
    assert!(is_swearing("ass"));
    assert!(is_swearing("Hoes"));
    assert!(!is_swearing("assume"));
    assert!(!is_swearing("cocktail"));
    assert!(!is_swearing("shoes"));
    assert!(!is_swearing(""));
}

#[test]
fn curly_apostrophes_and_other_scripts_are_kept() {
    assert_eq!(masked("fuckin\u{2019} niña"), "f*****\u{2019} niña");
    assert_eq!(masked("a\u{2019}"), "a\u{2019}");
}

#[test]
fn the_spellings_that_get_past_filters_are_masked_too() {
    assert_eq!(masked("fukin' biatch"), "f****' b*****");
    assert_eq!(masked("Shyt, fck, phuckin"), "S***, f**, p******");
    // Words that only look like them are left alone.
    assert_eq!(masked("fuchsia, fun, fake"), "fuchsia, fun, fake");
}

#[test]
fn slurs_and_swearing_in_letters_are_masked() {
    assert_eq!(masked("you retarded mf"), "you r******* m*");
    assert_eq!(masked("WTF, stfu"), "W**, s***");
    assert_eq!(masked("Tranny, dykes"), "T*****, d****");
    // Words that only start like them are left alone.
    assert_eq!(masked("raccoon cocoon spicy chinking retardant"), "raccoon cocoon spicy chinking retardant");
}

#[test]
fn signs_and_digits_standing_in_for_letters_are_masked() {
    assert_eq!(masked("sh!t, a$$ and b1tch"), "s***, a** and b****");
    assert_eq!(masked("Sh1t!"), "S****");
    // Signs after a word that is swearing as it is stay as they were.
    assert_eq!(masked("Shit! Ass!"), "S***! A**!");
    // Signs and digits elsewhere are left alone.
    assert_eq!(masked("$100, me@home, wow! 1999, 4 u, ra1n"), "$100, me@home, wow! 1999, 4 u, ra1n");
}

#[test]
fn a_sign_starting_a_word_stands_in_for_a_letter_too() {
    assert_eq!(masked("$hit, @ss and $h!t"), "$***, @** and $***");
    // A sign before anything but a letter, or before a harmless word, stays.
    assert_eq!(masked("$5, $money, @home, @ the club, !!"), "$5, $money, @home, @ the club, !!");
}

#[test]
fn spanish_swearing_is_masked_too() {
    assert_eq!(masked("Qué mierda, cabrón"), "Qué m*****, c*****");
    assert_eq!(masked("Pendejos, PUTA"), "P*******, P***");
    // Its words that only look alike are left alone.
    assert_eq!(masked("Mi corazón, la perrera"), "Mi corazón, la perrera");
    assert!(is_swearing("Coño"));
}

#[test]
fn portuguese_swearing_is_masked_too() {
    assert_eq!(masked("Que porra, caralho"), "Que p****, c******");
    assert_eq!(masked("Foda-se"), "F***-se");
    // Its words that only look alike are left alone.
    assert_eq!(masked("A porta, o carro"), "A porta, o carro");
}

#[test]
fn french_swearing_is_masked_too() {
    assert_eq!(masked("Putain, quelle merde"), "P*****, quelle m****");
    assert_eq!(masked("Enculé, connard"), "E*****, c******");
    // Its words that only look alike are left alone.
    assert_eq!(masked("La mer, le connu"), "La mer, le connu");
}

#[test]
fn german_swearing_is_masked_too() {
    assert_eq!(masked("So eine Scheiße, Arschloch"), "So eine S******, A********");
    assert_eq!(masked("SCHEISSE"), "S*******");
    // Its words that only look alike are left alone.
    assert_eq!(masked("Die Hütte, der Fisch"), "Die Hütte, der Fisch");
}

#[test]
fn italian_swearing_is_masked_too() {
    assert_eq!(masked("Che cazzo, vaffanculo"), "Che c****, v*********");
    assert_eq!(masked("Stronzo"), "S******");
    // Its words that only look alike are left alone.
    assert_eq!(masked("Il cuore, la strada"), "Il cuore, la strada");
}

#[test]
fn korean_swearing_is_masked_too() {
    assert_eq!(masked("씨발 진짜"), "씨* 진짜");
    assert_eq!(masked("존나 좋아"), "존* 좋아");
    assert!(is_swearing("병신아"));
    // "시발점" is a starting point: only "시발" alone is swearing.
    assert_eq!(masked("시발점에서"), "시발점에서");
    assert_eq!(masked("사랑해"), "사랑해");
}


#[test]
fn dutch_swearing_is_masked_too() {
    assert_eq!(masked("wat een klootzak"), "wat een k*******");
    assert_eq!(masked("kut!"), "k**!");
    assert!(is_swearing("neuken"));
    assert!(is_swearing("hoer"));
    // "Kutless" is a band, and "lullig" only means silly: neither is a word on its own.
    assert_eq!(masked("Kutless"), "Kutless");
    assert_eq!(masked("lullig"), "lullig");
    assert_eq!(masked("ik hou van jou"), "ik hou van jou");
}


#[test]
fn polish_swearing_is_masked_in_all_its_endings() {
    assert_eq!(masked("kurwa mać"), "k**** mać");
    assert!(is_swearing("skurwysyn"));
    assert!(is_swearing("spierdalaj"));
    assert!(is_swearing("pierdolony"));
    assert!(is_swearing("zajebisty"));
    assert!(is_swearing("chujowy"));
    assert!(is_swearing("pizda"));
    // Bread ("chleba") is not "jeba", and love is love.
    assert_eq!(masked("kawałek chleba"), "kawałek chleba");
    assert_eq!(masked("kocham cię"), "kocham cię");
}


#[test]
fn turkish_swearing_is_masked_too() {
    assert_eq!(masked("siktir git"), "s***** git");
    assert!(is_swearing("siktirgit"));
    assert!(is_swearing("orospuçocuğu"));
    assert!(is_swearing("piç"));
    assert!(is_swearing("amk"));
    // A Sikh is not swearing, and neither is love.
    assert_eq!(masked("a Sikh temple"), "a Sikh temple");
    assert_eq!(masked("seni seviyorum"), "seni seviyorum");
}


#[test]
fn russian_swearing_is_masked_in_all_its_endings() {
    assert_eq!(masked("иди нахуй"), "иди н****");
    assert!(is_swearing("пиздец"));
    assert!(is_swearing("ёбаный"));
    assert!(is_swearing("блядь"));
    assert!(is_swearing("сука"));
    assert!(is_swearing("БЛЯ"));
    // Bread ("хлеба") and the sky ("небо") are not swearing.
    assert_eq!(masked("кусок хлеба и небо"), "кусок хлеба и небо");
    assert_eq!(masked("я тебя люблю"), "я тебя люблю");
}


#[test]
fn swedish_swearing_is_masked_too() {
    assert_eq!(masked("jävla skit"), "j**** skit");
    assert!(is_swearing("knulla"));
    assert!(is_swearing("fittan"));
    assert!(is_swearing("kuken"));
    // "Skit" is also an English sketch and "fan" an English fan: both are left alone.
    assert_eq!(masked("a big fan of the skit"), "a big fan of the skit");
    assert_eq!(masked("jag älskar dig"), "jag älskar dig");
}


#[test]
fn norwegian_and_danish_swearing_is_masked_too() {
    assert_eq!(masked("faen i helvete"), "f*** i helvete");
    assert!(is_swearing("jævla"));
    assert!(is_swearing("fitte"));
    assert!(is_swearing("pikk"));
    // Their swearing that Swedish shares ("kuk", "fitta") is masked as Swedish.
    assert!(is_swearing("kuk"));
    assert_eq!(masked("jeg elsker deg"), "jeg elsker deg");
}


#[test]
fn hindi_swearing_in_latin_letters_is_masked_too() {
    assert_eq!(masked("tu chutiya hai"), "tu c****** hai");
    assert!(is_swearing("chutiyapa"));
    assert!(is_swearing("Bhenchod"));
    assert!(is_swearing("bhosdike"));
    assert!(is_swearing("gaand"));
    // Lund is a town, Randi a name and Lauda a driver: none is masked.
    assert_eq!(masked("Randi went to Lund with Lauda"), "Randi went to Lund with Lauda");
    assert_eq!(masked("tujhse pyaar hai"), "tujhse pyaar hai");
    // "Kamina" (a rascal) is teasing, and a film's name: not masked.
    assert_eq!(masked("Kaminey kamina"), "Kaminey kamina");
}


#[test]
fn tagalog_swearing_is_masked_too() {
    assert_eq!(masked("putangina mo"), "p******** mo");
    assert!(is_swearing("tangina"));
    assert!(is_swearing("gago"));
    assert!(is_swearing("pakyu"));
    // Lady Gaga is a singer, and "bobo" only means silly.
    assert_eq!(masked("Lady Gaga, bobo"), "Lady Gaga, bobo");
    assert_eq!(masked("mahal kita"), "mahal kita");
}


#[test]
fn indonesian_and_malay_swearing_is_masked_too() {
    assert_eq!(masked("dasar bangsat"), "dasar b******");
    assert!(is_swearing("bajingan"));
    assert!(is_swearing("ngentot"));
    assert!(is_swearing("jancuk"));
    // "Anjing" is a dog before it is an insult, and "asu" is too: both are left alone.
    assert_eq!(masked("anjing dan asu"), "anjing dan asu");
    assert_eq!(masked("aku cinta kamu"), "aku cinta kamu");
}

#[test]
fn czech_and_slovak_swearing_is_masked_too() {
    assert_eq!(masked("ty vole, do prdele"), "ty vole, do p*****");
    assert!(is_swearing("kurva"));
    assert!(is_swearing("kurevsky"));
    assert!(is_swearing("zmrd"));
    assert!(is_swearing("kokot"));
    assert!(is_swearing("čurák"));
    // "Vole" is only "mate", Kurt is a name and a Danish "kurv" is a basket.
    assert_eq!(masked("Kurt, miluju tě"), "Kurt, miluju tě");
    assert_eq!(masked("en kurv med kurver"), "en kurv med kurver");
}

#[test]
fn romanian_swearing_is_masked_too() {
    assert_eq!(masked("ce cacat"), "ce c****");
    assert!(is_swearing("muie"));
    assert!(is_swearing("futu"));
    assert!(is_swearing("târfă"));
    assert!(is_swearing("pulă"));
    // Without its accent "pula" is Tagalog for red, and "curva" Italian for a bend.
    assert_eq!(masked("pula ang rosas"), "pula ang rosas");
    assert_eq!(masked("dopo la curva"), "dopo la curva");
    // Nor is a curve in English.
    assert_eq!(masked("round the curve"), "round the curve");
}

#[test]
fn hungarian_swearing_is_masked_too() {
    assert_eq!(masked("a kurva életbe, bazmeg"), "a k**** életbe, b*****");
    assert!(is_swearing("kibaszott"));
    assert!(is_swearing("seggfej"));
    assert!(is_swearing("köcsög"));
    assert!(is_swearing("picsába"));
    // A bass is not swearing, nor a deer, nor love.
    assert_eq!(masked("basszus, szarvas, szerelem"), "basszus, szarvas, szerelem");
}

#[test]
fn finnish_swearing_is_masked_too() {
    assert_eq!(masked("voi vittu, perkele"), "voi v****, p******");
    assert!(is_swearing("saatana"));
    assert!(is_swearing("paskaa"));
    assert!(is_swearing("kusipää"));
    // "Perse" is Italian for lost, and vitamins are vitamins.
    assert_eq!(masked("le ho perse, vitamiini"), "le ho perse, vitamiini");
    assert_eq!(masked("rakastan sinua"), "rakastan sinua");
}

#[test]
fn greek_swearing_is_masked_with_or_without_its_accents() {
    assert_eq!(masked("ρε μαλάκα"), "ρε μ*****");
    assert_eq!(masked("ΜΑΛΑΚΑΣ"), "Μ******");
    assert!(is_swearing("γαμώτο"));
    assert!(is_swearing("γαμήσου"));
    assert!(is_swearing("σκατά"));
    assert!(is_swearing("πουτάνα"));
    // As lyrics write it in Latin letters.
    assert!(is_swearing("gamoto"));
    assert!(is_swearing("malakas"));
    // A wedding and a groom are not swearing, and neither is love.
    assert_eq!(masked("ο γάμος, ο γαμπρός, σ' αγαπώ"), "ο γάμος, ο γαμπρός, σ' αγαπώ");
}

#[test]
fn ukrainian_swearing_is_masked_in_its_own_spellings() {
    assert_eq!(masked("йобаний сором"), "й****** сором");
    assert!(is_swearing("піздець"));
    assert!(is_swearing("їбати"));
    assert!(is_swearing("курва"));
    assert!(is_swearing("гівно"));
    assert!(is_swearing("дупа"));
    // Chicks and love are not swearing.
    assert_eq!(masked("курчата, я кохаю тебе"), "курчата, я кохаю тебе");
}

#[test]
fn vietnamese_swearing_is_masked_with_its_tones() {
    assert_eq!(masked("đéo cần, vcl"), "đ** cần, v**");
    assert!(is_swearing("địt"));
    assert!(is_swearing("lồn"));
    assert!(is_swearing("ĐM"));
    // Without their tone marks they are other words: "đi" is to go, "lon"
    // a can, "du" a journey, and "cac" every.
    assert_eq!(masked("đi đâu, lon bia, du lịch, cac ban"), "đi đâu, lon bia, du lịch, cac ban");
    assert_eq!(masked("anh yêu em"), "anh yêu em");
}

#[test]
fn croatian_serbian_and_bosnian_swearing_is_masked_too() {
    assert_eq!(masked("jebote, kakvo sranje"), "j*****, kakvo s*****");
    assert!(is_swearing("kurac"));
    assert!(is_swearing("pička"));
    assert!(is_swearing("šupak"));
    // Serbian in its own letters.
    assert!(is_swearing("јебем"));
    assert!(is_swearing("срање"));
    // Speech and love are not swearing.
    assert_eq!(masked("govor, volim te"), "govor, volim te");
    assert_eq!(masked("волим те"), "волим те");
}

#[test]
fn accents_written_as_separate_marks_stay_in_their_word() {
    // Some lyrics keep an accent apart from its letter ("o" and "◌́" for
    // "ó"). The word is still masked, with no mark left over a star.
    assert_eq!(masked("Qué cabro\u{301}n"), "Qué c*****");
    assert_eq!(masked("putai\u{302}n?"), "p*****?");
    // A mark on the first letter stays with it.
    assert_eq!(masked("E\u{301}ncule\u{301}"), "E\u{301}*****");
    // Words that are not swearing keep their marks as they were.
    assert_eq!(masked("Que\u{301} corazo\u{301}n"), "Que\u{301} corazo\u{301}n");
}

#[test]
fn bulgarian_swearing_is_masked_too() {
    assert_eq!(masked("майната ти, копеле"), "м****** ти, к*****");
    assert!(is_swearing("шибан"));
    assert!(is_swearing("лайно"));
    assert!(is_swearing("путка"));
    // What it shares with Russian and Serbian was masked already.
    assert!(is_swearing("курва"));
    // A mother and love are not swearing.
    assert_eq!(masked("майка, обичам те"), "майка, обичам те");
}
