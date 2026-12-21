use std::cmp::Ordering;
use std::fmt;
use chrono::{
    DateTime, Datelike, FixedOffset, Local, NaiveDate, NaiveDateTime, NaiveTime, SecondsFormat,
    TimeZone, Timelike,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;
use crate::i18n::Language;

/// Standard ISO-8601 / RFC 3339 timestamp with second precision and timezone offset,
/// serialized directly as `"2026-12-05T19:28:00+01:00"`.
#[derive(Clone, Copy, Debug, Eq)]
pub struct Date(pub DateTime<FixedOffset>);

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: Uuid,
    pub title: String,
    pub date: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Date>,
    pub content: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_pinned: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Optional lightweight notebook name (`""` = default personal journal).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notebook: String,
}

/// Normalizes a notebook name: trims whitespace, collapses control chars/newlines,
/// and caps length at 40 characters. Empty string represents the default notebook.
pub fn normalize_notebook(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_space = false;
    for ch in raw.trim().chars() {
        let mapped = if ch.is_whitespace() || ch.is_control() {
            ' '
        } else {
            ch
        };
        if mapped == ' ' {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(mapped);
            prev_space = false;
        }
        if out.chars().count() >= 40 {
            break;
        }
    }
    out.trim().to_string()
}

impl Entry {
    /// Returns the effective modification timestamp for LWW ordering.
    pub fn effective_updated_at(&self) -> Date {
        self.updated_at.unwrap_or(self.date)
    }
}

/// Normalizes a single tag: trims whitespace and leading `#`, lowercases,
/// and keeps Unicode letters, digits, `-`, and `_`. Returns `None` if invalid.
pub fn normalize_tag(raw: &str) -> Option<String> {
    let cleaned = raw.trim().trim_start_matches('#').to_lowercase();
    if cleaned.is_empty() || cleaned.chars().count() > 48 {
        return None;
    }
    let mut has_alpha = false;
    for ch in cleaned.chars() {
        if ch.is_alphabetic() {
            has_alpha = true;
        } else if !(ch.is_numeric() || ch == '-' || ch == '_') {
            return None;
        }
    }
    if has_alpha { Some(cleaned) } else { None }
}

/// Extracts unique, sorted, normalized inline `#tags` from title and Markdown content.
/// Ignores Markdown headings (`# Heading`), URL fragments (`example.com#frag`), and numeric-only `#123`.
pub fn extract_inline_tags(title: &str, content: &str) -> Vec<String> {
    let mut found = std::collections::BTreeSet::new();
    for text in [title, content] {
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '#' {
                let prev_ok = i == 0 || {
                    let p = chars[i - 1];
                    p.is_whitespace() || matches!(p, '(' | '[' | '{' | ',' | ';' | ':')
                };
                if prev_ok && i + 1 < chars.len() {
                    let mut j = i + 1;
                    while j < chars.len()
                        && (chars[j].is_alphanumeric() || chars[j] == '-' || chars[j] == '_')
                    {
                        j += 1;
                    }
                    if j > i + 1 {
                        let candidate: String = chars[i + 1..j].iter().collect();
                        if let Some(norm) = normalize_tag(&candidate) {
                            found.insert(norm);
                        }
                    }
                    i = j;
                    continue;
                }
            }
            i += 1;
        }
    }
    found.into_iter().collect()
}

/// Combines explicit tags with inline `#tags` extracted from text, returning unique sorted tags.
pub fn merge_tags(explicit: &[String], title: &str, content: &str) -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for t in explicit {
        if let Some(norm) = normalize_tag(t) {
            set.insert(norm);
        }
    }
    for t in extract_inline_tags(title, content) {
        set.insert(t);
    }
    set.into_iter().collect()
}

/// Serializes normalized tags to a comma-separated SQLite column string.
pub fn tags_to_storage(tags: &[String]) -> String {
    let mut set = std::collections::BTreeSet::new();
    for t in tags {
        if let Some(norm) = normalize_tag(t) {
            set.insert(norm);
        }
    }
    set.into_iter().collect::<Vec<_>>().join(",")
}

/// Parses comma-separated SQLite tag strings into a sorted unique list.
pub fn tags_from_storage(raw: &str) -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for part in raw.split(',') {
        if let Some(norm) = normalize_tag(part) {
            set.insert(norm);
        }
    }
    set.into_iter().collect()
}

impl Date {
    pub fn now() -> Self {
        let now = Local::now();
        let truncated = now.with_nanosecond(0).unwrap_or(now).fixed_offset();
        Self(truncated)
    }

    pub fn from_ymd_hms_local(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
    ) -> Option<Self> {
        let d = NaiveDate::from_ymd_opt(year, month, day)?;
        let t = NaiveTime::from_hms_opt(hour.min(23), minute.min(59), second.min(59))?;
        let naive = NaiveDateTime::new(d, t);
        let offset = *Local::now().offset();
        offset.from_local_datetime(&naive).single().map(Self)
    }

