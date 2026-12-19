//! Labs › Remove filler words, for repeats: the short function words a
//! speech model writes down twice leave a dictation, with no model involved.
//! Each language needs its own list of function words, because real repeats
//! differ from one language to the next. French and English have one; a
//! dictation in another language, or in "auto", keeps its text.
//!
//! - A stutter: a listed word two or more times in a row, with only spaces
//!   between ("de de", "la la la", "the the"). One stays. The lists hold only
//!   articles, prepositions, conjunctions, and some subject pronouns, so real
//!   repeats stay: "nous nous", "en en parlant", "Elle elle a raison", and
//!   "faire faire" in French, "had had", "that that", and "my my" in
//!   English. A capitalised second word is a name ("de De Gaulle", "La La
//!   Land"), and a capitalised first word counts only at the start of a
//!   sentence ("Je je"), so "an A a few times" stays.
//! - A pause repeat: a listed word, an ellipsis, a space, and the same word
//!   again. Cohere Transcribe writes a pause this way, with a capital after
//!   the ellipsis ("une... Une réponse", "the... The design"). The
//!   first word stays, with its case. Other words keep their repeat, since
//!   it can start a sentence ("so on... On the other hand", "pas... Pas
//!   grave"), and so does "1...1" with no space.
//!
//! Words are compared whole, so "peut peut-être" stays. Punctuation between
//! two words ("De, de toute façon") and line breaks keep both. One case
//! still loses a word: "de... De Gaulle", a pause before a name that starts
//! with a listed word.

use super::filler_words::{joins_word, skip_spaces};

/// Function words that a French stutter repeats, lowercase.
const FRENCH: &[&str] = &[
    "au", "aux", "avec", "ce", "dans", "de", "des", "du", "et", "il", "je", "la", "le", "les",
    "mais", "on", "ou", "par", "pour", "que", "sur", "tu", "un", "une", "à",
];

/// Function words that an English stutter repeats, lowercase.
const ENGLISH: &[&str] = &[
    "a", "an", "and", "at", "but", "for", "from", "i", "of", "or", "the", "to", "with",
];

/// `transcript` without its repeats when the Labs switch is `enabled`, as
/// [super::filler_words::strip_if] does for fillers; `None` leaves the
/// caller's text untouched.
pub(crate) fn apply_if(transcript: &str, language: &str, enabled: bool) -> Option<String> {
    enabled.then(|| apply(transcript, language))
}

/// `transcript` without the stutters and the pause repeats of the function
/// words of `language`.
pub(crate) fn apply(transcript: &str, language: &str) -> String {
    let words = function_words(language);
    if words.is_empty() {
        return transcript.to_owned();
    }
    let chars: Vec<char> = transcript.chars().collect();
    let mut out = String::with_capacity(transcript.len());
    let mut index = 0;
    while index < chars.len() {
        let end = word_end(&chars, index);
        if end == index {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        let word = &chars[index..end];
        let at_start = sentence_start(&out);
        out.extend(word);
        index = end;
        if !words.contains(&lowercase(word).as_str()) {
            continue;
        }
        while let Some(next) = repeat_end(&chars, index, word, at_start) {
            index = next;
        }
    }
    out
}

/// The function words a dictation in `language` may repeat. Only French and
/// English have a list, and only when the dictation names them: "auto" says
/// nothing about the language.
fn function_words(language: &str) -> &'static [&'static str] {
    let primary = language.trim().split(['-', '_']).next().unwrap_or_default();
    if primary.eq_ignore_ascii_case("fr") {
        FRENCH
    } else if primary.eq_ignore_ascii_case("en") {
        ENGLISH
    } else {
        &[]
    }
}

/// Where a repeat of the listed `word` that starts at `index` ends, if one
/// does: a pause repeat ("... Une") or a stutter (" de"). `at_start` tells
/// whether `word` starts a sentence.
fn repeat_end(chars: &[char], index: usize, word: &[char], at_start: bool) -> Option<usize> {
    let after_spaces = skip_spaces(chars, index);
    if let Some(after_ellipsis) = ellipsis_end(chars, after_spaces) {
        let start = skip_spaces(chars, after_ellipsis);
        let end = word_end(chars, start);
        let same = end > start && lowercase(&chars[start..end]) == lowercase(word);
        return (start > after_ellipsis && same).then_some(end);
    }
    if after_spaces == index {
        return None;
    }
    let end = word_end(chars, after_spaces);
    is_stutter(word, &chars[after_spaces..end], at_start).then_some(end)
}

