package io.nindor.journal

import android.app.Application
import android.content.Context
import android.os.Build
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import io.nindor.journal.theme.JournalThemeMode
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.journal_ffi.FfiEntry
import uniffi.journal_ffi.FfiNotebookCount
import uniffi.journal_ffi.FfiPeer
import uniffi.journal_ffi.FfiTagCount
import uniffi.journal_ffi.FfiUpdateInfo
import uniffi.journal_ffi.JournalCore
import java.io.File
import java.time.YearMonth

data class JournalUiState(
    val entries: List<FfiEntry> = emptyList(),
    val allEntriesDates: Set<String> = emptySet(),
    val tags: List<FfiTagCount> = emptyList(),
    val notebooks: List<FfiNotebookCount> = emptyList(),
    val peers: List<FfiPeer> = emptyList(),
    val searchQuery: String = "",
    val selectedTag: String? = null,
    val selectedNotebook: String? = null,
    val calendarOpen: Boolean = false,
    val calYearMonth: YearMonth = YearMonth.now(),
    val selectedDayYmd: String? = null,
    val selectedEntryId: String? = null,
    val isEditing: Boolean = false,
    val isPreview: Boolean = false,
    val isDirty: Boolean = false,
    val draftTitle: String = "",
    val draftContent: String = "",
    val draftDateYmd: String = "",
    val draftTimeHms: String = "",
    val draftDateIso: String = "",
    val draftNotebook: String = "",
    val themeMode: JournalThemeMode = JournalThemeMode.NIGHT,
    val language: AppLanguage = AppLanguage.UK,
    val reminderEnabled: Boolean = false,
    val syncSheetOpen: Boolean = false,
    val settingsSheetOpen: Boolean = false,
    val busy: Boolean = false,
    val syncBannerMessage: String? = null,
    val syncBannerIsError: Boolean = false,
    val availableUpdate: FfiUpdateInfo? = null,
    val updateDismissed: Boolean = false,
    val downloadingUpdate: Boolean = false,
    val pendingApkInstallPath: String? = null,
    val pendingOpenUrl: String? = null,
    val pendingAutoDictate: Boolean = false,
    val statusMessage: String? = null,
) {
    val activeEntry: FfiEntry?
        get() = entries.firstOrNull { it.id == selectedEntryId }

    val visibleEntries: List<FfiEntry>
        get() {
            val day = selectedDayYmd ?: return entries
            return entries.filter { it.dateYmd == day }
        }
}

class JournalViewModel(application: Application) : AndroidViewModel(application) {
    private val prefs = application.getSharedPreferences("journal_prefs", Context.MODE_PRIVATE)
    private val dbFile = File(application.filesDir, "journal.db")
    private val core: JournalCore = JournalCore.open(dbFile.absolutePath)
    private var autoSaveJob: Job? = null

    private val _uiState = MutableStateFlow(
        JournalUiState(
            themeMode = JournalThemeMode.fromKey(prefs.getString("theme", "night")),
            language = AppLanguage.fromCode(prefs.getString("language", "uk")),
            reminderEnabled = prefs.getBoolean("reminder_enabled", false),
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
            val state = _uiState.value
            val lang = state.language.code
            val q = state.searchQuery
            val tag = state.selectedTag
            val nb = state.selectedNotebook
            val loaded = withContext(Dispatchers.IO) {
                runCatching {
                    val allDates = core.listEntries(lang).map { it.dateYmd }.toSet()
                    val notebooks = core.allNotebooks()
                    val effectiveNb = if (nb != null && nb.isNotEmpty() && notebooks.none { it.name == nb }) {
                        null
                    } else {
                        nb
                    }
                    val visible = if (q.isBlank() && tag == null && effectiveNb == null) {
                        core.listEntries(lang)
                    } else {
                        core.searchEntries(q, tag, effectiveNb, lang)
                    }
                    val tags = core.allTags()
                    val peers = core.listPeers(lang)
                    listOf(visible, allDates, tags, notebooks, peers, effectiveNb)
                }
            }
            loaded.onSuccess { res ->
                @Suppress("UNCHECKED_CAST")
                val entries = res[0] as List<FfiEntry>
                @Suppress("UNCHECKED_CAST")
                val allDates = res[1] as Set<String>
                @Suppress("UNCHECKED_CAST")
                val tags = res[2] as List<FfiTagCount>
                @Suppress("UNCHECKED_CAST")
                val notebooks = res[3] as List<FfiNotebookCount>
                @Suppress("UNCHECKED_CAST")
                val peers = res[4] as List<FfiPeer>
                val effectiveNb = res[5] as String?
                _uiState.update {
                    it.copy(
                        entries = entries,
                        allEntriesDates = allDates,
                        tags = tags,
                        notebooks = notebooks,
                        peers = peers,
                        selectedNotebook = effectiveNb,
                    )
                }
            }.onFailure { err ->
                postStatus(err.message ?: "Failed to load entries")
            }
        }
    }

