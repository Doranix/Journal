use std::cmp::Ordering;
use bitcode::{Decode, Encode};
use chrono::{Datelike, Local, Timelike};
use serde::{Deserialize, Serialize};

#[derive(Clone, Encode, Decode, Serialize, Deserialize)]
pub struct Date {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16
}


#[derive(Clone, PartialEq, Encode, Decode, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64,
    pub title: String,
    pub date: Date,
    pub content: String
}


impl Date {
    pub fn compact(&self) -> u32 {
        ((self.year as u32) << 20) | ((self.month as u32) << 16) | ((self.day as u32) << 11) | ((self.hour as u32) << 6) | (self.minute as u32)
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
    
    pub fn get_date (&self) -> String {
        format!("{}-{}-{} {}:{}", self.year, self.month, self.day, self.hour, self.minute)
    }
}


impl PartialEq<Self> for Date {
    fn eq(&self, other: &Self) -> bool {
        self.compact() == other.compact()
    }
}


impl Eq for Date {}


impl PartialOrd for Date {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}


impl Ord for Date {
    fn cmp(&self, other: &Self) -> Ordering {
        self.compact().cmp(&other.compact())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_compact_logic() {
        let date1 = Date { year: 2026, month: 8, day: 15, hour: 23, minute: 58 };
        let date2 = Date { year: 2026, month: 8, day: 15, hour: 23, minute: 58 };
        let date3 = Date { year: 2026, month: 8, day: 16, hour: 0, minute: 1 };

        // Перевіряємо, чи однакові дати генерують однаковий compact-код
        assert_eq!(date1.compact(), date2.compact());

        // Перевіряємо, чи пізніша дата має більший compact-код
        assert!(date3.compact() > date1.compact());
    }

    #[test]
    fn test_date_ordering() {
        let old_date = Date { year: 2025, month: 1, day: 1, hour: 12, minute: 0 };
        let new_date = Date { year: 2026, month: 3, day: 15, hour: 10, minute: 0 };

        // Перевірка трейтів Ord та PartialOrd
        assert!(old_date < new_date);
        assert!(new_date > old_date);
    }
}