package io.nindor.journal.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.ChevronLeft
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.PushPin
import androidx.compose.material.icons.rounded.Save
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.Visibility
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedButton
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
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.nindor.journal.AppLanguage
import io.nindor.journal.JournalUiState
import io.nindor.journal.Strings
import io.nindor.journal.theme.LocalJournalPalette
import io.nindor.journal.theme.LoraFontFamily
import uniffi.journal_ffi.FfiEntry
import uniffi.journal_ffi.FfiUpdateInfo
import java.time.LocalDate
import java.time.YearMonth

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
    onNewEntry: () -> Unit,
    onOpenSync: () -> Unit,
    onOpenSettings: () -> Unit,
    onInstallUpdate: () -> Unit,
    onDismissUpdate: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val lang = state.language
    val filtered = state.visibleEntries

    Box(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            // Floating Top Island
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(Brush.linearGradient(listOf(pal.islandStart, pal.islandEnd)))
                    .border(1.dp, pal.borderSubtle, RoundedCornerShape(14.dp))
                    .padding(horizontal = 14.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = Strings.appTitle(lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 20.sp,
                    color = pal.txtPrimary,
                    modifier = Modifier.weight(1f),
                )

                IconButton(onClick = onToggleCalendar) {
                    Icon(
                        imageVector = Icons.Rounded.CalendarMonth,
                        contentDescription = null,
                        tint = if (state.calendarOpen || state.selectedDayYmd != null) pal.accentSolid else pal.txtSecondary,
                    )
                }

                Box {
                    IconButton(onClick = onOpenSync) {
                        Icon(
                            imageVector = Icons.Rounded.Sync,
                            contentDescription = Strings.syncTitle(lang),
                            tint = if (state.peers.isNotEmpty()) pal.accentSolid else pal.txtSecondary,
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
                    )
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

            // Optional Lightweight Notebook Switcher (zero clutter until a 2nd notebook exists)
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
                        EntryListCard(
                            entry = entry,
                            showNotebookBadge = state.selectedNotebook == null,
                            onClick = { onSelectEntry(entry) },
                        )
                    }
                }
            }
        }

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

@Composable
private fun FilterPill(
    label: String,
    active: Boolean,
    onClick: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(99.dp))
            .background(if (active) pal.accentSoft else pal.cardStart)
            .border(
                width = 1.dp,
                color = if (active) pal.accentSolid else pal.borderSubtle,
                shape = RoundedCornerShape(99.dp),
            )
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 5.dp),
    ) {
        Text(
            text = label,
            fontFamily = LoraFontFamily,
            fontWeight = if (active) FontWeight.SemiBold else FontWeight.Normal,
            fontSize = 12.sp,
            color = if (active) pal.accentSolid else pal.txtSecondary,
        )
    }
}

