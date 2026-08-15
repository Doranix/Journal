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