    pub fn from_ymd_hms_offset(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
        offset: FixedOffset,
    ) -> Option<Self> {
        let d = NaiveDate::from_ymd_opt(year, month, day)?;
        let t = NaiveTime::from_hms_opt(hour.min(23), minute.min(59), second.min(59))?;
        let naive = NaiveDateTime::new(d, t);
        offset.from_local_datetime(&naive).single().map(Self)
    }

    /// Parses canonical ISO-8601 `"2026-12-05T19:28:00+01:00"`.
    pub fn parse_iso8601(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        DateTime::parse_from_rfc3339(trimmed)
            .ok()
            .map(|dt| Self(dt.with_nanosecond(0).unwrap_or(dt)))
    }

    /// Parses either strict ISO-8601 or legacy `"YYYY-MM-DD HH:MM"` (for v1 SQLite migration).
    pub fn parse_flexible(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        if let Some(dt) = Self::parse_iso8601(trimmed) {
            return Some(dt);
        }
        let mut parts = trimmed.split_whitespace();
        let d = parts.next()?;
        let t = parts.next().unwrap_or("00:00:00");
        Self::from_inputs(d, t, None, 0)
    }

    /// Parses `"YYYY-MM-DD"` and `"HH:MM"` or `"HH:MM:SS"`, preserving an optional offset/second.
    pub fn from_inputs(
        date_str: &str,
        time_str: &str,
        preserve_offset: Option<FixedOffset>,
        default_second: u32,
    ) -> Option<Self> {
        let d_parts: Vec<u32> = date_str
            .trim()
            .split('-')
            .filter_map(|p| p.parse::<u32>().ok())
            .collect();
        if d_parts.len() != 3 {
            return None;
        }
        let t_parts: Vec<u32> = time_str
            .trim()
            .split(':')
            .filter_map(|p| p.parse::<u32>().ok())
            .collect();
        let (hour, minute, second) = match t_parts.len() {
            3 => (t_parts[0], t_parts[1], t_parts[2]),
            2 => (t_parts[0], t_parts[1], default_second),
            _ => (0, 0, default_second),
        };
        let offset = preserve_offset.unwrap_or_else(|| *Local::now().offset());
        Self::from_ymd_hms_offset(
            d_parts[0] as i32,
            d_parts[1],
            d_parts[2],
            hour,
            minute,
            second,
            offset,
        )
    }

    pub fn year(&self) -> i32 {
        self.0.year()
    }

    pub fn month(&self) -> u32 {
        self.0.month()
    }

    pub fn day(&self) -> u32 {
        self.0.day()
    }

    pub fn hour(&self) -> u32 {
        self.0.hour()
    }

    pub fn minute(&self) -> u32 {
        self.0.minute()
    }

    pub fn second(&self) -> u32 {
        self.0.second()
    }

    pub fn offset(&self) -> FixedOffset {
        *self.0.offset()
    }

    /// Canonical ISO-8601 string: `"2026-12-05T19:28:00+01:00"`
    pub fn to_iso8601(&self) -> String {
        self.0.to_rfc3339_opts(SecondsFormat::Secs, false)
    }

