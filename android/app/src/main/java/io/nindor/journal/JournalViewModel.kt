package io.nindor.journal

import android.app.Application
import android.content.Context
import android.os.Build
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.nindor.journal.theme.JournalThemeMode
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.journal_ffi.FfiEntry
import uniffi.journal_ffi.FfiPeer
import uniffi.journal_ffi.FfiUpdateInfo
import uniffi.journal_ffi.JournalCore
import java.io.File

data class JournalUiState(
    val entries: List<FfiEntry> = emptyList(),
    val peers: List<FfiPeer> = emptyList(),
    val searchQuery: String = "",
    val selectedEntryId: String? = null,
    val isEditing: Boolean = false,
    val draftTitle: String = "",
    val draftContent: String = "",
    val draftDateIso: String = "",
    val themeMode: JournalThemeMode = JournalThemeMode.NIGHT,
    val language: AppLanguage = AppLanguage.UK,
    val syncSheetOpen: Boolean = false,
    val settingsSheetOpen: Boolean = false,
    val busy: Boolean = false,
    val availableUpdate: FfiUpdateInfo? = null,
    val updateDismissed: Boolean = false,
    val downloadingUpdate: Boolean = false,
    val pendingApkInstallPath: String? = null,
    val pendingOpenUrl: String? = null,
    val statusMessage: String? = null,
) {
    val activeEntry: FfiEntry?
        get() = entries.firstOrNull { it.id == selectedEntryId }

    val filteredEntries: List<FfiEntry>
        get() {
            val q = searchQuery.trim().lowercase()
            if (q.isEmpty()) return entries
            return entries.filter {
                it.title.lowercase().contains(q) ||
                    it.content.lowercase().contains(q) ||
                    it.dateYmd.contains(q) ||
                    it.dateHuman.lowercase().contains(q)
            }
        }
}

class JournalViewModel(application: Application) : AndroidViewModel(application) {
    private val prefs = application.getSharedPreferences("journal_prefs", Context.MODE_PRIVATE)
    private val dbFile = File(application.filesDir, "journal.db")
    private val core: JournalCore = JournalCore.open(dbFile.absolutePath)

    private val _uiState = MutableStateFlow(
        JournalUiState(
            themeMode = JournalThemeMode.fromKey(prefs.getString("theme", "night")),
            language = AppLanguage.fromCode(prefs.getString("language", "uk")),
        )
    )
    val uiState: StateFlow<JournalUiState> = _uiState.asStateFlow()

    init {
        refreshAll()
        checkForUpdates(manual = false)
    }

    fun deviceName(): String {
        val model = Build.MODEL?.trim().orEmpty()
        return if (model.isNotEmpty()) "Journal ($model)" else "Journal Android"
    }

    fun refreshAll() {
        viewModelScope.launch {
            val lang = _uiState.value.language.code
            val loaded = withContext(Dispatchers.IO) {
                runCatching {
                    Pair(core.listEntries(lang), core.listPeers(lang))
                }
            }
            loaded.onSuccess { (entries, peers) ->
                _uiState.update { it.copy(entries = entries, peers = peers) }
            }.onFailure { err ->
                postStatus(err.message ?: "Failed to load entries")
            }
        }
    }

    fun setSearchQuery(q: String) {
        _uiState.update { it.copy(searchQuery = q) }
    }

    fun openEntry(entry: FfiEntry) {
        _uiState.update {
            it.copy(
                selectedEntryId = entry.id,
                isEditing = false,
                draftTitle = entry.title,
                draftContent = entry.content,
                draftDateIso = entry.dateIso,
            )
        }
    }

    fun closeEntry() {
        _uiState.update { it.copy(selectedEntryId = null, isEditing = false) }
    }

    fun startNewEntry() {
        viewModelScope.launch {
            val lang = _uiState.value.language.code
            val res = withContext(Dispatchers.IO) {
                runCatching { core.createEntry("", "", null, lang) }
            }
            res.onSuccess { created ->
                val list = withContext(Dispatchers.IO) { core.listEntries(lang) }
                _uiState.update {
                    it.copy(
                        entries = list,
                        selectedEntryId = created.id,
                        isEditing = true,
                        draftTitle = "",
                        draftContent = "",
                        draftDateIso = created.dateIso,
                    )
                }
            }.onFailure { postStatus(it.message ?: "Could not create entry") }
        }
    }