@Composable
private fun CalendarIslandCard(
    yearMonth: YearMonth,
    selectedDayYmd: String?,
    entryDates: Set<String>,
    lang: AppLanguage,
    onPrevMonth: () -> Unit,
    onNextMonth: () -> Unit,
    onSelectDay: (String?) -> Unit,
) {
    val pal = LocalJournalPalette.current
    val firstDay = yearMonth.atDay(1)
    val leadingBlanks = (firstDay.dayOfWeek.value - 1).coerceIn(0, 6)
    val daysInMonth = yearMonth.lengthOfMonth()
    val todayYmd = LocalDate.now().toString()

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(Brush.linearGradient(listOf(pal.islandStart, pal.islandEnd)))
            .border(1.dp, pal.borderSubtle, RoundedCornerShape(14.dp))
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = onPrevMonth, modifier = Modifier.size(30.dp)) {
                Icon(Icons.Rounded.ChevronLeft, contentDescription = null, tint = pal.txtPrimary)
            }
            Text(
                text = "${yearMonth.year}-${yearMonth.monthValue.toString().padStart(2, '0')}",
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 14.sp,
                color = pal.txtPrimary,
                textAlign = TextAlign.Center,
                modifier = Modifier.weight(1f),
            )
            if (selectedDayYmd != null) {
                TextButton(
                    onClick = { onSelectDay(null) },
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 0.dp),
                ) {
                    Text(
                        Strings.allEntries(lang),
                        fontFamily = LoraFontFamily,
                        fontSize = 11.sp,
                        color = pal.accentSolid,
                    )
                }
            }
            IconButton(onClick = onNextMonth, modifier = Modifier.size(30.dp)) {
                Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = pal.txtPrimary)
            }
        }

        Row(modifier = Modifier.fillMaxWidth()) {
            for (wd in Strings.weekdaysShort(lang)) {
                Text(
                    text = wd,
                    fontFamily = LoraFontFamily,
                    fontSize = 11.sp,
                    color = pal.txtSecondary,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.weight(1f),
                )
            }
        }

        val totalCells = leadingBlanks + daysInMonth
        val rows = (totalCells + 6) / 7
        for (r in 0 until rows) {
            Row(modifier = Modifier.fillMaxWidth()) {
                for (c in 0 until 7) {
                    val cellIdx = r * 7 + c
                    val dayNum = cellIdx - leadingBlanks + 1
                    if (dayNum < 1 || dayNum > daysInMonth) {
                        Spacer(modifier = Modifier.weight(1f).height(34.dp))
                    } else {
                        val ymd = yearMonth.atDay(dayNum).toString()
                        val hasEntry = entryDates.contains(ymd)
                        val selected = selectedDayYmd == ymd
                        val isToday = todayYmd == ymd

                        Column(
                            modifier = Modifier
                                .weight(1f)
                                .height(34.dp)
                                .clip(RoundedCornerShape(8.dp))
                                .background(
                                    when {
                                        selected -> pal.accentSolid
                                        isToday -> pal.accentSoft
                                        else -> pal.islandStart.copy(alpha = 0f)
                                    }
                                )
                                .clickable { onSelectDay(ymd) },
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.Center,
                        ) {
                            Text(
                                text = dayNum.toString(),
                                fontFamily = LoraFontFamily,
                                fontWeight = if (selected || isToday) FontWeight.SemiBold else FontWeight.Normal,
                                fontSize = 12.sp,
                                color = if (selected) pal.txtInverse else pal.txtPrimary,
                            )
                            if (hasEntry) {
                                Box(
                                    modifier = Modifier
                                        .size(4.dp)
                                        .clip(CircleShape)
                                        .background(if (selected) pal.txtInverse else pal.accentSolid),
                                )
                            }
                        }
                    }
                }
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
            imageVector = Icons.Rounded.Download,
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

@Composable
private fun EntryListCard(
    entry: FfiEntry,
    showNotebookBadge: Boolean,
    onClick: () -> Unit,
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

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(Brush.linearGradient(listOf(pal.cardStart, pal.cardEnd)))
            .border(1.dp, pal.borderSubtle, RoundedCornerShape(12.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 12.dp),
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
                        imageVector = Icons.Rounded.PushPin,
                        contentDescription = null,
                        tint = pal.accentSolid,
                        modifier = Modifier.size(14.dp),
                    )
                }
            }
            Text(
                text = entry.title.trim(),
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 16.sp,
                color = pal.txtPrimary,
                maxLines = 1,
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
                        imageVector = Icons.Rounded.PushPin,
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

@Composable
fun EntryDetailScreen(
    state: JournalUiState,
    onBack: () -> Unit,
    onStartEdit: () -> Unit,
    onTogglePreview: () -> Unit,
    onTogglePin: () -> Unit,
    onSave: () -> Unit,
    onCancelEdit: () -> Unit,
    onDelete: (String) -> Unit,
    onTitleChange: (String) -> Unit,
    onContentChange: (String) -> Unit,
    onDateYmdChange: (String) -> Unit,
    onTimeHmsChange: (String) -> Unit,
    onNotebookChange: (String) -> Unit,
    onInsertMarkdown: (String) -> Unit,
    onSelectTag: (String) -> Unit,
    onSelectNotebook: (String) -> Unit,
    onStartDictation: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val lang = state.language
    val entry = state.activeEntry ?: return
    var showDeleteConfirm by remember { mutableStateOf(false) }
    var showUnsavedDialog by remember { mutableStateOf(false) }

    val handleBack: () -> Unit = {
        if (state.isEditing && state.isDirty) {
            showUnsavedDialog = true
        } else if (state.isEditing) {
            onCancelEdit()
        } else {
            onBack()
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .imePadding()
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        // Top Action Bar Island
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(14.dp))
                .background(Brush.linearGradient(listOf(pal.islandStart, pal.islandEnd)))
                .border(1.dp, pal.borderSubtle, RoundedCornerShape(14.dp))
                .padding(horizontal = 6.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = handleBack) {
                Icon(
                    imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                    contentDescription = null,
                    tint = pal.txtPrimary,
                )
            }

            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = entry.dateHuman,
                    fontFamily = LoraFontFamily,
                    fontSize = 13.sp,
                    color = pal.txtSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (state.isEditing && !state.isDirty) {
                    Text(
                        text = Strings.autoSaved(lang),
                        fontFamily = LoraFontFamily,
                        fontSize = 10.sp,
                        color = pal.statusSuccess,
                    )
                }
            }

            if (state.isEditing) {
                IconButton(onClick = onTogglePreview) {
                    Icon(
                        imageVector = if (state.isPreview) Icons.Rounded.VisibilityOff else Icons.Rounded.Visibility,
                        contentDescription = Strings.preview(lang),
                        tint = if (state.isPreview) pal.accentSolid else pal.txtSecondary,
                    )
                }
                IconButton(onClick = onStartDictation) {
                    Icon(
                        imageVector = Icons.Rounded.Mic,
                        contentDescription = Strings.dictate(lang),
                        tint = pal.accentSolid,
                    )
                }
                Button(
                    onClick = onSave,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = pal.accentSolid,
                        contentColor = pal.txtInverse,
                    ),
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Save,
                        contentDescription = null,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(Modifier.width(5.dp))
                    Text(
                        text = Strings.save(lang),
                        fontFamily = LoraFontFamily,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 12.sp,
                    )
                }
            } else {
                IconButton(onClick = onTogglePin) {
                    Icon(
                        imageVector = Icons.Rounded.PushPin,
                        contentDescription = Strings.pin(lang),
                        tint = if (entry.isPinned) pal.accentSolid else pal.txtSecondary,
                    )
                }
                IconButton(onClick = onStartEdit) {
                    Icon(
                        imageVector = Icons.Rounded.Edit,
                        contentDescription = Strings.edit(lang),
                        tint = pal.accentSolid,
                    )
                }
                IconButton(onClick = { showDeleteConfirm = true }) {
                    Icon(
                        imageVector = Icons.Rounded.Delete,
                        contentDescription = Strings.delete(lang),
                        tint = pal.statusError,
                    )
                }
            }
        }

        // Main Editorial Island (centered 640dp max column)
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .clip(RoundedCornerShape(14.dp))
                .background(Brush.linearGradient(listOf(pal.islandStart, pal.islandEnd)))
                .border(1.dp, pal.borderSubtle, RoundedCornerShape(14.dp))
                .padding(horizontal = 18.dp, vertical = 16.dp),
            contentAlignment = Alignment.TopCenter,
        ) {
            if (state.isEditing) {
                Column(
                    modifier = Modifier
                        .widthIn(max = 680.dp)
                        .fillMaxSize(),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    // Date & Time ISO-8601 editors
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        CompactDateField(
                            value = state.draftDateYmd,
                            placeholder = "YYYY-MM-DD",
                            onValueChange = onDateYmdChange,
                            modifier = Modifier.weight(1f),
                        )
                        CompactDateField(
                            value = state.draftTimeHms,
                            placeholder = "HH:MM:SS",
                            onValueChange = onTimeHmsChange,
                            modifier = Modifier.weight(1f),
                        )
                    }

                    // Optional Lightweight Notebook field + quick chips
                    CompactDateField(
                        value = state.draftNotebook,
                        placeholder = Strings.notebookPlaceholder(lang),
                        onValueChange = onNotebookChange,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    if (state.notebooks.isNotEmpty()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            FilterPill(
                                label = Strings.defaultNotebook(lang),
                                active = state.draftNotebook.isBlank(),
                                onClick = { onNotebookChange("") },
                            )
                            for (nb in state.notebooks) {
                                FilterPill(
                                    label = nb.name,
                                    active = state.draftNotebook.trim() == nb.name,
                                    onClick = { onNotebookChange(nb.name) },
                                )
                            }
                        }
                    }

                    // Title field
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(10.dp))
                            .background(pal.bgInput)
                            .border(1.dp, pal.borderSubtle, RoundedCornerShape(10.dp))
                            .padding(horizontal = 12.dp, vertical = 10.dp),
                    ) {
                        if (state.draftTitle.isEmpty()) {
                            Text(
                                text = Strings.titlePlaceholder(lang),
                                fontFamily = LoraFontFamily,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 20.sp,
                                color = pal.txtSecondary,
                            )
                        }
                        BasicTextField(
                            value = state.draftTitle,
                            onValueChange = onTitleChange,
                            singleLine = true,
                            textStyle = TextStyle(
                                fontFamily = LoraFontFamily,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 20.sp,
                                color = pal.txtPrimary,
                            ),
                            cursorBrush = SolidColor(pal.accentSolid),
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }

                    if (state.isPreview) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f)
                                .verticalScroll(rememberScrollState()),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            MarkdownEditorialBody(text = state.draftContent)
                        }
                    } else {
                        // Markdown Quick Formatting Toolbar
                        val fmtItems = listOf(
                            "H1" to "# ",
                            "H2" to "## ",
                            "B" to "**bold**",
                            "I" to "*italic*",
                            ">" to "> ",
                            "•" to "- ",
                            "[ ]" to "- [ ] ",
                        )
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            for ((label, snippet) in fmtItems) {
                                Box(
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(8.dp))
                                        .background(pal.cardStart)
                                        .border(1.dp, pal.borderSubtle, RoundedCornerShape(8.dp))
                                        .clickable { onInsertMarkdown(snippet) }
                                        .padding(horizontal = 10.dp, vertical = 5.dp),
                                ) {
                                    Text(
                                        text = label,
                                        fontFamily = LoraFontFamily,
                                        fontWeight = FontWeight.SemiBold,
                                        fontSize = 12.sp,
                                        color = pal.txtPrimary,
                                    )
                                }
                            }
                        }

                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f)
                                .clip(RoundedCornerShape(11.dp))
                                .background(pal.bgInput)
                                .border(1.dp, pal.borderSubtle, RoundedCornerShape(11.dp))
                                .padding(14.dp)
                                .verticalScroll(rememberScrollState()),
                        ) {
                            if (state.draftContent.isEmpty()) {
                                Text(
                                    text = Strings.contentPlaceholder(lang),
                                    fontFamily = LoraFontFamily,
                                    fontSize = 17.sp,
                                    lineHeight = 28.sp,
                                    color = pal.txtSecondary,
                                )
                            }
                            BasicTextField(
                                value = state.draftContent,
                                onValueChange = onContentChange,
                                textStyle = TextStyle(
                                    fontFamily = LoraFontFamily,
                                    fontSize = 17.sp,
                                    lineHeight = 28.sp,
                                    color = pal.txtPrimary,
                                ),
                                cursorBrush = SolidColor(pal.accentSolid),
                                modifier = Modifier.fillMaxSize(),
                            )
                        }
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        OutlinedButton(
                            onClick = onStartDictation,
                            border = BorderStroke(1.dp, pal.accentSolid),
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Mic,
                                contentDescription = null,
                                tint = pal.accentSolid,
                                modifier = Modifier.size(16.dp),
                            )
                            Spacer(Modifier.width(6.dp))
                            Text(
                                text = Strings.dictate(lang),
                                fontFamily = LoraFontFamily,
                                fontSize = 13.sp,
                                color = pal.accentSolid,
                            )
                        }
                        Spacer(Modifier.weight(1f))
                        Text(
                            text = entry.dateIso,
                            fontFamily = LoraFontFamily,
                            fontSize = 11.sp,
                            color = pal.txtSecondary,
                        )
                    }
                }
            } else {
                Column(
                    modifier = Modifier
                        .widthIn(max = 640.dp)
                        .fillMaxWidth()
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    val heading = entry.title.trim().ifEmpty { entry.dateHuman }
                    Text(
                        text = heading,
                        fontFamily = LoraFontFamily,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 26.sp,
                        lineHeight = 34.sp,
                        color = pal.txtPrimary,
                    )
                    if (entry.title.isNotBlank()) {
                        Text(
                            text = entry.dateHuman,
                            fontFamily = LoraFontFamily,
                            fontSize = 12.sp,
                            color = pal.accentSolid,
                        )
                    }
                    if (entry.notebook.isNotBlank() || entry.tags.isNotEmpty()) {
                        Row(
                            modifier = Modifier.horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            if (entry.notebook.isNotBlank()) {
                                FilterPill(
                                    label = "${Strings.notebookLabel(lang)} · ${entry.notebook}",
                                    active = false,
                                    onClick = {
                                        onSelectNotebook(entry.notebook)
                                        onBack()
                                    },
                                )
                            }
                            for (t in entry.tags) {
                                FilterPill(
                                    label = "#$t",
                                    active = true,
                                    onClick = {
                                        onSelectTag(t)
                                        onBack()
                                    },
                                )
                            }
                        }
                    }
                    HorizontalDivider(color = pal.borderSubtle)
                    MarkdownEditorialBody(text = entry.content)
                    Spacer(Modifier.height(24.dp))
                }
            }
        }
    }

    if (showDeleteConfirm) {
        AlertDialog(
            onDismissRequest = { showDeleteConfirm = false },
            containerColor = pal.islandStart,
            titleContentColor = pal.txtPrimary,
            textContentColor = pal.txtSecondary,
            title = {
                Text(
                    text = Strings.deleteConfirmTitle(lang),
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
                        showDeleteConfirm = false
                        onDelete(entry.id)
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = pal.statusError),
                ) {
                    Text(Strings.delete(lang), fontFamily = LoraFontFamily)
                }
            },
            dismissButton = {
                TextButton(onClick = { showDeleteConfirm = false }) {
                    Text(Strings.cancel(lang), fontFamily = LoraFontFamily, color = pal.txtSecondary)
                }
            },
        )
    }

    if (showUnsavedDialog) {
        AlertDialog(
            onDismissRequest = { showUnsavedDialog = false },
            containerColor = pal.islandStart,
            titleContentColor = pal.txtPrimary,
            textContentColor = pal.txtSecondary,
            title = {
                Text(
                    text = Strings.unsavedTitle(lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                )
            },
            text = {
                Text(
                    text = Strings.unsavedBody(lang),
                    fontFamily = LoraFontFamily,
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        showUnsavedDialog = false
                        onSave()
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = pal.accentSolid,
                        contentColor = pal.txtInverse,
                    ),
                ) {
                    Text(Strings.save(lang), fontFamily = LoraFontFamily)
                }
            },
            dismissButton = {
                TextButton(
                    onClick = {
                        showUnsavedDialog = false
                        onCancelEdit()
                    }
                ) {
                    Text(Strings.discard(lang), fontFamily = LoraFontFamily, color = pal.statusError)
                }
            },
        )
    }
}

