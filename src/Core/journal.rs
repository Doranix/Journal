use std::fs;
use std::path::PathBuf;
use bitcode::{Decode, Encode};
use crate::Core::entry::{Date, Entry};

#[derive(Clone, Encode, Decode)]
pub struct Journal {
    pub entries: Vec<Entry>,
    pub next_id: u64
}


impl Default for Journal {
    fn default() -> Self {
        Journal {
            entries: Vec::new(),
            next_id: 1
        }
    }
}


impl Journal {
    pub fn load() -> Self {
        if let Some(path) = get_data_path() {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(journal) = bitcode::decode::<Journal>(&bytes) {
                    return journal;
                }
            }
        }

        Journal::default()
    }

    pub fn save(&self) {
        if let Some(path) = get_data_path() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }

            let _ = fs::write(&path, bitcode::encode(self));
        }
    }

    pub fn add_entry(&mut self, title: String, content: String) -> u64 {
        let id = self.next_id;

        self.entries.push(Entry {
            id,
            title,
            date: Date::now(),
            content,
        });

        self.next_id += 1;

        id
    }

    pub fn update_entry(&mut self, id: u64, title: String, content: String) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.title = title;
            entry.content = content;
        }
    }

    pub fn remove_entry(&mut self, id: u64) {
        self.entries.retain(|e| e.id != id);
    }

    pub fn import () {}

    pub fn export(&self) {}
}


pub fn get_data_path () -> Option<PathBuf> {
    dirs::data_dir().map(|path| path.join("Journal").join("journal.bin"))
}