    fun setSearchQuery(q: String) {
        _uiState.update { it.copy(searchQuery = q) }
        refreshAll()
    }

    fun toggleTagFilter(tag: String?) {
        _uiState.update { state ->
            val next = if (tag != null && state.selectedTag == tag) null else tag
            state.copy(selectedTag = next)
        }
        refreshAll()
    }

    fun selectNotebookFilter(notebook: String?) {
        _uiState.update { it.copy(selectedNotebook = notebook) }
        refreshAll()
    }

    fun toggleCalendar() {
        _uiState.update { it.copy(calendarOpen = !it.calendarOpen) }
    }

    fun prevCalendarMonth() {
        _uiState.update { it.copy(calYearMonth = it.calYearMonth.minusMonths(1)) }
    }

    fun nextCalendarMonth() {
        _uiState.update { it.copy(calYearMonth = it.calYearMonth.plusMonths(1)) }
    }

    fun selectCalendarDay(ymd: String?) {
        _uiState.update { state ->
            val next = if (ymd != null && state.selectedDayYmd == ymd) null else ymd
            state.copy(selectedDayYmd = next)
        }
    }

    fun openEntry(entry: FfiEntry) {
        autoSaveJob?.cancel()
        _uiState.update {
            it.copy(
                selectedEntryId = entry.id,
                isEditing = false,
                isPreview = false,
                isDirty = false,
                draftTitle = entry.title,
                draftContent = entry.content,
                draftDateYmd = entry.dateYmd,
                draftTimeHms = entry.timeHms,
                draftDateIso = entry.dateIso,
                draftNotebook = entry.notebook,
            )
        }
    }

    fun closeEntry() {
        autoSaveJob?.cancel()
        _uiState.update {
            it.copy(selectedEntryId = null, isEditing = false, isPreview = false, isDirty = false)
        }
    }

    fun handleQuickAction(action: String?) {
        when (action) {
            QUICK_ACTION_NEW -> startNewEntry(autoDictate = false)
            QUICK_ACTION_DICTATE -> startNewEntry(autoDictate = true)
        }
    }

    fun consumeAutoDictate() {
        _uiState.update { it.copy(pendingAutoDictate = false) }
    }

    fun startNewEntry(autoDictate: Boolean = false) {
        autoSaveJob?.cancel()
        viewModelScope.launch {
            val lang = _uiState.value.language.code
            val initialNotebook = _uiState.value.selectedNotebook
            val res = withContext(Dispatchers.IO) {
                runCatching { core.createEntry("", "", null, initialNotebook, lang) }
            }
            res.onSuccess { created ->
                _uiState.update {
                    it.copy(
                        selectedEntryId = created.id,
                        isEditing = true,
                        isPreview = false,
                        isDirty = false,
                        draftTitle = "",
                        draftContent = "",
                        draftDateYmd = created.dateYmd,
                        draftTimeHms = created.timeHms,
                        draftDateIso = created.dateIso,
                        draftNotebook = created.notebook,
                        pendingAutoDictate = autoDictate,
                    )
                }
                refreshAll()
            }.onFailure { postStatus(it.message ?: "Could not create entry") }
        }
    }

    fun startEditActive() {
        val active = _uiState.value.activeEntry ?: return
        _uiState.update {
            it.copy(
                isEditing = true,
                isPreview = false,
                isDirty = false,
                draftTitle = active.title,
                draftContent = active.content,
                draftDateYmd = active.dateYmd,
                draftTimeHms = active.timeHms,
                draftDateIso = active.dateIso,
                draftNotebook = active.notebook,
            )
        }
    }

    fun togglePreview() {
        _uiState.update { it.copy(isPreview = !it.isPreview) }
    }

