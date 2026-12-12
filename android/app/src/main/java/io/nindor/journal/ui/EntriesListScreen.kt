package io.nindor.journal.ui

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.nindor.journal.AppLanguage
import io.nindor.journal.JournalUiState
import io.nindor.journal.Strings
import io.nindor.journal.theme.LocalJournalPalette
import io.nindor.journal.theme.LoraFontFamily
import uniffi.journal_ffi.FfiEntry
import uniffi.journal_ffi.FfiUpdateInfo

@Composable
fun EntriesListScreen(
    state: JournalUiState,
    onSearchChange: (String) -> Unit,
    onToggleTag: (String?) -> Unit,
    onSelectNotebook: (String?) -> Unit,
    onToggleCalendar: () -> Unit,
    onPrevMonth: () -> Unit,
    onNextMonth: () -> Unit,
    onSelectDay: (String?) -> Unit,
    onSelectEntry: (FfiEntry) -> Unit,
    onToggleSelectionMode: () -> Unit,
    onLongPressEntry: (String) -> Unit,
    onToggleSelectEntry: (String) -> Unit,
    onSelectAllFiltered: () -> Unit,
    onClearSelection: () -> Unit,
    onBatchExport: () -> Unit,
    onBatchMoveNotebook: (String) -> Unit,
    onBatchPin: () -> Unit,
    onBatchDelete: () -> Unit,
    onQuickExportFiltered: () -> Unit,
    onNewEntry: () -> Unit,
    onOpenSync: () -> Unit,
    onOpenSettings: () -> Unit,
    onInstallUpdate: () -> Unit,
    onDismissUpdate: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val lang = state.language
    val filtered = state.visibleEntries
    var showBatchDeleteConfirm by remember { mutableStateOf(false) }
    var showBatchMoveDialog by remember { mutableStateOf(false) }
    var moveNotebookInput by remember { mutableStateOf("") }

    Box(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            // Floating Top Island (normal header OR quiet batch selection bar)
            if (state.selectionMode) {
                SelectionTopBar(
                    selectedCount = state.selectedIds.size,
                    lang = lang,
                    onClose = onClearSelection,
                    onSelectAll = onSelectAllFiltered,
                    onExport = onBatchExport,
                    onMove = {
                        moveNotebookInput = ""
                        showBatchMoveDialog = true
                    },
                    onPin = onBatchPin,
                    onDelete = { showBatchDeleteConfirm = true },
                )
            } else {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .background(Brush.linearGradient(listOf(pal.islandStart, pal.islandEnd)))
                        .border(1.dp, pal.borderSubtle, RoundedCornerShape(14.dp))
                        .padding(horizontal = 14.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = Strings.appTitle(lang),
                            fontFamily = LoraFontFamily,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 20.sp,
                            color = pal.txtPrimary,
                        )
                        val syncTime = state.lastSyncTime
                        if (!syncTime.isNullOrBlank()) {
                            Text(
                                text = Strings.syncedAt(syncTime, lang),
                                fontFamily = LoraFontFamily,
                                fontSize = 11.sp,
                                color = pal.txtSecondary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }

                    IconButton(onClick = onToggleSelectionMode) {
                        Icon(
                            imageVector = JournalIcons.SelectBox,
                            contentDescription = null,
                            tint = pal.txtSecondary,
                            modifier = Modifier.size(20.dp),
                        )
                    }

                    IconButton(onClick = onToggleCalendar) {
                        Icon(
                            imageVector = JournalIcons.Calendar,
                            contentDescription = null,
                            tint = if (state.calendarOpen || state.selectedDayYmd != null) pal.accentSolid else pal.txtSecondary,
                            modifier = Modifier.size(20.dp),
                        )
                    }

                    Box {
                        IconButton(onClick = onOpenSync) {
                            Icon(
                                imageVector = JournalIcons.Sync,
                                contentDescription = Strings.syncTitle(lang),
                                tint = if (state.peers.isNotEmpty()) pal.accentSolid else pal.txtSecondary,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        if (state.peers.isNotEmpty()) {
                            Box(
                                modifier = Modifier
                                    .size(8.dp)
                                    .align(Alignment.TopEnd)
                                    .padding(top = 2.dp, end = 2.dp)
                                    .clip(CircleShape)
                                    .background(pal.statusSuccess),
                            )
                        }
                    }

                    IconButton(onClick = onOpenSettings) {
                        Icon(
                            imageVector = Icons.Rounded.Settings,
                            contentDescription = Strings.settingsTitle(lang),
                            tint = pal.txtSecondary,
                            modifier = Modifier.size(21.dp),
                        )
                    }
                }
            }

            // Optional Update Banner
            val upd = state.availableUpdate
            if (upd != null && (!state.updateDismissed || state.downloadingUpdate)) {
                UpdateBannerCard(
                    update = upd,
                    lang = lang,
                    downloading = state.downloadingUpdate,
                    onInstall = onInstallUpdate,
                    onDismiss = onDismissUpdate,
                )
            }

            // FTS5 Search Island
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .background(pal.bgInput)
                    .border(1.dp, pal.borderSubtle, RoundedCornerShape(12.dp))
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    imageVector = Icons.Rounded.Search,
                    contentDescription = null,
                    tint = pal.txtSecondary,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(Modifier.width(8.dp))
                Box(modifier = Modifier.weight(1f)) {
                    if (state.searchQuery.isEmpty()) {
                        Text(
                            text = Strings.searchPlaceholder(lang),
                            fontFamily = LoraFontFamily,
                            fontSize = 14.sp,
                            color = pal.txtSecondary,
                        )
                    }
                    BasicTextField(
                        value = state.searchQuery,
                        onValueChange = onSearchChange,
                        singleLine = true,
                        textStyle = TextStyle(
                            fontFamily = LoraFontFamily,
                            fontSize = 14.sp,
                            color = pal.txtPrimary,
                        ),
                        cursorBrush = SolidColor(pal.accentSolid),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                if (state.searchQuery.isNotEmpty()) {
                    Icon(
                        imageVector = Icons.Rounded.Close,
                        contentDescription = null,
                        tint = pal.txtSecondary,
                        modifier = Modifier
                            .size(18.dp)
                            .clickable { onSearchChange("") },
                    )
                }
            }

            // Optional Monthly Calendar Filter (calm dot rhythm, zero streaks)
            if (state.calendarOpen) {
                CalendarIslandCard(
                    yearMonth = state.calYearMonth,
                    selectedDayYmd = state.selectedDayYmd,
                    entryDates = state.allEntriesDates,
                    lang = lang,
                    onPrevMonth = onPrevMonth,
                    onNextMonth = onNextMonth,
                    onSelectDay = onSelectDay,
                )
            }

            // Optional Lightweight Notebook Switcher
            if (state.notebooks.isNotEmpty() || state.selectedNotebook != null) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    FilterPill(
                        label = Strings.allNotebooks(lang),
                        active = state.selectedNotebook == null,
                        onClick = { onSelectNotebook(null) },
                    )
                    FilterPill(
                        label = Strings.defaultNotebook(lang),
                        active = state.selectedNotebook == "",
                        onClick = { onSelectNotebook("") },
                    )
                    for (nb in state.notebooks) {
                        FilterPill(
                            label = "${nb.name} (${nb.count})",
                            active = state.selectedNotebook == nb.name,
                            onClick = { onSelectNotebook(nb.name) },
                        )
                    }
                    if (state.selectedNotebook != null) {
                        FilterPill(
                            label = Strings.exportTitle(lang),
                            active = false,
                            onClick = onQuickExportFiltered,
                        )
                    }
                }
            }

            // Optional #Tag Filter Bar (only visible when tags exist)
            if (state.tags.isNotEmpty() || state.selectedDayYmd != null) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (state.selectedDayYmd != null) {
                        FilterPill(
                            label = "${state.selectedDayYmd} ×",
                            active = true,
                            onClick = { onSelectDay(null) },
                        )
                    }
                    for (tc in state.tags.take(12)) {
                        val active = state.selectedTag == tc.tag
                        FilterPill(
                            label = "#${tc.tag} (${tc.count})",
                            active = active,
                            onClick = { onToggleTag(tc.tag) },
                        )
                    }
                    if (state.selectedTag != null) {
                        FilterPill(
                            label = "${Strings.exportTitle(lang)} #${state.selectedTag}",
                            active = false,
                            onClick = onQuickExportFiltered,
                        )
                    }
                }
            }

            // Entries List
            if (filtered.isEmpty()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = Strings.noEntries(lang),
                        fontFamily = LoraFontFamily,
                        fontSize = 15.sp,
                        color = pal.txtSecondary,
                        modifier = Modifier.padding(24.dp),
                    )
                }
            } else {
                LazyColumn(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    contentPadding = PaddingValues(bottom = 84.dp),
                    verticalArrangement = Arrangement.spacedBy(9.dp),
                ) {
                    items(filtered, key = { it.id }) { entry ->
                        val isSelected = state.selectedIds.contains(entry.id)
                        EntryListCard(
                            entry = entry,
                            showNotebookBadge = state.selectedNotebook == null,
                            selectionMode = state.selectionMode,
                            selected = isSelected,
                            onClick = {
                                if (state.selectionMode) {
                                    onToggleSelectEntry(entry.id)
                                } else {
                                    onSelectEntry(entry)
                                }
                            },
                            onLongClick = {
                                if (state.selectionMode) {
                                    onToggleSelectEntry(entry.id)
                                } else {
                                    onLongPressEntry(entry.id)
                                }
                            },
                        )
                    }
                }
            }
        }

        if (!state.selectionMode) {
            FloatingActionButton(
                onClick = onNewEntry,
                containerColor = pal.accentSolid,
                contentColor = pal.txtInverse,
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(20.dp),
            ) {
                Icon(
                    imageVector = Icons.Rounded.Add,
                    contentDescription = Strings.newEntry(lang),
                )
            }
        }
    }

    if (showBatchDeleteConfirm) {
        AlertDialog(
            onDismissRequest = { showBatchDeleteConfirm = false },
            containerColor = pal.islandStart,
            titleContentColor = pal.txtPrimary,
            textContentColor = pal.txtSecondary,
            title = {
                Text(
                    text = "${Strings.delete(lang)} (${state.selectedIds.size})?",
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                )
            },
            text = {
                Text(
                    text = Strings.deleteConfirmBody(lang),
                    fontFamily = LoraFontFamily,
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        showBatchDeleteConfirm = false
                        onBatchDelete()
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = pal.statusError),
                ) {
                    Text(Strings.delete(lang), fontFamily = LoraFontFamily)
                }
            },
            dismissButton = {
                TextButton(onClick = { showBatchDeleteConfirm = false }) {
                    Text(Strings.cancel(lang), fontFamily = LoraFontFamily, color = pal.txtSecondary)
                }
            },
        )
    }

    if (showBatchMoveDialog) {
        AlertDialog(
            onDismissRequest = { showBatchMoveDialog = false },
            containerColor = pal.islandStart,
            titleContentColor = pal.txtPrimary,
            textContentColor = pal.txtSecondary,
            title = {
                Text(
                    text = Strings.moveNotebook(lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                )
            },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    CompactInputField(
                        value = moveNotebookInput,
                        placeholder = Strings.notebookPlaceholder(lang),
                        onValueChange = { moveNotebookInput = it },
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        FilterPill(
                            label = Strings.defaultNotebook(lang),
                            active = moveNotebookInput.isBlank(),
                            onClick = { moveNotebookInput = "" },
                        )
                        for (nb in state.notebooks) {
                            FilterPill(
                                label = nb.name,
                                active = moveNotebookInput.trim() == nb.name,
                                onClick = { moveNotebookInput = nb.name },
                            )
                        }
                    }
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        showBatchMoveDialog = false
                        onBatchMoveNotebook(moveNotebookInput.trim())
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = pal.accentSolid,
                        contentColor = pal.txtInverse,
                    ),
                ) {
                    Text(Strings.moveNotebook(lang), fontFamily = LoraFontFamily)
                }
            },
            dismissButton = {
                TextButton(onClick = { showBatchMoveDialog = false }) {
                    Text(Strings.cancel(lang), fontFamily = LoraFontFamily, color = pal.txtSecondary)
                }
            },
        )
    }
}