/// Whether `next` repeats `word` as a stutter does: the same word, or, at the
/// start of a sentence, the same word lowercase after a capitalised one ("Je
/// je"). A capitalised `next` is a name ("de De Gaulle"), except the English
/// "I".
fn is_stutter(word: &[char], next: &[char], at_start: bool) -> bool {
    if word == ['I'] {
        return next == ['I'];
    }
    let (Some((&first, rest)), Some((&next_first, next_rest))) =
        (word.split_first(), next.split_first())
    else {
        return false;
    };
    if next_first.is_uppercase() || rest != next_rest {
        return false;
    }
    first == next_first || (at_start && first.to_lowercase().eq(std::iter::once(next_first)))
}

/// Whether the next word after `out` starts a sentence: `out` is empty, or
/// it ends with a sentence mark or a line break, spaces aside.
fn sentence_start(out: &str) -> bool {
    out.trim_end_matches([' ', '\t'])
        .chars()
        .next_back()
        .is_none_or(|last| matches!(last, '.' | '!' | '?' | '…' | '\n'))
}

/// Where the word that starts at `start` ends; `start` when no word starts
/// there.
fn word_end(chars: &[char], start: usize) -> usize {
    start
        + chars[start.min(chars.len())..]
            .iter()
            .take_while(|&&c| joins_word(c))
            .count()
}

/// Where the ellipsis ("…", or three dots or more) at `index` ends, if one
/// starts there.
fn ellipsis_end(chars: &[char], index: usize) -> Option<usize> {
    match chars.get(index) {
        Some('…') => Some(index + 1),
        Some('.') => {
            let dots = chars[index..].iter().take_while(|&&c| c == '.').count();
            (dots >= 3).then_some(index + dots)
        }
        _ => None,
    }
}

fn lowercase(word: &[char]) -> String {
    word.iter().flat_map(|c| c.to_lowercase()).collect()
}

#[cfg(test)]
mod tests {
    use super::{apply, apply_if};

    #[test]
    fn a_pause_repeat_of_a_function_word_leaves() {
        for (heard, language, written) in [
            ("Il faut une... Une réponse.", "fr", "Il faut une réponse."),
            ("Check the... The design.", "en", "Check the design."),
            ("Les … les clés", "fr-FR", "Les clés"),
            ("beaucoup de... De pluie", "fr", "beaucoup de pluie"),
        ] {
            assert_eq!(apply(heard, language), written, "{heard}");
        }
    }

    #[test]
    fn other_pauses_stay() {
        for (said, language) in [
            ("C'est un peu... Désagréable.", "fr"),
            ("Je ne sais pas... Pas grave.", "fr"),
            ("and so on... On the other hand, it works.", "en"),
            ("une...\nUne autre ligne", "fr"),
            ("for i in 1...1 and a...a", "en"),
            ("Attends...", "fr"),
            ("", "fr"),
        ] {
            assert_eq!(apply(said, language), said, "{said}");
        }
    }

    #[test]
    fn french_stutters_keep_one_word() {
        for (heard, written) in [
            ("le prix de de la maison", "le prix de la maison"),
            ("sur la la la table", "sur la table"),
            ("Je je sais pas.", "Je sais pas."),
            ("Oui. Je je sais.", "Oui. Je sais."),
            ("il y a des des nuages", "il y a des nuages"),
            ("la zone à à droite", "la zone à droite"),
        ] {
            assert_eq!(apply(heard, "fr-FR"), written, "{heard}");
        }
    }

    #[test]
    fn real_french_repeats_stay() {
        for said in [
            "Nous nous sommes vus et vous vous trompez.",
            "Il faut le faire faire demain.",
            "On peut peut-être essayer.",
            "Le discours de De Gaulle.",
            "De, de toute façon, non.",
            "C'est qui qui a fait ça ?",
            "Il s'est fait remarquer en en parlant.",
            "Elle elle a raison, ça ça marche.",
        ] {
            assert_eq!(apply(said, "fr"), said);
        }
    }

    #[test]
    fn english_stutters_keep_one_word() {
        assert_eq!(
            apply("I I think the the build passed.", "en"),
            "I think the build passed."
        );
        for said in [
            "He had had enough.",
            "I know that that is true.",
            "We watched La La Land.",
            "I got an A a few times.",
            "My my, how you have grown.",
        ] {
            assert_eq!(apply(said, "en"), said);
        }
    }

    #[test]
    fn repeats_need_a_language_with_a_list() {
        for language in ["auto", "", "es", "de"] {
            for said in ["de de la", "Wir brauchen die... Die Datei."] {
                assert_eq!(apply(said, language), said, "{language:?}");
            }
        }
    }

    #[test]
    fn a_disabled_switch_keeps_the_text() {
        assert_eq!(apply_if("de de", "fr", false), None);
        assert_eq!(apply_if("de de", "fr", true).as_deref(), Some("de"));
    }
}