    fun togglePinActive() {
        val active = _uiState.value.activeEntry ?: return
        val nextPin = !active.isPinned
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.setEntryPinned(active.id, nextPin) }
            }
            res.onSuccess { refreshAll() }
                .onFailure { postStatus(it.message ?: "Failed to update pin") }
        }
    }

    fun cancelEdit() {
        autoSaveJob?.cancel()
        val active = _uiState.value.activeEntry
        if (active != null && active.title.isBlank() && active.content.isBlank()
            && _uiState.value.draftTitle.isBlank() && _uiState.value.draftContent.isBlank()
        ) {
            deleteEntry(active.id)
        } else {
            _uiState.update { it.copy(isEditing = false, isPreview = false, isDirty = false) }
        }
    }

    fun updateDraftTitle(title: String) {
        _uiState.update { it.copy(draftTitle = title, isDirty = true) }
        scheduleAutoSave()
    }

    fun updateDraftContent(content: String) {
        _uiState.update { it.copy(draftContent = content, isDirty = true) }
        scheduleAutoSave()
    }

    fun updateDraftDateYmd(ymd: String) {
        _uiState.update { it.copy(draftDateYmd = ymd, isDirty = true) }
        scheduleAutoSave()
    }

    fun updateDraftTimeHms(hms: String) {
        _uiState.update { it.copy(draftTimeHms = hms, isDirty = true) }
        scheduleAutoSave()
    }

    fun updateDraftNotebook(notebook: String) {
        _uiState.update { it.copy(draftNotebook = notebook, isDirty = true) }
        scheduleAutoSave()
    }

    fun insertMarkdownSnippet(snippet: String) {
        _uiState.update { state ->
            val prefix = if (state.draftContent.isEmpty() || state.draftContent.endsWith("\n")) "" else "\n"
            state.copy(draftContent = state.draftContent + prefix + snippet, isDirty = true)
        }
        scheduleAutoSave()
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
            state.copy(draftContent = state.draftContent + sep + cleaned, isDirty = true)
        }
        scheduleAutoSave()
    }

    private fun scheduleAutoSave() {
        autoSaveJob?.cancel()
        autoSaveJob = viewModelScope.launch {
            delay(2500L)
            if (_uiState.value.isEditing && _uiState.value.isDirty) {
                persistDraft(exitEdit = false)
            }
        }
    }

    fun saveDraft(exitEdit: Boolean = true) {
        autoSaveJob?.cancel()
        viewModelScope.launch {
            persistDraft(exitEdit = exitEdit)
        }
    }

    private suspend fun persistDraft(exitEdit: Boolean) {
        val state = _uiState.value
        val id = state.selectedEntryId ?: return
        val composedDate = composeDateIso(state.draftDateYmd, state.draftTimeHms, state.draftDateIso)
        val res = withContext(Dispatchers.IO) {
            runCatching {
                core.updateEntry(
                    id,
                    state.draftTitle,
                    composedDate,
                    state.draftContent,
                    state.draftNotebook,
                )
            }
        }
        res.onSuccess {
            _uiState.update {
                it.copy(
                    isEditing = if (exitEdit) false else it.isEditing,
                    isPreview = if (exitEdit) false else it.isPreview,
                    isDirty = false,
                    draftDateIso = composedDate,
                )
            }
            refreshAll()
        }.onFailure { postStatus(it.message ?: "Save failed") }
    }

    private fun composeDateIso(ymd: String, hms: String, fallbackIso: String): String {
        val cleanDate = ymd.trim()
        val cleanTime = hms.trim().ifBlank { "00:00:00" }
        val offset = Regex("([+-]\\d{2}:\\d{2}|Z)$").find(fallbackIso)?.value ?: ""
        return if (Regex("^\\d{4}-\\d{2}-\\d{2}$").matches(cleanDate)) {
            if (offset.isNotEmpty() && Regex("^\\d{2}:\\d{2}(:\\d{2})?$").matches(cleanTime)) {
                val fullTime = if (cleanTime.length == 5) "$cleanTime:00" else cleanTime
                "${cleanDate}T${fullTime}$offset"
            } else {
                "$cleanDate $cleanTime"
            }
        } else {
            fallbackIso.ifBlank { core.nowIso8601() }
        }
    }

    fun deleteEntry(id: String) {
        autoSaveJob?.cancel()
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.deleteEntry(id) }
            }
            res.onSuccess {
                _uiState.update {
                    it.copy(
                        selectedEntryId = null,
                        isEditing = false,
                        isPreview = false,
                        isDirty = false,
                    )
                }
                refreshAll()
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

    fun setReminderEnabled(enabled: Boolean) {
        prefs.edit().putBoolean("reminder_enabled", enabled).apply()
        ReminderScheduler.sync(getApplication(), enabled)
        _uiState.update { it.copy(reminderEnabled = enabled) }
    }

    fun setSyncSheetOpen(open: Boolean) {
        _uiState.update {
            it.copy(
                syncSheetOpen = open,
                syncBannerMessage = if (open) it.syncBannerMessage else null,
            )
        }
        if (open) refreshAll()
    }

    fun setSettingsSheetOpen(open: Boolean) {
        _uiState.update { it.copy(settingsSheetOpen = open) }
    }

    fun pairWithQrUri(qrUri: String) {
        val trimmed = qrUri.trim()
        if (trimmed.isEmpty()) return
        val lang = _uiState.value.language.code
        _uiState.update {
            it.copy(busy = true, syncBannerMessage = null, syncBannerIsError = false)
        }

        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    val peer = core.pairWithQr(deviceName(), trimmed, lang)
                    val report = core.syncPeer(peer.peerId)
                    Pair(peer, report)
                }
            }
            res.onSuccess { (peer, report) ->
                val conflictSuffix = if (report.localConflicts > 0u) " (!${report.localConflicts})" else ""
                val summary = "${peer.deviceName}: +${report.localAdded}, ~${report.localUpdated}, -${report.localDeleted}$conflictSuffix"
                _uiState.update {
                    it.copy(
                        busy = false,
                        syncBannerMessage = summary,
                        syncBannerIsError = false,
                        statusMessage = summary,
                    )
                }
                refreshAll()
            }.onFailure { err ->
                val msg = err.message ?: "Pairing failed"
                _uiState.update {
                    it.copy(
                        busy = false,
                        syncBannerMessage = msg,
                        syncBannerIsError = true,
                    )
                }
            }
        }
    }

    fun syncWithPeer(peerId: String) {
        _uiState.update {
            it.copy(busy = true, syncBannerMessage = null, syncBannerIsError = false)
        }

        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.syncPeer(peerId) }
            }
            res.onSuccess { report ->
                val conflictSuffix = if (report.localConflicts > 0u) " (!${report.localConflicts})" else ""
                val summary = "${report.peerName}: +${report.localAdded}, ~${report.localUpdated}, -${report.localDeleted}$conflictSuffix"
                _uiState.update {
                    it.copy(
                        busy = false,
                        syncBannerMessage = summary,
                        syncBannerIsError = false,
                        statusMessage = summary,
                    )
                }
                refreshAll()
            }.onFailure { err ->
                val msg = err.message ?: "Sync failed"
                _uiState.update {
                    it.copy(
                        busy = false,
                        syncBannerMessage = msg,
                        syncBannerIsError = true,
                    )
                }
            }
        }
    }

    fun unpairPeer(peerId: String) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.unpairPeer(peerId) }
            }
            res.onSuccess { refreshAll() }
                .onFailure { err -> postStatus(err.message ?: "Unpair failed") }
        }
    }

    suspend fun buildExportPayload(isJson: Boolean): Result<String> = withContext(Dispatchers.IO) {
        runCatching {
            if (isJson) core.exportJson() else core.exportMarkdown()
        }
    }

    suspend fun buildPdfExportBytes(context: Context): Result<ByteArray> = withContext(Dispatchers.IO) {
        runCatching {
            val lang = _uiState.value.language
            val regular = context.resources.openRawResource(R.font.lora_regular).use { it.readBytes() }
            val bold = context.resources.openRawResource(R.font.lora_bold).use { it.readBytes() }
            val italic = context.resources.openRawResource(R.font.lora_italic).use { it.readBytes() }
            val boldItalic = context.resources.openRawResource(R.font.lora_bold_italic).use { it.readBytes() }
            core.exportPdfBytes(
                Strings.appTitle(lang),
                lang.code,
                regular,
                bold,
                italic,
                boldItalic,
            )
        }
    }

    fun importAutoBackup(filename: String, bytes: ByteArray) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.importAutoBytes(filename, bytes) }
            }
            res.onSuccess { stats ->
                _uiState.update {
                    it.copy(statusMessage = "+${stats.added} (${stats.skippedDuplicates} skipped)")
                }
                refreshAll()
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
                        it.copy(availableUpdate = info, updateDismissed = false)
                    }
                } else if (manual) {
                    postStatus(Strings.upToDate(currentVersion, lang))
                }
            }.onFailure { err ->
                if (manual) postStatus(err.message ?: "Update check failed")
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
                    it.copy(downloadingUpdate = false, pendingApkInstallPath = apkPath)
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
        autoSaveJob?.cancel()
        core.close()
        super.onCleared()
    }
}