@Composable
private fun CompactDateField(
    value: String,
    placeholder: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalJournalPalette.current
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(8.dp))
            .background(pal.bgInput)
            .border(1.dp, pal.borderSubtle, RoundedCornerShape(8.dp))
            .padding(horizontal = 10.dp, vertical = 7.dp),
    ) {
        if (value.isEmpty()) {
            Text(
                text = placeholder,
                fontFamily = LoraFontFamily,
                fontSize = 12.sp,
                color = pal.txtSecondary,
            )
        }
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            singleLine = true,
            textStyle = TextStyle(
                fontFamily = LoraFontFamily,
                fontSize = 12.sp,
                color = pal.txtPrimary,
            ),
            cursorBrush = SolidColor(pal.accentSolid),
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun MarkdownEditorialBody(text: String) {
    val pal = LocalJournalPalette.current
    val lines = remember(text) { text.lines() }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (rawLine in lines) {
            val trimmed = rawLine.trim()
            when {
                trimmed.isEmpty() -> Spacer(Modifier.height(4.dp))
                trimmed.startsWith("### ") -> Text(
                    text = trimmed.removePrefix("### "),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 19.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                )
                trimmed.startsWith("## ") -> Text(
                    text = trimmed.removePrefix("## "),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 21.sp,
                    lineHeight = 30.sp,
                    color = pal.txtPrimary,
                )
                trimmed.startsWith("# ") -> Text(
                    text = trimmed.removePrefix("# "),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.Bold,
                    fontSize = 23.sp,
                    lineHeight = 32.sp,
                    color = pal.txtPrimary,
                )
                trimmed.startsWith("> ") -> Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(pal.accentSoft, RoundedCornerShape(8.dp))
                        .padding(horizontal = 12.dp, vertical = 8.dp),
                ) {
                    Text(
                        text = formatInlineMarkdown(trimmed.removePrefix("> ")),
                        fontFamily = LoraFontFamily,
                        fontStyle = FontStyle.Italic,
                        fontSize = 16.sp,
                        lineHeight = 26.sp,
                        color = pal.txtPrimary,
                    )
                }
                trimmed.startsWith("- [x] ") || trimmed.startsWith("- [X] ") -> Text(
                    text = formatInlineMarkdown("☑ " + trimmed.drop(6)),
                    fontFamily = LoraFontFamily,
                    fontSize = 17.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                    modifier = Modifier.padding(start = 8.dp),
                )
                trimmed.startsWith("- [ ] ") -> Text(
                    text = formatInlineMarkdown("☐ " + trimmed.drop(6)),
                    fontFamily = LoraFontFamily,
                    fontSize = 17.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                    modifier = Modifier.padding(start = 8.dp),
                )
                trimmed.startsWith("- ") || trimmed.startsWith("* ") -> Text(
                    text = formatInlineMarkdown("• " + trimmed.drop(2)),
                    fontFamily = LoraFontFamily,
                    fontSize = 17.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                    modifier = Modifier.padding(start = 8.dp),
                )
                else -> Text(
                    text = formatInlineMarkdown(rawLine),
                    fontFamily = LoraFontFamily,
                    fontSize = 17.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                )
            }
        }
    }
}

private fun formatInlineMarkdown(input: String) = buildAnnotatedString {
    var i = 0
    while (i < input.length) {
        if (input.startsWith("**", i)) {
            val end = input.indexOf("**", i + 2)
            if (end != -1) {
                withStyle(SpanStyle(fontWeight = FontWeight.Bold)) {
                    append(input.substring(i + 2, end))
                }
                i = end + 2
                continue
            }
        }
        if (input[i] == '*' && !input.startsWith("**", i)) {
            val end = input.indexOf('*', i + 1)
            if (end != -1 && end > i + 1) {
                withStyle(SpanStyle(fontStyle = FontStyle.Italic)) {
                    append(input.substring(i + 1, end))
                }
                i = end + 1
                continue
            }
        }
        append(input[i])
        i++
    }
}
