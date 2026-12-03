use std::cmp::Ordering;
use chrono::{Datelike, Local, Timelike};
use serde::{Deserialize, Serialize};
use crate::core::i18n::Language;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq)]
pub struct Date {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VoiceNote {
    pub id: u64,
    pub entry_id: u64,
    pub filename: String,
    pub duration_secs: u32,
    pub created_at: Date,
    pub transcript: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64,
    pub title: String,
    pub date: Date,
    #[serde(default)]
    pub updated_at: Option<Date>,
    pub content: String,
    #[serde(default)]
    pub voice_notes: Vec<VoiceNote>,
}

impl Date {
    pub fn new(year: u16, month: u16, day: u16, hour: u16, minute: u16) -> Self {
        Self {
            year: year.clamp(1, 9999),
            month: month.clamp(1, 12),
            day: day.clamp(1, 31),
            hour: hour.min(23),
            minute: minute.min(59),
        }
    }

    pub fn now() -> Self {
        let date = Local::now();
        Self {
            year: date.year() as u16,
            month: date.month() as u16,
            day: date.day() as u16,
            hour: date.hour() as u16,
            minute: date.minute() as u16,
        }
    }

    /// Safe packed representation for storage/indexing without bit-overflow
    pub fn compact(&self) -> u32 {
        let y = (self.year.min(4095)) as u32;
        let mo = (self.month.min(15)) as u32;
        let d = (self.day.min(31)) as u32;
        let h = (self.hour.min(31)) as u32;
        let mi = (self.minute.min(63)) as u32;
        (y << 20) | (mo << 16) | (d << 11) | (h << 6) | mi
    }

    /// Standard zero-padded ISO-like date/time string: "2026-03-02 08:05"
    pub fn get_date(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }

    /// Returns "YYYY-MM-DD" for HTML <input type="date"> and calendar filtering
    pub fn date_input_value(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Returns "HH:MM" for HTML <input type="time">
    pub fn time_input_value(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// Parses "YYYY-MM-DD" and "HH:MM" from HTML inputs
    pub fn from_inputs(date_str: &str, time_str: &str) -> Option<Self> {
        let d_parts: Vec<u16> = date_str
            .split('-')
            .filter_map(|p| p.parse::<u16>().ok())
            .collect();
        if d_parts.len() != 3 {
            return None;
        }
        let t_parts: Vec<u16> = time_str
            .split(':')
            .filter_map(|p| p.parse::<u16>().ok())
            .collect();
        let (hour, minute) = if t_parts.len() >= 2 {
            (t_parts[0], t_parts[1])
        } else {
            (0, 0)
        };
        Some(Self::new(d_parts[0], d_parts[1], d_parts[2], hour, minute))
    }

    /// Parses "YYYY-MM-DD HH:MM" stored in SQLite
    pub fn from_iso(s: &str) -> Option<Self> {
        let mut parts = s.split_whitespace();
        let d = parts.next()?;
        let t = parts.next().unwrap_or("00:00");
        Self::from_inputs(d, t)
    }

    /// Human-readable localized date, e.g. "28 лютого 2026, 20:34"
    pub fn format_human(&self, lang: Language) -> String {
        let month_name = match (lang, self.month) {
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
            _ => "?",
        };

        let has_time = self.hour > 0 || self.minute > 0;
        match lang {
            Language::En => {
                if has_time {
                    format!("{} {}, {}, {:02}:{:02}", month_name, self.day, self.year, self.hour, self.minute)
                } else {
                    format!("{} {}, {}", month_name, self.day, self.year)
                }
            }
            _ => {
                if has_time {
                    format!("{} {} {}, {:02}:{:02}", self.day, month_name, self.year, self.hour, self.minute)
                } else {
                    format!("{} {} {}", self.day, month_name, self.year)
                }
            }
        }
    }

    pub fn same_calendar_day(&self, year: u16, month: u16, day: u16) -> bool {
        self.year == year && self.month == month && self.day == day
    }
}

impl PartialEq for Date {
    fn eq(&self, other: &Self) -> bool {
        (self.year, self.month, self.day, self.hour, self.minute)
            == (other.year, other.month, other.day, other.hour, other.minute)
    }
}

impl PartialOrd for Date {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Date {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.year, self.month, self.day, self.hour, self.minute)
            .cmp(&(other.year, other.month, other.day, other.hour, other.minute))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_ordering_and_formatting() {
        let old_date = Date::new(2025, 8, 30, 0, 0);
        let new_date = Date::new(2026, 3, 2, 8, 5);

        assert!(old_date < new_date);
        assert_eq!(new_date.get_date(), "2026-03-02 08:05");
        assert_eq!(new_date.date_input_value(), "2026-03-02");
        assert_eq!(new_date.time_input_value(), "08:05");
        assert_eq!(Date::from_iso("2026-03-02 08:05"), Some(new_date));
    }

    #[test]
    fn test_date_compact_clamping() {
        let d1 = Date::new(2026, 8, 15, 23, 58);
        let d2 = Date::new(2026, 8, 16, 0, 1);
        assert!(d2.compact() > d1.compact());
    }
}