    /// Returns `"YYYY-MM-DD"` for calendar and date-picker inputs
    pub fn date_input_value(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year(), self.month(), self.day())
    }

    /// Returns `"HH:MM:SS"` for manual time editing
    pub fn time_input_value(&self) -> String {
        format!(
            "{:02}:{:02}:{:02}",
            self.hour(),
            self.minute(),
            self.second()
        )
    }

    /// Human-readable localized date, e.g. `"5 грудня 2026, 19:28"`
    pub fn format_human(&self, lang: Language) -> String {
        let month_name = match (lang, self.month()) {
            (Language::Uk, 1) => "січня",
            (Language::Uk, 2) => "лютого",
            (Language::Uk, 3) => "березня",
            (Language::Uk, 4) => "квітня",
            (Language::Uk, 5) => "травня",
            (Language::Uk, 6) => "червня",
            (Language::Uk, 7) => "липня",
            (Language::Uk, 8) => "серпня",
            (Language::Uk, 9) => "вересня",
            (Language::Uk, 10) => "жовтня",
            (Language::Uk, 11) => "листопада",
            (Language::Uk, 12) => "грудня",

            (Language::Pl, 1) => "stycznia",
            (Language::Pl, 2) => "lutego",
            (Language::Pl, 3) => "marca",
            (Language::Pl, 4) => "kwietnia",
            (Language::Pl, 5) => "maja",
            (Language::Pl, 6) => "czerwca",
            (Language::Pl, 7) => "lipca",
            (Language::Pl, 8) => "sierpnia",
            (Language::Pl, 9) => "września",
            (Language::Pl, 10) => "października",
            (Language::Pl, 11) => "listopada",
            (Language::Pl, 12) => "grudnia",

            (Language::En, 1) => "Jan",
            (Language::En, 2) => "Feb",
            (Language::En, 3) => "Mar",
            (Language::En, 4) => "Apr",
            (Language::En, 5) => "May",
            (Language::En, 6) => "Jun",
            (Language::En, 7) => "Jul",
            (Language::En, 8) => "Aug",
            (Language::En, 9) => "Sep",
            (Language::En, 10) => "Oct",
            (Language::En, 11) => "Nov",
            (Language::En, 12) => "Dec",

            (Language::Ru, 1) => "января",
            (Language::Ru, 2) => "февраля",
            (Language::Ru, 3) => "марта",
            (Language::Ru, 4) => "апреля",
            (Language::Ru, 5) => "мая",
            (Language::Ru, 6) => "июня",
            (Language::Ru, 7) => "июля",
            (Language::Ru, 8) => "августа",
            (Language::Ru, 9) => "сентября",
            (Language::Ru, 10) => "октября",
            (Language::Ru, 11) => "ноября",
            (Language::Ru, 12) => "декабря",

            (Language::Kk, 1) => "қаңтар",
            (Language::Kk, 2) => "ақпан",
            (Language::Kk, 3) => "наурыз",
            (Language::Kk, 4) => "сәуір",
            (Language::Kk, 5) => "мамыр",
            (Language::Kk, 6) => "маусым",
            (Language::Kk, 7) => "шілде",
            (Language::Kk, 8) => "тамыз",
            (Language::Kk, 9) => "қыркүйек",
            (Language::Kk, 10) => "қазан",
            (Language::Kk, 11) => "қараша",
            (Language::Kk, 12) => "желтоқсан",
            _ => "?",
        };

        let has_time = self.hour() > 0 || self.minute() > 0 || self.second() > 0;
        match lang {
            Language::En => {
                if has_time {
                    format!(
                        "{} {}, {}, {:02}:{:02}",
                        month_name,
                        self.day(),
                        self.year(),
                        self.hour(),
                        self.minute()
                    )
                } else {
                    format!("{} {}, {}", month_name, self.day(), self.year())
                }
            }
            _ => {
                if has_time {
                    format!(
                        "{} {} {}, {:02}:{:02}",
                        self.day(),
                        month_name,
                        self.year(),
                        self.hour(),
                        self.minute()
                    )
                } else {
                    format!("{} {} {}", self.day(), month_name, self.year())
                }
            }
        }
    }

    pub fn same_calendar_day(&self, year: i32, month: u32, day: u32) -> bool {
        self.year() == year && self.month() == month && self.day() == day
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_iso8601())
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_iso8601())
    }
}

impl<'de> Deserialize<'de> for Date {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Date::parse_iso8601(&s)
            .ok_or_else(|| serde::de::Error::custom(format!("Invalid ISO-8601 timestamp: {s}")))
    }
}

impl PartialEq for Date {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 && self.0.offset() == other.0.offset()
    }
}

impl PartialOrd for Date {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Date {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iso8601_roundtrip_and_timezone_ordering() {
        let d_pl = Date::parse_iso8601("2026-12-05T19:28:00+01:00").unwrap();
        let d_ua_earlier_instant = Date::parse_iso8601("2026-12-05T20:27:30+02:00").unwrap();
        let d_pl_later_sec = Date::parse_iso8601("2026-12-05T19:28:05+01:00").unwrap();

        assert_eq!(d_pl.to_iso8601(), "2026-12-05T19:28:00+01:00");
        assert_eq!(d_pl.date_input_value(), "2026-12-05");
        assert_eq!(d_pl.time_input_value(), "19:28:00");
        assert!(d_ua_earlier_instant < d_pl);
        assert!(d_pl < d_pl_later_sec);

        let json = serde_json::to_string(&d_pl).unwrap();
        assert_eq!(json, "\"2026-12-05T19:28:00+01:00\"");
        let parsed: Date = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, d_pl);
    }

    #[test]
    fn test_from_inputs_preserves_offset_and_seconds() {
        let offset = FixedOffset::east_opt(3600).unwrap();
        let d = Date::from_inputs("2026-12-05", "19:28", Some(offset), 42).unwrap();
        assert_eq!(d.to_iso8601(), "2026-12-05T19:28:42+01:00");

        let d_explicit = Date::from_inputs("2026-12-05", "19:28:15", Some(offset), 42).unwrap();
        assert_eq!(d_explicit.to_iso8601(), "2026-12-05T19:28:15+01:00");
    }

    #[test]
    fn test_unicode_hashtag_extraction_and_normalization() {
        let tags = extract_inline_tags(
            "Прогулянка #Подорож",
            "# Heading not a tag\nЧитав книгу #książki та #Daily-Note! URL https://a.b#frag #1234 #подорож",
        );
        assert_eq!(
            tags,
            vec![
                "daily-note".to_string(),
                "książki".to_string(),
                "подорож".to_string()
            ]
        );
    }
}
