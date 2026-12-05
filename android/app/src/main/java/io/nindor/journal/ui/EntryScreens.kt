package io.nindor.journal.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.Save
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Sync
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

@Composable
fun EntriesListScreen(
    state: JournalUiState,
    onSearchChange: (String) -> Unit,
    onSelectEntry: (FfiEntry) -> Unit,
    onNewEntry: () -> Unit,
    onOpenSync: () -> Unit,
    onOpenSettings: () -> Unit,
    onInstallUpdate: () -> Unit,
    onDismissUpdate: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val lang = state.language
    val filtered = state.filteredEntries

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
                    .padding(horizontal = 14.dp, vertical = 10.dp),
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

            // Search Island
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
                        EntryListCard(entry = entry, onClick = { onSelectEntry(entry) })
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
    onClick: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val hasTitle = entry.title.isNotBlank()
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
            Text(
                text = entry.dateYmd,
                fontFamily = LoraFontFamily,
                fontSize = 11.sp,
                color = pal.txtSecondary,
            )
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
            Text(
                text = entry.dateHuman,
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 15.sp,
                color = pal.txtPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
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
    }
}

@Composable
fun EntryDetailScreen(
    state: JournalUiState,
    onBack: () -> Unit,
    onStartEdit: () -> Unit,
    onSave: () -> Unit,
    onCancelEdit: () -> Unit,
    onDelete: (String) -> Unit,
    onTitleChange: (String) -> Unit,
    onContentChange: (String) -> Unit,
    onStartDictation: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val lang = state.language
    val entry = state.activeEntry ?: return
    var showDeleteConfirm by remember { mutableStateOf(false) }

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
            IconButton(onClick = { if (state.isEditing) onCancelEdit() else onBack() }) {
                Icon(
                    imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                    contentDescription = null,
                    tint = pal.txtPrimary,
                )
            }

            Text(
                text = entry.dateHuman,
                fontFamily = LoraFontFamily,
                fontSize = 13.sp,
                color = pal.txtSecondary,
                modifier = Modifier.weight(1f),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )

            if (state.isEditing) {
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
                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Save,
                        contentDescription = null,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(
                        text = Strings.save(lang),
                        fontFamily = LoraFontFamily,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 13.sp,
                    )
                }
            } else {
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

        // Main Editorial Island (centered 640dp max column for reading comfort)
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
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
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
