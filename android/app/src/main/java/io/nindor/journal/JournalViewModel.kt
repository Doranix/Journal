package io.nindor.journal

import android.app.Application
import android.content.Context
import android.os.Build
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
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
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.journal_ffi.FfiEntry
import uniffi.journal_ffi.FfiImportPreview
import uniffi.journal_ffi.FfiNotebookCount
import uniffi.journal_ffi.FfiPeer
import uniffi.journal_ffi.FfiSyncReport
import uniffi.journal_ffi.FfiTagCount
import uniffi.journal_ffi.FfiUpdateInfo
import uniffi.journal_ffi.JournalCore
import java.io.File
import java.time.YearMonth

sealed interface ExportScope {
    data object All : ExportScope
    data object Selected : ExportScope
    data class Notebook(val name: String) : ExportScope
    data class Tag(val name: String) : ExportScope
}

enum class ExportFormat(val ext: String, val mime: String, val label: String) {
    PDF("pdf", "application/pdf", "PDF (Lora)"),
    MARKDOWN("md", "text/markdown", "Markdown (.md)"),
    JSON("json", "application/json", "JSON (.json)"),
}

data class JournalUiState(
    val entries: List<FfiEntry> = emptyList(),
    val totalEntryCount: Int = 0,
    val defaultNotebookCount: Int = 0,
    val allEntriesDates: Set<String> = emptySet(),
    val tags: List<FfiTagCount> = emptyList(),
    val notebooks: List<FfiNotebookCount> = emptyList(),
    val peers: List<FfiPeer> = emptyList(),
    val lastSyncTime: String? = null,
    val searchQuery: String = "",
    val selectedTag: String? = null,
    val selectedNotebook: String? = null,
    val selectionMode: Boolean = false,
    val selectedIds: Set<String> = emptySet(),
    val calendarOpen: Boolean = false,
    val calYearMonth: YearMonth = YearMonth.now(),
    val selectedDayYmd: String? = null,
    val selectedEntryId: String? = null,
    val isEditing: Boolean = false,
    val isPreview: Boolean = false,
    val isDirty: Boolean = false,
    val draftTitle: String = "",
    val draftContent: TextFieldValue = TextFieldValue(""),
    val draftDateYmd: String = "",
    val draftTimeHms: String = "",
    val draftDateIso: String = "",
    val draftNotebook: String = "",
    val themeMode: JournalThemeMode = JournalThemeMode.NIGHT,
    val language: AppLanguage = AppLanguage.UK,
    val reminderEnabled: Boolean = false,
    val syncSheetOpen: Boolean = false,
    val settingsSheetOpen: Boolean = false,
    val exportSheetOpen: Boolean = false,
    val exportScope: ExportScope = ExportScope.All,
    val exportFormat: ExportFormat = ExportFormat.PDF,
    val importSheetOpen: Boolean = false,
    val importFilename: String? = null,
    val importPreview: FfiImportPreview? = null,
    val importTargetNotebook: String = "",
    val importExtraTag: String = "",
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
    private var autoSyncJob: Job? = null
    private var serverPollJob: Job? = null
    private var stagedImportBytes: ByteArray? = null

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

    /**
     * Called when Activity enters foreground: starts lightweight LAN listener so open Desktop
     * clients can push edits live, and triggers a fast silent sync with reachable peers.
     */
    fun onAppForeground() {
        viewModelScope.launch(Dispatchers.IO) {
            val hasPeers = runCatching { core.hasPairedPeers() }.getOrDefault(false)
            AutoSyncScheduler.sync(getApplication(), hasPeers)
            if (!hasPeers) return@launch
            runCatching { core.startForegroundSyncServer(deviceName()) }
            startServerEventPolling()
            runSilentSyncInternal()
        }
    }

    /**
     * Called when Activity leaves foreground: stops LAN listener immediately to save battery.
     */
    fun onAppBackground() {
        serverPollJob?.cancel()
        serverPollJob = null
        viewModelScope.launch(Dispatchers.IO) {
            runCatching { core.stopForegroundSyncServer() }
        }
    }

    private fun startServerEventPolling() {
        serverPollJob?.cancel()
        serverPollJob = viewModelScope.launch(Dispatchers.IO) {
            while (isActive) {
                delay(1500L)
                val lang = _uiState.value.language.code
                val events = runCatching { core.drainSyncServerEvents(lang) }.getOrDefault(emptyList())
                if (events.isNotEmpty()) {
                    handleSyncReports(events, showNoChangeToast = false)
                }
            }
        }
    }

    private fun scheduleAutoSync() {
        if (_uiState.value.peers.isEmpty()) return
        autoSyncJob?.cancel()
        autoSyncJob = viewModelScope.launch {
            delay(3000L)
            withContext(Dispatchers.IO) { runSilentSyncInternal() }
        }
    }

    private suspend fun runSilentSyncInternal() {
        if (_uiState.value.busy) return
        val lang = _uiState.value.language.code
        val reports = runCatching { core.syncAllPeersSilent(lang) }.getOrDefault(emptyList())
        if (reports.isNotEmpty()) {
            handleSyncReports(reports, showNoChangeToast = false)
        }
    }

    private fun handleSyncReports(reports: List<FfiSyncReport>, showNoChangeToast: Boolean) {
        val lang = _uiState.value.language
        var added = 0u
        var updated = 0u
        var deleted = 0u
        var remoteChanges = 0u
        var lastTime = ""
        var peerLabel = ""
        for (r in reports) {
            added += r.localAdded
            updated += r.localUpdated
            deleted += r.localDeleted
            remoteChanges += r.remoteAdded + r.remoteUpdated + r.remoteDeleted
            lastTime = r.syncedAtTime
            peerLabel = r.peerName
        }
        val total = added + updated + deleted + remoteChanges
        if (lastTime.isNotEmpty()) {
            _uiState.update { it.copy(lastSyncTime = lastTime) }
        }
        if (total > 0u) {
            postStatus("${Strings.syncedAt(lastTime, lang)}: $peerLabel (+$added, ~$updated, -$deleted)")
            refreshAll()
        } else if (showNoChangeToast && lastTime.isNotEmpty()) {
            postStatus("${Strings.syncedAt(lastTime, lang)} ($peerLabel)")
        }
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
                    val allEntries = core.listEntries(lang)
                    val allDates = allEntries.map { it.dateYmd }.toSet()
                    val totalCount = allEntries.size
                    val defaultNbCount = allEntries.count { it.notebook.isBlank() }
                    val notebooks = core.allNotebooks()
                    val effectiveNb =
                        if (nb != null && nb.isNotEmpty() && notebooks.none { it.name == nb }) null else nb
                    val visible = if (q.isBlank() && tag == null && effectiveNb == null) {
                        allEntries
                    } else {
                        core.searchEntries(q, tag, effectiveNb, lang)
                    }
                    val tags = core.allTags()
                    val peers = core.listPeers(lang)
                    listOf(visible, allDates, tags, notebooks, peers, effectiveNb, totalCount, defaultNbCount)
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
                val totalCount = res[6] as Int
                val defaultNbCount = res[7] as Int
                val latestTime = peers.mapNotNull { it.lastSyncedTime }.maxOrNull()
                _uiState.update {
                    it.copy(
                        entries = entries,
                        totalEntryCount = totalCount,
                        defaultNotebookCount = defaultNbCount,
                        allEntriesDates = allDates,
                        tags = tags,
                        notebooks = notebooks,
                        peers = peers,
                        lastSyncTime = latestTime ?: it.lastSyncTime,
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

    // --- Multi-select & batch operations (v4 #9) ---

    fun toggleSelectionMode() {
        _uiState.update { state ->
            val next = !state.selectionMode
            state.copy(selectionMode = next, selectedIds = if (next) state.selectedIds else emptySet())
        }
    }

    fun startSelectionWith(entryId: String) {
        _uiState.update { state ->
            state.copy(selectionMode = true, selectedIds = state.selectedIds + entryId)
        }
    }

    fun toggleSelectEntry(entryId: String) {
        _uiState.update { state ->
            val next = if (state.selectedIds.contains(entryId)) {
                state.selectedIds - entryId
            } else {
                state.selectedIds + entryId
            }
            state.copy(selectedIds = next, selectionMode = if (next.isEmpty()) false else state.selectionMode)
        }
    }

    fun selectAllFiltered() {
        _uiState.update { state ->
            state.copy(selectionMode = true, selectedIds = state.visibleEntries.map { it.id }.toSet())
        }
    }

    fun clearSelection() {
        _uiState.update { it.copy(selectionMode = false, selectedIds = emptySet()) }
    }

    fun batchMoveNotebook(notebook: String) {
        val ids = _uiState.value.selectedIds.toList()
        if (ids.isEmpty()) return
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { core.batchSetNotebook(ids, notebook) } }
            res.onSuccess {
                clearSelection()
                refreshAll()
                scheduleAutoSync()
            }.onFailure { postStatus(it.message ?: "Move failed") }
        }
    }

    fun batchPinSelected() {
        val state = _uiState.value
        val ids = state.selectedIds.toList()
        if (ids.isEmpty()) return
        val allPinned = ids.all { id -> state.entries.firstOrNull { it.id == id }?.isPinned == true }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { core.batchSetPinned(ids, !allPinned) } }
            res.onSuccess {
                clearSelection()
                refreshAll()
                scheduleAutoSync()
            }.onFailure { postStatus(it.message ?: "Pin update failed") }
        }
    }

    fun batchDeleteSelected() {
        val ids = _uiState.value.selectedIds.toList()
        if (ids.isEmpty()) return
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { core.batchDeleteEntries(ids) } }
            res.onSuccess {
                clearSelection()
                refreshAll()
                scheduleAutoSync()
            }.onFailure { postStatus(it.message ?: "Batch delete failed") }
        }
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
                draftContent = TextFieldValue(entry.content, TextRange(entry.content.length)),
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
                        draftContent = TextFieldValue(""),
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
                draftContent = TextFieldValue(active.content, TextRange(active.content.length)),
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
            res.onSuccess {
                refreshAll()
                scheduleAutoSync()
            }.onFailure { postStatus(it.message ?: "Failed to update pin") }
        }
    }

    suspend fun formatActiveEntryForClipboard(): String? = withContext(Dispatchers.IO) {
        val state = _uiState.value
        val id = state.selectedEntryId ?: return@withContext null
        runCatching { core.formatEntryClipboard(id, state.language.code) }.getOrNull()
    }

    fun cancelEdit() {
        autoSaveJob?.cancel()
        val active = _uiState.value.activeEntry
        if (active != null && active.title.isBlank() && active.content.isBlank()
            && _uiState.value.draftTitle.isBlank() && _uiState.value.draftContent.text.isBlank()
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

    fun updateDraftContent(value: TextFieldValue) {
        _uiState.update { state ->
            val changed = value.text != state.draftContent.text
            state.copy(draftContent = value, isDirty = state.isDirty || changed)
        }
        if (_uiState.value.isDirty) scheduleAutoSave()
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

    /**
     * Wraps or toggles Markdown syntax around the current `TextFieldValue.selection` using
     * the shared Unicode/UTF-16-safe Rust helper in `journal-core` (never overwrites selected text!).
     */
    fun applyMarkdownFormat(formatCode: String) {
        _uiState.update { state ->
            val cur = state.draftContent
            val wrapped = core.applyMarkdownWrap(
                cur.text,
                cur.selection.min.coerceAtLeast(0).toUInt(),
                cur.selection.max.coerceAtLeast(0).toUInt(),
                formatCode,
            )
            state.copy(
                draftContent = TextFieldValue(
                    text = wrapped.text,
                    selection = TextRange(wrapped.selStart.toInt(), wrapped.selEnd.toInt()),
                ),
                isDirty = true,
            )
        }
        scheduleAutoSave()
    }

    fun appendDictatedText(spoken: String) {
        val cleaned = spoken.trim()
        if (cleaned.isEmpty()) return
        _uiState.update { state ->
            val curText = state.draftContent.text
            val sep = when {
                curText.isEmpty() -> ""
                curText.endsWith("\n") || curText.endsWith(" ") -> ""
                else -> " "
            }
            val next = curText + sep + cleaned
            state.copy(
                draftContent = TextFieldValue(next, TextRange(next.length)),
                isDirty = true,
            )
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
                    state.draftContent.text,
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
            scheduleAutoSync()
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
            val res = withContext(Dispatchers.IO) { runCatching { core.deleteEntry(id) } }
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
                scheduleAutoSync()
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

    // --- Unified Export & Import Preview Sheets (v4 #7, #10, #11, #12) ---

    fun openExportSheet(overrideScope: ExportScope? = null) {
        _uiState.update { state ->
            val scope = overrideScope ?: when {
                state.selectedIds.isNotEmpty() -> ExportScope.Selected
                state.selectedTag != null -> ExportScope.Tag(state.selectedTag)
                state.selectedNotebook != null -> ExportScope.Notebook(state.selectedNotebook)
                else -> ExportScope.All
            }
            state.copy(settingsSheetOpen = false, exportSheetOpen = true, exportScope = scope)
        }
    }

    fun closeExportSheet() {
        _uiState.update { it.copy(exportSheetOpen = false) }
    }

    fun setExportScope(scope: ExportScope) {
        _uiState.update { it.copy(exportScope = scope) }
    }

    fun setExportFormat(format: ExportFormat) {
        _uiState.update { it.copy(exportFormat = format) }
    }

    fun resolvedExportCount(): Int {
        val s = _uiState.value
        return when (val scope = s.exportScope) {
            ExportScope.All -> s.totalEntryCount
            ExportScope.Selected -> s.selectedIds.size
            is ExportScope.Notebook -> if (scope.name.isEmpty()) {
                s.defaultNotebookCount
            } else {
                s.notebooks.firstOrNull { it.name == scope.name }?.count?.toInt() ?: 0
            }
            is ExportScope.Tag -> s.tags.firstOrNull { it.tag == scope.name }?.count?.toInt() ?: 0
        }
    }

    fun suggestedExportFilename(): String {
        val s = _uiState.value
        val label = when (val scope = s.exportScope) {
            ExportScope.All -> "journal"
            ExportScope.Selected -> "selected"
            is ExportScope.Notebook -> scope.name.ifBlank { Strings.defaultNotebook(s.language) }
            is ExportScope.Tag -> scope.name
        }
        return core.suggestedExportFilename(label, s.exportFormat.ext)
    }

    suspend fun buildScopedExportText(): Result<String> = withContext(Dispatchers.IO) {
        val s = _uiState.value
        val (ids, nb, tag) = exportFilterTriple(s)
        runCatching {
            when (s.exportFormat) {
                ExportFormat.JSON -> core.exportEntriesJson(ids, nb, tag)
                ExportFormat.MARKDOWN -> core.exportEntriesMarkdown(ids, nb, tag)
                ExportFormat.PDF -> ""
            }
        }
    }

    suspend fun buildScopedPdfBytes(context: Context): Result<ByteArray> = withContext(Dispatchers.IO) {
        val s = _uiState.value
        val (ids, nb, tag) = exportFilterTriple(s)
        val coverTitle = when (val scope = s.exportScope) {
            ExportScope.All -> Strings.appTitle(s.language)
            ExportScope.Selected -> Strings.appTitle(s.language)
            is ExportScope.Notebook -> scope.name.ifBlank { Strings.defaultNotebook(s.language) }
            is ExportScope.Tag -> "#${scope.name}"
        }
        runCatching {
            val regular = context.resources.openRawResource(R.font.lora_regular).use { it.readBytes() }
            val bold = context.resources.openRawResource(R.font.lora_bold).use { it.readBytes() }
            val italic = context.resources.openRawResource(R.font.lora_italic).use { it.readBytes() }
            val boldItalic = context.resources.openRawResource(R.font.lora_bold_italic).use { it.readBytes() }
            core.exportEntriesPdfBytes(
                coverTitle,
                s.language.code,
                ids,
                nb,
                tag,
                regular,
                bold,
                italic,
                boldItalic,
            )
        }
    }

    private fun exportFilterTriple(s: JournalUiState): Triple<List<String>?, String?, String?> =
        when (val scope = s.exportScope) {
            ExportScope.All -> Triple(null, null, null)
            ExportScope.Selected -> Triple(s.selectedIds.toList(), null, null)
            is ExportScope.Notebook -> Triple(null, scope.name, null)
            is ExportScope.Tag -> Triple(null, null, scope.name)
        }

    fun openImportSheet() {
        _uiState.update { it.copy(settingsSheetOpen = false, importSheetOpen = true) }
    }

    fun closeImportSheet() {
        stagedImportBytes = null
        _uiState.update {
            it.copy(
                importSheetOpen = false,
                importFilename = null,
                importPreview = null,
                importTargetNotebook = "",
                importExtraTag = "",
            )
        }
    }

    fun setImportTargetNotebook(nb: String) {
        _uiState.update { it.copy(importTargetNotebook = nb) }
    }

    fun setImportExtraTag(tag: String) {
        _uiState.update { it.copy(importExtraTag = tag) }
    }

    fun stageImportFile(filename: String, bytes: ByteArray) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.previewImportBytes(filename, bytes) }
            }
            res.onSuccess { preview ->
                stagedImportBytes = bytes
                _uiState.update {
                    it.copy(
                        importSheetOpen = true,
                        importFilename = filename,
                        importPreview = preview,
                    )
                }
            }.onFailure { err ->
                postStatus(err.message ?: "Import parse failed")
            }
        }
    }

    fun confirmStagedImport() {
        val filename = _uiState.value.importFilename ?: return
        val bytes = stagedImportBytes ?: return
        val targetNb = _uiState.value.importTargetNotebook.trim().ifEmpty { null }
        val extraTag = _uiState.value.importExtraTag.trim().ifEmpty { null }
        closeImportSheet()

        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.importAutoBytesWithOptions(filename, bytes, targetNb, extraTag) }
            }
            res.onSuccess { stats ->
                postStatus("+${stats.added} (${stats.skippedDuplicates} skipped)")
                refreshAll()
                scheduleAutoSync()
            }.onFailure { err ->
                postStatus(err.message ?: "Import failed")
            }
        }
    }

    // --- LAN Pairing & Manual Sync ---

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
                    val report = core.syncPeer(peer.peerId, lang)
                    AutoSyncScheduler.sync(getApplication(), true)
                    runCatching { core.startForegroundSyncServer(deviceName()) }
                    Pair(peer, report)
                }
            }
            res.onSuccess { (peer, report) ->
                val conflictSuffix = if (report.localConflicts > 0u) " (!${report.localConflicts})" else ""
                val summary = "${peer.deviceName} · ${report.syncedAtTime}: +${report.localAdded}, ~${report.localUpdated}, -${report.localDeleted}$conflictSuffix"
                _uiState.update {
                    it.copy(
                        busy = false,
                        lastSyncTime = report.syncedAtTime,
                        syncBannerMessage = summary,
                        syncBannerIsError = false,
                        statusMessage = summary,
                    )
                }
                startServerEventPolling()
                refreshAll()
            }.onFailure { err ->
                val msg = err.message ?: "Pairing failed"
                _uiState.update {
                    it.copy(busy = false, syncBannerMessage = msg, syncBannerIsError = true)
                }
            }
        }
    }

    fun syncWithPeer(peerId: String) {
        val lang = _uiState.value.language.code
        _uiState.update {
            it.copy(busy = true, syncBannerMessage = null, syncBannerIsError = false)
        }

        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { core.syncPeer(peerId, lang) }
            }
            res.onSuccess { report ->
                val conflictSuffix = if (report.localConflicts > 0u) " (!${report.localConflicts})" else ""
                val summary = "${report.peerName} · ${report.syncedAtTime}: +${report.localAdded}, ~${report.localUpdated}, -${report.localDeleted}$conflictSuffix"
                _uiState.update {
                    it.copy(
                        busy = false,
                        lastSyncTime = report.syncedAtTime,
                        syncBannerMessage = summary,
                        syncBannerIsError = false,
                        statusMessage = summary,
                    )
                }
                refreshAll()
            }.onFailure { err ->
                val msg = err.message ?: "Sync failed"
                _uiState.update {
                    it.copy(busy = false, syncBannerMessage = msg, syncBannerIsError = true)
                }
            }
        }
    }

    fun unpairPeer(peerId: String) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching {
                    core.unpairPeer(peerId)
                    val stillPaired = core.hasPairedPeers()
                    AutoSyncScheduler.sync(getApplication(), stillPaired)
                    if (!stillPaired) core.stopForegroundSyncServer()
                }
            }
            res.onSuccess { refreshAll() }
                .onFailure { err -> postStatus(err.message ?: "Unpair failed") }
        }
    }

    // --- Auto-Updates ---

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
        autoSyncJob?.cancel()
        serverPollJob?.cancel()
        core.stopForegroundSyncServer()
        core.close()
        super.onCleared()
    }
}
