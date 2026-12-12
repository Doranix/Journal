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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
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
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.nindor.journal.JournalUiState
import io.nindor.journal.Strings
import io.nindor.journal.theme.LocalJournalPalette
import io.nindor.journal.theme.LoraFontFamily

@Composable
fun EntryDetailScreen(
    state: JournalUiState,
    onBack: () -> Unit,
    onStartEdit: () -> Unit,
    onTogglePreview: () -> Unit,
    onTogglePin: () -> Unit,
    onCopyEntry: () -> Unit,
    onSave: () -> Unit,
    onCancelEdit: () -> Unit,
    onDelete: (String) -> Unit,
    onTitleChange: (String) -> Unit,
    onContentChange: (TextFieldValue) -> Unit,
    onDateYmdChange: (String) -> Unit,
    onTimeHmsChange: (String) -> Unit,
    onNotebookChange: (String) -> Unit,
    onApplyMarkdown: (String) -> Unit,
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
                        imageVector = if (state.isPreview) JournalIcons.VisibilityOff else JournalIcons.Visibility,
                        contentDescription = Strings.preview(lang),
                        tint = if (state.isPreview) pal.accentSolid else pal.txtSecondary,
                        modifier = Modifier.size(20.dp),
                    )
                }
                IconButton(onClick = onStartDictation) {
                    Icon(
                        imageVector = JournalIcons.Mic,
                        contentDescription = Strings.dictate(lang),
                        tint = pal.accentSolid,
                        modifier = Modifier.size(20.dp),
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
                        imageVector = JournalIcons.Save,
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
                IconButton(onClick = onCopyEntry) {
                    Icon(
                        imageVector = JournalIcons.Copy,
                        contentDescription = Strings.copy(lang),
                        tint = pal.txtSecondary,
                        modifier = Modifier.size(19.dp),
                    )
                }
                IconButton(onClick = onTogglePin) {
                    Icon(
                        imageVector = JournalIcons.Pin,
                        contentDescription = Strings.pin(lang),
                        tint = if (entry.isPinned) pal.accentSolid else pal.txtSecondary,
                        modifier = Modifier.size(19.dp),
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

        // Main Editorial Island (centered 640-680dp max column)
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
                        CompactInputField(
                            value = state.draftDateYmd,
                            placeholder = "YYYY-MM-DD",
                            onValueChange = onDateYmdChange,
                            modifier = Modifier.weight(1f),
                        )
                        CompactInputField(
                            value = state.draftTimeHms,
                            placeholder = "HH:MM:SS",
                            onValueChange = onTimeHmsChange,
                            modifier = Modifier.weight(1f),
                        )
                    }

                    // Optional Lightweight Notebook field + quick chips
                    CompactInputField(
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
                            MarkdownEditorialBody(text = state.draftContent.text)
                        }
                    } else {
                        // Markdown Selection-Wrapping Toolbar (#3: wraps/toggles selection via Rust)
                        val fmtItems = remember {
                            listOf(
                                "H1" to "h1",
                                "H2" to "h2",
                                "B" to "bold",
                                "I" to "italic",
                                ">" to "quote",
                                "</>" to "code",
                                "•" to "bullet",
                                "[ ]" to "checkbox",
                                "—" to "rule",
                            )
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            for ((label, code) in fmtItems) {
                                Box(
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(8.dp))
                                        .background(pal.cardStart)
                                        .border(1.dp, pal.borderSubtle, RoundedCornerShape(8.dp))
                                        .clickable { onApplyMarkdown(code) }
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
                            if (state.draftContent.text.isEmpty()) {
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
                                imageVector = JournalIcons.Mic,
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