@Composable
private fun SelectionTopBar(
    selectedCount: Int,
    lang: AppLanguage,
    onClose: () -> Unit,
    onSelectAll: () -> Unit,
    onExport: () -> Unit,
    onMove: () -> Unit,
    onPin: () -> Unit,
    onDelete: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val hasSelection = selectedCount > 0

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(Brush.linearGradient(listOf(pal.cardSelectedStart, pal.cardSelectedEnd)))
            .border(1.dp, pal.accentSolid, RoundedCornerShape(14.dp))
            .padding(horizontal = 8.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = onClose, modifier = Modifier.size(36.dp)) {
                Icon(Icons.Rounded.Close, contentDescription = null, tint = pal.txtPrimary)
            }
            Text(
                text = Strings.selectedCount(selectedCount, lang),
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 15.sp,
                color = pal.txtPrimary,
                modifier = Modifier.weight(1f),
            )
            TextButton(onClick = onSelectAll) {
                Text(
                    text = Strings.selectAll(lang),
                    fontFamily = LoraFontFamily,
                    fontSize = 12.sp,
                    color = pal.accentSolid,
                )
            }
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 4.dp, vertical = 2.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            FilterPill(
                label = Strings.exportTitle(lang),
                active = hasSelection,
                onClick = { if (hasSelection) onExport() },
            )
            FilterPill(
                label = Strings.moveNotebook(lang),
                active = false,
                onClick = { if (hasSelection) onMove() },
            )
            FilterPill(
                label = Strings.pin(lang),
                active = false,
                onClick = { if (hasSelection) onPin() },
            )
            IconButton(
                onClick = { if (hasSelection) onDelete() },
                enabled = hasSelection,
                modifier = Modifier.size(34.dp),
            ) {
                Icon(
                    imageVector = Icons.Rounded.Delete,
                    contentDescription = Strings.delete(lang),
                    tint = if (hasSelection) pal.statusError else pal.txtSecondary,
                    modifier = Modifier.size(19.dp),
                )
            }
        }
    }
}

