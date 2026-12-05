//! Reading time-stamped lyrics in the usual text form: `[01:02.50]Words`.

use super::Line;

/// Lyrics come from the internet. No song needs more than this, and a broken
/// or hostile answer must not be able to take much memory.
pub const MAX_LINES: usize = 2_000;
pub const MAX_LINE_CHARS: usize = 300;

/// Every timed line, in time order. Text that is not timed lyrics gives nothing.
pub fn parse(text: &str) -> Vec<Line> {
    // Text saved by Notepad and some lyrics tools starts with a byte-order
    // mark, which is not a space: left there, the first line is not read.
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    // Milliseconds the whole text is early by; a tag in the text sets it.
    let mut offset: i64 = 0;
    let mut timed: Vec<(u64, String)> = Vec::new();

    for raw in text.lines() {
        let mut rest = raw.trim();
        let mut times = Vec::new();
        // A line starts with one or more tags in square brackets.
        while let Some(end) = rest.strip_prefix('[').and_then(|inside| inside.find(']')) {
            let tag = &rest[1..=end];
            match time(tag) {
                Some(at) if times.len() < MAX_LINES => times.push(at),
                Some(_) => {}
                // After a time, anything else in brackets is part of the words.
                None if !times.is_empty() => break,
                None => {
                    // "offset", "Offset" or "OFFSET", as different tools write it.
                    let named = tag.get(..7).is_some_and(|name| name.eq_ignore_ascii_case("offset:"));
                    if let Some(value) = named.then(|| &tag[7..]) {
                        offset = value.trim().parse().unwrap_or(offset);
                    }
                }
            }
            rest = rest[end + 2..].trim_start();
        }
        if times.is_empty() {
            continue;
        }
        let words: String = without_word_times(rest).chars().take(MAX_LINE_CHARS).collect();
        let room = MAX_LINES - timed.len();
        timed.extend(times.into_iter().take(room).map(|at| (at, words.clone())));
        if timed.len() >= MAX_LINES {
            break;
        }
    }

    let mut lines: Vec<Line> = timed
        .into_iter()
        .map(|(at, text)| Line { at_ms: (at as i64 - offset).max(0) as u64, text })
        .collect();
    lines.sort_by_key(|line| line.at_ms);
    lines
}

/// `mm:ss`, `mm:ss.x`, `mm:ss.xx` or `mm:ss.xxx` as milliseconds; some
/// lyrics put a colon before the hundredths too (`mm:ss:xx`, always two
/// and two digits, so "1:2:3" stays rubbish).
fn time(tag: &str) -> Option<u64> {
    let (minutes, rest) = tag.split_once(':')?;
    let (seconds, fraction) = match rest.split_once(':') {
        Some((seconds, hundredths)) if seconds.len() == 2 && hundredths.len() == 2 => (seconds, hundredths),
        Some(_) => return None,
        None => rest.split_once('.').unwrap_or((rest, "0")),
    };
    let minutes: u64 = digits(minutes, 3)?.parse().ok()?;
    let seconds: u64 = digits(seconds, 2)?.parse().ok()?;
    let fraction = digits(fraction, 3)?;
    if seconds >= 60 {
        return None;
    }
    // ".5" is 500 ms, ".50" is 500 ms, ".500" is 500 ms.
    let thousandths: u64 = format!("{fraction:0<3}").parse().ok()?;
    Some(minutes * 60_000 + seconds * 1_000 + thousandths)
}

/// The text itself when it is one to `most` digits and nothing else.
fn digits(s: &str, most: usize) -> Option<&str> {
    (!s.is_empty() && s.len() <= most && s.bytes().all(|b| b.is_ascii_digit())).then_some(s)
}

/// Some lyrics carry a time before every word, `<00:10.50>`. Only whole lines
/// are shown, so those are taken out.
fn without_word_times(words: &str) -> String {
    let mut out = String::with_capacity(words.len());
    let mut rest = words;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        match rest[start..].find('>') {
            Some(end) if time(&rest[start + 1..start + end]).is_some() => {
                rest = &rest[start + end + 1..];
            }
            _ => {
                out.push('<');
                rest = &rest[start + 1..];
            }
        }
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
