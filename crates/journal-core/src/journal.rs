use std::path::Path;
use uuid::Uuid;
use crate::entry::{Date, Entry, merge_tags};
use crate::storage::{
    ImportPreview, ImportStats, JournalStorage, SearchHit, SqliteStorage, SyncApplyStats, SyncPeer,
    SyncRecord,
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
        self.add_entry_in_notebook(title, content, date, "")
    }

    pub fn add_entry_in_notebook(
        &mut self,
        title: String,
        content: String,
        date: Option<Date>,
        notebook: &str,
    ) -> Result<Uuid, String> {
        let entry = self.storage.create_entry_in_notebook(
            title,
            date.unwrap_or_else(Date::now),
            content,
            notebook,
        )?;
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
        let tags = merge_tags(&[], &title, &content);
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.title = title;
            entry.date = date;
            entry.updated_at = Some(updated_at);
            entry.content = content;
            entry.tags = tags;
        }
        self.sort_entries();
        Ok(())
    }

    pub fn update_entry_with_notebook(
        &mut self,
        id: Uuid,
        title: String,
        date: Date,
        content: String,
        notebook: &str,
    ) -> Result<(), String> {
        let (updated_at, tags, norm_nb) = self.storage.update_entry_with_notebook(
            id,
            title.clone(),
            date,
            content.clone(),
            notebook,
        )?;
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.title = title;
            entry.date = date;
            entry.updated_at = Some(updated_at);
            entry.content = content;
            entry.tags = tags;
            entry.notebook = norm_nb;
        }
        self.sort_entries();
        Ok(())
    }

    pub fn set_entry_notebook(&mut self, id: Uuid, notebook: &str) -> Result<(), String> {
        let (updated_at, norm_nb) = self.storage.set_entry_notebook(id, notebook)?;
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.notebook = norm_nb;
            entry.updated_at = Some(updated_at);
        }
        Ok(())
    }

    pub fn set_entry_pinned(&mut self, id: Uuid, pinned: bool) -> Result<(), String> {
        let updated_at = self.storage.set_entry_pinned(id, pinned)?;
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.is_pinned = pinned;
            entry.updated_at = Some(updated_at);
        }
        self.sort_entries();
        Ok(())
    }

    pub fn remove_entry(&mut self, id: Uuid) -> Result<(), String> {
        self.storage.delete_entry(id)?;
        self.entries.retain(|e| e.id != id);
        Ok(())
    }

    pub fn batch_remove_entries(&mut self, ids: &[Uuid]) -> Result<usize, String> {
        let count = self.storage.batch_delete_entries(ids)?;
        if count > 0 {
            self.entries.retain(|e| !ids.contains(&e.id));
        }
        Ok(count)
    }

    pub fn batch_set_notebook(&mut self, ids: &[Uuid], notebook: &str) -> Result<usize, String> {
        let count = self.storage.batch_set_notebook(ids, notebook)?;
        if count > 0 {
            self.reload()?;
        }
        Ok(count)
    }

    pub fn batch_set_pinned(&mut self, ids: &[Uuid], pinned: bool) -> Result<usize, String> {
        let count = self.storage.batch_set_pinned(ids, pinned)?;
        if count > 0 {
            self.reload()?;
        }
        Ok(count)
    }

    pub fn preview_import(&self, incoming: &[Entry]) -> Result<ImportPreview, String> {
        self.storage.preview_import(incoming)
    }

    pub fn import_entries(&mut self, incoming: Vec<Entry>) -> Result<ImportStats, String> {
        let stats = self.storage.import_entries(incoming)?;
        if stats.added > 0 {
            self.entries = self.storage.load_all()?;
        }
        Ok(stats)
    }

    pub fn import_entries_with_options(
        &mut self,
        incoming: Vec<Entry>,
        target_notebook: Option<&str>,
        extra_tag: Option<&str>,
    ) -> Result<ImportStats, String> {
        let stats =
            self.storage
                .import_entries_with_options(incoming, target_notebook, extra_tag)?;
        if stats.added > 0 {
            self.entries = self.storage.load_all()?;
        }
        Ok(stats)
    }

    pub fn search(
        &self,
        query: &str,
        tag_filter: Option<&str>,
        notebook_filter: Option<&str>,
    ) -> Result<Vec<SearchHit>, String> {
        self.storage
            .search_entries(query, tag_filter, notebook_filter)
    }

    pub fn all_tags(&self) -> Vec<(String, usize)> {
        self.storage.all_tags().unwrap_or_default()
    }

    pub fn all_notebooks(&self) -> Vec<(String, usize)> {
        self.storage.all_notebooks().unwrap_or_default()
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
        self.entries.sort_by(|a, b| {
            b.is_pinned
                .cmp(&a.is_pinned)
                .then_with(|| b.date.cmp(&a.date))
                .then_with(|| b.id.cmp(&a.id))
        });
    }
}
