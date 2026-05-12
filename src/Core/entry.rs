use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Date {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16
}


#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: usize,
    pub title: String,
    pub date: Date,
    pub content: String
}


impl Date {
    pub fn compact(&self) -> u32 {
        ((self.year as u32) << 20) | ((self.month as u32) << 16) | ((self.day as u32) << 11) | ((self.hour as u32) << 6) | (self.minute as u32)
    }
}