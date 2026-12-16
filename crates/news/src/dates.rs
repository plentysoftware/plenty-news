//! Dates in feeds: RFC 822 / 2822 in RSS (with the old zone names and the mistakes feeds make), RFC 3339 / ISO 8601
//! in Atom and JSON Feed. Answers are ms since 1970; a date that can't be read is None, never a guess.

use jiff::civil::{Date, DateTime};
use jiff::Timestamp;

/// Reads a feed's date.
///
/// ```
/// use news::dates::parse;
/// assert_eq!(parse("Mon, 14 Dec 2026 09:40:00 +1000"), Some(1_797_205_200_000));
/// assert_eq!(parse("2026-12-14T09:40:00+10:00"), Some(1_797_205_200_000));
/// assert_eq!(parse("2026-12-13T23:40:00Z"), Some(1_797_205_200_000));
/// ```
pub fn parse(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(t) = s.parse::<Timestamp>() {
        return Some(t.as_millisecond());
    }
    // before jiff's RFC 2822, which reads zone names it doesn't list (AEST) as UTC
    if let Some(t) = loose_822(s) {
        return Some(t);
    }
    if let Ok(z) = jiff::fmt::rfc2822::parse(s) {
        return Some(z.timestamp().as_millisecond());
    }
    if let Ok(dt) = s.parse::<DateTime>() {
        return dt
            .to_zoned(jiff::tz::TimeZone::UTC)
            .ok()
            .map(|z| z.timestamp().as_millisecond());
    }
    if let Ok(d) = s.parse::<Date>() {
        return d
            .to_zoned(jiff::tz::TimeZone::UTC)
            .ok()
            .map(|z| z.timestamp().as_millisecond());
    }
    None
}

/// RFC 822 the way feeds really write it: no day name or a wrong one, full month names, two-digit years, single-digit
/// hours, no seconds, zone names RFC 2822 doesn't list (AEST, CEST), or no zone.
fn loose_822(s: &str) -> Option<i64> {
    let words: Vec<&str> = s
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .collect();
    // skip a day name
    let words: Vec<&str> = match words.first() {
        Some(w) if w.chars().all(|c| c.is_ascii_alphabetic()) && w.len() >= 3 => {
            words.get(1..).unwrap_or(&[]).to_vec()
        }
        _ => words,
    };
    let day: i8 = words.first()?.parse().ok()?;
    let month = month_of(words.get(1)?)?;
    let mut year: i16 = words.get(2)?.parse().ok()?;
    if year < 100 {
        year += if year < 70 { 2000 } else { 1900 };
    }
    let (mut h, mut m, mut sec) = (0i8, 0i8, 0i8);
    if let Some(time) = words.get(3) {
        let mut p = time.split(':');
        h = p.next()?.parse().ok()?;
        m = p.next().unwrap_or("0").parse().ok()?;
        sec = p.next().unwrap_or("0").parse().ok()?;
    }
    let offset_min = words.get(4).map_or(Some(0), |z| zone_minutes(z))?;
    let dt = DateTime::new(year, month, day, h, m, sec, 0).ok()?;
    let ts = dt.to_zoned(jiff::tz::TimeZone::UTC).ok()?.timestamp();
    Some(ts.as_millisecond() - i64::from(offset_min) * 60_000)
}

fn month_of(w: &str) -> Option<i8> {
    let w = w.to_ascii_lowercase();
    let names = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    names
        .iter()
        .position(|n| w.starts_with(n))
        .and_then(|i| i8::try_from(i + 1).ok())
}

/// A zone as minutes east of UTC.
fn zone_minutes(z: &str) -> Option<i32> {
    if let Some(sign) = z.chars().next().filter(|c| *c == '+' || *c == '-') {
        let digits: String = z.chars().filter(char::is_ascii_digit).collect();
        if digits.len() != 4 {
            return None;
        }
        let h: i32 = digits.get(..2)?.parse().ok()?;
        let m: i32 = digits.get(2..)?.parse().ok()?;
        let v = h * 60 + m;
        return Some(if sign == '-' { -v } else { v });
    }
    Some(match z.to_ascii_uppercase().as_str() {
        "UT" | "UTC" | "GMT" | "Z" => 0,
        "EST" => -300,
        "EDT" => -240,
        "CST" => -360,
        "CDT" => -300,
        "MST" => -420,
        "MDT" => -360,
        "PST" => -480,
        "PDT" => -420,
        "AEST" => 600,
        "AEDT" => 660,
        "ACST" => 570,
        "ACDT" => 630,
        "AWST" => 480,
        "NZST" => 720,
        "NZDT" => 780,
        "BST" => 60,
        "CET" => 60,
        "CEST" => 120,
        "IST" => 330,
        "JST" => 540,
        _ => 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_797_205_200_000; // Monday 14 December 2026, 9:40 am in Brisbane

    #[test]
    fn the_ways_feeds_write_dates() {
        for s in [
            "Mon, 14 Dec 2026 09:40:00 +1000",
            "Mon, 14 Dec 2026 09:40:00 AEST",
            "14 Dec 2026 09:40 +1000",
            "Sun, 13 Dec 2026 23:40:00 GMT",
            "Sun, 13 Dec 26 23:40:00 GMT",
            "Mon, 14 December 2026 9:40:00 +1000",
            "Tue, 14 Dec 2026 09:40:00 +1000",
            "2026-12-14T09:40:00+10:00",
            "2026-12-13T23:40:00.000Z",
            "2026-12-13T23:40:00",
        ] {
            assert_eq!(parse(s), Some(T), "{s}");
        }
        assert_eq!(parse("2026-12-14"), Some(1_797_206_400_000));
        assert_eq!(parse("yesterday"), None);
        assert_eq!(parse(""), None);
    }
}