    fun startEditActive() {
        val active = _uiState.value.activeEntry ?: return
        _uiState.update {
            it.copy(
                isEditing = true,
                draftTitle = active.title,
                draftContent = active.content,
                draftDateIso = active.dateIso,
            )
        }
    }

    fun cancelEdit() {
        val active = _uiState.value.activeEntry
        if (active != null && active.title.isBlank() && active.content.isBlank()) {
            deleteEntry(active.id)
        } else {
            _uiState.update { it.copy(isEditing = false) }
        }
    }

    fun updateDraftTitle(title: String) {
        _uiState.update { it.copy(draftTitle = title) }
    }

    fun updateDraftContent(content: String) {
        _uiState.update { it.copy(draftContent = content) }
    }

    fun appendDictatedText(spoken: String) {
        val cleaned = spoken.trim()
        if (cleaned.isEmpty()) return
        _uiState.update { state ->
            val sep = when {
                state.draftContent.isEmpty() -> ""
                state.draftContent.endsWith("\n") || state.draftContent.endsWith(" ") -> ""
                else -> " "
            }
            state.copy(draftContent = state.draftContent + sep + cleaned)
        }
    }

    fun saveDraft() {
        val state = _uiState.value
        val id = state.selectedEntryId ?: return
        val title = state.draftTitle
        val content = state.draftContent
        val dateIso = state.draftDateIso.ifBlank { core.nowIso8601() }
        val lang = state.language.code

        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    core.updateEntry(id, title, dateIso, content)
                    core.listEntries(lang)
                }
            }
            res.onSuccess { updatedList ->
                _uiState.update { it.copy(entries = updatedList, isEditing = false) }
            }.onFailure { postStatus(it.message ?: "Save failed") }
        }
    }

    fun deleteEntry(id: String) {
        val lang = _uiState.value.language.code
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    core.deleteEntry(id)
                    core.listEntries(lang)
                }
            }
            res.onSuccess { updatedList ->
                _uiState.update {
                    it.copy(
                        entries = updatedList,
                        selectedEntryId = null,
                        isEditing = false,
                    )
                }
            }.onFailure { postStatus(it.message ?: "Delete failed") }
        }
    }

    fun setTheme(mode: JournalThemeMode) {
        prefs.edit().putString("theme", mode.key).apply()
        _uiState.update { it.copy(themeMode = mode) }
    }

    fun setLanguage(lang: AppLanguage) {
        prefs.edit().putString("language", lang.code).apply()
        _uiState.update { it.copy(language = lang) }
        refreshAll()
    }

    fun setSyncSheetOpen(open: Boolean) {
        _uiState.update { it.copy(syncSheetOpen = open) }
        if (open) refreshAll()
    }

    fun setSettingsSheetOpen(open: Boolean) {
        _uiState.update { it.copy(settingsSheetOpen = open) }
    }

    fun pairWithQrUri(qrUri: String) {
        val trimmed = qrUri.trim()
        if (trimmed.isEmpty()) return
        val lang = _uiState.value.language.code
        _uiState.update { it.copy(busy = true) }

        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    val peer = core.pairWithQr(deviceName(), trimmed, lang)
                    val report = core.syncPeer(peer.peerId)
                    Triple(peer, report, Pair(core.listEntries(lang), core.listPeers(lang)))
                }
            }
            res.onSuccess { (peer, report, lists) ->
                _uiState.update {
                    it.copy(
                        busy = false,
                        entries = lists.first,
                        peers = lists.second,
                        statusMessage = "${peer.deviceName}: +${report.localAdded}, ~${report.localUpdated}, -${report.localDeleted}",
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(busy = false, statusMessage = err.message ?: "Pairing failed")
                }
            }
        }
    }

    fun syncWithPeer(peerId: String) {
        val lang = _uiState.value.language.code
        _uiState.update { it.copy(busy = true) }

        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    val report = core.syncPeer(peerId)
                    Triple(report, core.listEntries(lang), core.listPeers(lang))
                }
            }
            res.onSuccess { (report, entries, peers) ->
                _uiState.update {
                    it.copy(
                        busy = false,
                        entries = entries,
                        peers = peers,
                        statusMessage = "${report.peerName}: +${report.localAdded}, ~${report.localUpdated}, -${report.localDeleted}",
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(busy = false, statusMessage = err.message ?: "Sync failed")
                }
            }
        }
    }

    fun unpairPeer(peerId: String) {
        val lang = _uiState.value.language.code
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    core.unpairPeer(peerId)
                    core.listPeers(lang)
                }
            }
            res.onSuccess { peers ->
                _uiState.update { it.copy(peers = peers) }
            }.onFailure { err ->
                postStatus(err.message ?: "Unpair failed")
            }
        }
    }

    suspend fun buildExportPayload(isJson: Boolean): Result<String> = withContext(Dispatchers.IO) {
        runCatching {
            if (isJson) core.exportJson() else core.exportMarkdown()
        }
    }

    fun importBackupContent(content: String, isJson: Boolean) {
        val lang = _uiState.value.language.code
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    val stats = if (isJson) core.importJson(content) else core.importMarkdown(content)
                    Pair(stats, core.listEntries(lang))
                }
            }
            res.onSuccess { (stats, entries) ->
                _uiState.update {
                    it.copy(
                        entries = entries,
                        statusMessage = "+${stats.added} (${stats.skippedDuplicates} skipped)",
                    )
                }
            }.onFailure { err ->
                postStatus(err.message ?: "Import failed")
            }
        }
    }

    fun checkForUpdates(manual: Boolean) {
        val currentVersion = BuildConfig.VERSION_NAME
        val lang = _uiState.value.language
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.checkForUpdate(currentVersion) }
            }
            res.onSuccess { info ->
                if (info != null) {
                    _uiState.update {
                        it.copy(
                            availableUpdate = info,
                            updateDismissed = false,
                        )
                    }
                } else if (manual) {
                    postStatus(Strings.upToDate(currentVersion, lang))
                }
            }.onFailure { err ->
                if (manual) {
                    postStatus(err.message ?: "Update check failed")
                }
            }
        }
    }

    fun dismissUpdateBanner() {
        _uiState.update { it.copy(updateDismissed = true) }
    }

    fun startUpdateInstall() {
        val upd = _uiState.value.availableUpdate ?: return
        val filename = upd.apkFilename
        val url = upd.apkUrl
        val sha256 = upd.apkSha256

        if (filename.isNullOrBlank() || url.isNullOrBlank() || sha256.isNullOrBlank()) {
            _uiState.update { it.copy(pendingOpenUrl = upd.releaseUrl) }
            return
        }

        val updatesDir = File(getApplication<Application>().cacheDir, "updates")
        _uiState.update { it.copy(downloadingUpdate = true) }

        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    core.downloadVerifiedApk(
                        BuildConfig.VERSION_NAME,
                        filename,
                        url,
                        sha256,
                        upd.apkSize,
                        updatesDir.absolutePath,
                    )
                }
            }
            res.onSuccess { apkPath ->
                _uiState.update {
                    it.copy(
                        downloadingUpdate = false,
                        pendingApkInstallPath = apkPath,
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(
                        downloadingUpdate = false,
                        statusMessage = err.message ?: "APK download failed",
                    )
                }
            }
        }
    }

    fun consumePendingApkInstall() {
        _uiState.update { it.copy(pendingApkInstallPath = null) }
    }

    fun consumePendingOpenUrl() {
        _uiState.update { it.copy(pendingOpenUrl = null) }
    }

    fun postStatus(msg: String) {
        _uiState.update { it.copy(statusMessage = msg) }
    }

    fun clearStatus() {
        _uiState.update { it.copy(statusMessage = null) }
    }

    override fun onCleared() {
        core.close()
        super.onCleared()
    }
}
