use std::fs;
use crate::core::entry::{Date, Entry, VoiceNote};
use crate::core::storage::{ImportStats, JournalStorage, SqliteStorage, audio_dir};

#[derive(Clone)]
pub struct Journal {
    pub entries: Vec<Entry>,
    pub db_path: String,
    storage: SqliteStorage,
}

impl Journal {
    pub fn load() -> Result<Self, String> {
        let storage = SqliteStorage::open_default()?;
        let entries = storage.load_all()?;
        let db_path = storage.db_path.clone();
        Ok(Self {
            entries,
            db_path,
            storage,
        })
    }

    pub fn load_or_fallback() -> Self {
        match Self::load() {
            Ok(j) => j,
            Err(_) => {
                let storage = SqliteStorage::in_memory().expect("In-memory SQLite must succeed");
                Self {
                    entries: Vec::new(),
                    db_path: storage.db_path.clone(),
                    storage,
                }
            }
        }
    }

    pub fn reload(&mut self) -> Result<(), String> {
        self.entries = self.storage.load_all()?;
        Ok(())
    }

    pub fn add_entry(&mut self, title: String, content: String, date: Option<Date>) -> Result<u64, String> {
        let entry = self
            .storage
            .create_entry(title, date.unwrap_or_else(Date::now), content)?;
        let id = entry.id;
        self.entries.push(entry);
        self.sort_entries();
        Ok(id)
    }

    pub fn update_entry(&mut self, id: u64, title: String, date: Date, content: String) -> Result<(), String> {
        let updated_at = self.storage.update_entry(id, title.clone(), date, content.clone())?;
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.title = title;
            entry.date = date;
            entry.updated_at = Some(updated_at);
            entry.content = content;
        }
        self.sort_entries();
        Ok(())
    }

    pub fn remove_entry(&mut self, id: u64) -> Result<(), String> {
        let audio_files = self.storage.delete_entry(id)?;
        for file in audio_files {
            let _ = fs::remove_file(audio_dir().join(file));
        }
        self.entries.retain(|e| e.id != id);
        Ok(())
    }

    pub fn import_entries(&mut self, incoming: Vec<Entry>) -> Result<ImportStats, String> {
        let stats = self.storage.import_entries(incoming)?;
        if stats.added > 0 {
            self.entries = self.storage.load_all()?;
        }
        Ok(stats)
    }

    pub fn add_voice_note(
        &mut self,
        entry_id: u64,
        filename: String,
        duration_secs: u32,
        transcript: Option<String>,
    ) -> Result<VoiceNote, String> {
        let vn = self.storage.add_voice_note(
            entry_id,
            filename,
            duration_secs,
            Date::now(),
            transcript,
        )?;
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == entry_id) {
            entry.voice_notes.push(vn.clone());
        }
        Ok(vn)
    }

    pub fn update_voice_transcript(
        &mut self,
        entry_id: u64,
        voice_id: u64,
        transcript: String,
    ) -> Result<(), String> {
        self.storage
            .update_voice_transcript(voice_id, transcript.clone())?;
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == entry_id) {
            if let Some(vn) = entry.voice_notes.iter_mut().find(|v| v.id == voice_id) {
                vn.transcript = Some(transcript);
            }
        }
        Ok(())
    }

    pub fn remove_voice_note(&mut self, entry_id: u64, voice_id: u64) -> Result<(), String> {
        if let Some(filename) = self.storage.delete_voice_note(voice_id)? {
            let _ = fs::remove_file(audio_dir().join(filename));
        }
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == entry_id) {
            entry.voice_notes.retain(|v| v.id != voice_id);
        }
        Ok(())
    }

    fn sort_entries(&mut self) {
        self.entries.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
    }
}