@Composable
private fun UpdateBannerCard(
    update: FfiUpdateInfo,
    lang: AppLanguage,
    downloading: Boolean,
    onInstall: () -> Unit,
    onDismiss: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(Brush.linearGradient(listOf(pal.cardSelectedStart, pal.cardSelectedEnd)))
            .border(1.dp, pal.accentSolid, RoundedCornerShape(12.dp))
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Icon(
            imageVector = JournalIcons.Download,
            contentDescription = null,
            tint = pal.accentSolid,
            modifier = Modifier.size(18.dp),
        )
        Text(
            text = Strings.updateAvailable(update.latestVersion, lang),
            fontFamily = LoraFontFamily,
            fontWeight = FontWeight.SemiBold,
            fontSize = 13.sp,
            color = pal.txtPrimary,
            modifier = Modifier.weight(1f),
        )
        if (downloading) {
            CircularProgressIndicator(
                modifier = Modifier.size(20.dp),
                strokeWidth = 2.dp,
                color = pal.accentSolid,
            )
        } else {
            Button(
                onClick = onInstall,
                colors = ButtonDefaults.buttonColors(
                    containerColor = pal.accentSolid,
                    contentColor = pal.txtInverse,
                ),
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp),
            ) {
                Text(
                    text = Strings.updateNow(lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 12.sp,
                )
            }
            TextButton(onClick = onDismiss) {
                Text(
                    text = Strings.later(lang),
                    fontFamily = LoraFontFamily,
                    fontSize = 12.sp,
                    color = pal.txtSecondary,
                )
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun EntryListCard(
    entry: FfiEntry,
    showNotebookBadge: Boolean,
    selectionMode: Boolean,
    selected: Boolean,
    onClick: () -> Unit,
    onLongClick: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val hasTitle = entry.title.isNotBlank()
    val nbBadge = if (showNotebookBadge && entry.notebook.isNotBlank()) " · ${entry.notebook}" else ""
    val snippet = remember(entry.content) {
        entry.content
            .lineSequence()
            .map { it.trim() }
            .filter { it.isNotEmpty() }
            .joinToString(" ")
            .replace(Regex("[#*`>]"), "")
            .take(110)
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(
                Brush.linearGradient(
                    if (selected) listOf(pal.cardSelectedStart, pal.cardSelectedEnd)
                    else listOf(pal.cardStart, pal.cardEnd)
                )
            )
            .border(
                width = if (selected) 1.5.dp else 1.dp,
                color = if (selected) pal.accentSolid else pal.borderSubtle,
                shape = RoundedCornerShape(12.dp),
            )
            .combinedClickable(onClick = onClick, onLongClick = onLongClick)
            .padding(horizontal = 14.dp, vertical = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.Top,
    ) {
        if (selectionMode) {
            Box(
                modifier = Modifier
                    .padding(top = 2.dp)
                    .size(20.dp)
                    .clip(RoundedCornerShape(6.dp))
                    .background(if (selected) pal.accentSolid else pal.bgInput)
                    .border(
                        width = 1.dp,
                        color = if (selected) pal.accentSolid else pal.borderMain,
                        shape = RoundedCornerShape(6.dp),
                    ),
                contentAlignment = Alignment.Center,
            ) {
                if (selected) {
                    Icon(
                        imageVector = Icons.Rounded.Check,
                        contentDescription = null,
                        tint = pal.txtInverse,
                        modifier = Modifier.size(14.dp),
                    )
                }
            }
        }

        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            if (hasTitle) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        text = entry.dateYmd + nbBadge,
                        fontFamily = LoraFontFamily,
                        fontSize = 11.sp,
                        color = pal.txtSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (entry.isPinned) {
                        Icon(
                            imageVector = JournalIcons.Pin,
                            contentDescription = null,
                            tint = pal.accentSolid,
                            modifier = Modifier.size(14.dp),
                        )
                    }
                }
                // Up to 2 wrapped lines so long series titles ("… - день 4") stay readable (#6).
                Text(
                    text = entry.title.trim(),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 16.sp,
                    lineHeight = 22.sp,
                    color = pal.txtPrimary,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            } else {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        text = entry.dateHuman + nbBadge,
                        fontFamily = LoraFontFamily,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 15.sp,
                        color = pal.txtPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (entry.isPinned) {
                        Icon(
                            imageVector = JournalIcons.Pin,
                            contentDescription = null,
                            tint = pal.accentSolid,
                            modifier = Modifier.size(14.dp),
                        )
                    }
                }
            }

            if (snippet.isNotEmpty()) {
                Text(
                    text = snippet,
                    fontFamily = LoraFontFamily,
                    fontSize = 13.sp,
                    lineHeight = 19.sp,
                    color = pal.txtSecondary,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            if (entry.tags.isNotEmpty()) {
                Text(
                    text = entry.tags.joinToString(" ") { "#$it" },
                    fontFamily = LoraFontFamily,
                    fontSize = 11.sp,
                    color = pal.accentSolid,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}
