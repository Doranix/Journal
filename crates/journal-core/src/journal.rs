use std::path::Path;
use uuid::Uuid;
use crate::entry::{Date, Entry};
use crate::storage::{
    ImportStats, JournalStorage, SqliteStorage, SyncApplyStats, SyncPeer, SyncRecord,
};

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

    pub fn open_at(path: impl AsRef<Path>) -> Result<Self, String> {
        let storage = SqliteStorage::open_at(path)?;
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

    pub fn storage(&self) -> &SqliteStorage {
        &self.storage
    }

    pub fn reload(&mut self) -> Result<(), String> {
        self.entries = self.storage.load_all()?;
        Ok(())
    }

    pub fn add_entry(
        &mut self,
        title: String,
        content: String,
        date: Option<Date>,
    ) -> Result<Uuid, String> {
        let entry = self
            .storage
            .create_entry(title, date.unwrap_or_else(Date::now), content)?;
        let id = entry.id;
        self.entries.push(entry);
        self.sort_entries();
        Ok(id)
    }

    pub fn update_entry(
        &mut self,
        id: Uuid,
        title: String,
        date: Date,
        content: String,
    ) -> Result<(), String> {
        let updated_at = self
            .storage
            .update_entry(id, title.clone(), date, content.clone())?;
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.title = title;
            entry.date = date;
            entry.updated_at = Some(updated_at);
            entry.content = content;
        }
        self.sort_entries();
        Ok(())
    }

    pub fn remove_entry(&mut self, id: Uuid) -> Result<(), String> {
        self.storage.delete_entry(id)?;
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

    pub fn has_paired_peers(&self) -> bool {
        self.storage.has_paired_peers().unwrap_or(false)
    }

    pub fn list_peers(&self) -> Result<Vec<SyncPeer>, String> {
        self.storage.list_peers()
    }

    pub fn apply_sync_records(
        &mut self,
        incoming: Vec<SyncRecord>,
    ) -> Result<SyncApplyStats, String> {
        let stats = self.storage.apply_sync_records(incoming)?;
        if stats.total_changes() > 0 {
            self.entries = self.storage.load_all()?;
        }
        Ok(stats)
    }

    fn sort_entries(&mut self) {
        self.entries
            .sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
    }
}
