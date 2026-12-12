package io.nindor.journal.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.nindor.journal.ExportFormat
import io.nindor.journal.ExportScope
import io.nindor.journal.JournalUiState
import io.nindor.journal.Strings
import io.nindor.journal.theme.LocalJournalPalette
import io.nindor.journal.theme.LoraFontFamily

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ExportSheet(
    state: JournalUiState,
    resolvedCount: Int,
    onDismiss: () -> Unit,
    onSelectScope: (ExportScope) -> Unit,
    onSelectFormat: (ExportFormat) -> Unit,
    onConfirmExport: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val lang = state.language

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = pal.islandStart,
        contentColor = pal.txtPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Icon(JournalIcons.Upload, contentDescription = null, tint = pal.accentSolid)
                Text(
                    text = Strings.exportTitle(lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 19.sp,
                    color = pal.txtPrimary,
                )
            }

            Text(
                text = Strings.exportSource(lang),
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 13.sp,
                color = pal.txtSecondary,
            )

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                FilterPill(
                    label = "${Strings.allNotebooks(lang)} (${state.totalEntryCount})",
                    active = state.exportScope == ExportScope.All,
                    onClick = { onSelectScope(ExportScope.All) },
                )
                if (state.selectedIds.isNotEmpty()) {
                    FilterPill(
                        label = Strings.selectedCount(state.selectedIds.size, lang),
                        active = state.exportScope == ExportScope.Selected,
                        onClick = { onSelectScope(ExportScope.Selected) },
                    )
                }
                FilterPill(
                    label = Strings.defaultNotebook(lang),
                    active = state.exportScope == ExportScope.Notebook(""),
                    onClick = { onSelectScope(ExportScope.Notebook("")) },
                )
                for (nb in state.notebooks) {
                    FilterPill(
                        label = "${nb.name} (${nb.count})",
                        active = state.exportScope == ExportScope.Notebook(nb.name),
                        onClick = { onSelectScope(ExportScope.Notebook(nb.name)) },
                    )
                }
                for (tag in state.tags.take(12)) {
                    FilterPill(
                        label = "#${tag.tag} (${tag.count})",
                        active = state.exportScope == ExportScope.Tag(tag.tag),
                        onClick = { onSelectScope(ExportScope.Tag(tag.tag)) },
                    )
                }
            }

            Text(
                text = Strings.exportFormat(lang),
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 13.sp,
                color = pal.txtSecondary,
            )

            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                for (fmt in ExportFormat.entries) {
                    FilterPill(
                        label = fmt.label,
                        active = state.exportFormat == fmt,
                        onClick = { onSelectFormat(fmt) },
                    )
                }
            }

            HorizontalDivider(color = pal.borderSubtle)

            Button(
                onClick = onConfirmExport,
                enabled = resolvedCount > 0,
                modifier = Modifier.fillMaxWidth(),
                colors = ButtonDefaults.buttonColors(
                    containerColor = pal.accentSolid,
                    contentColor = pal.txtInverse,
                ),
            ) {
                Icon(JournalIcons.Upload, contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(8.dp))
                Text(
                    text = Strings.exportNow(resolvedCount, lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                )
            }

            Spacer(Modifier.height(18.dp))
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ImportPreviewSheet(
    state: JournalUiState,
    onDismiss: () -> Unit,
    onPickFile: () -> Unit,
    onTargetNotebookChange: (String) -> Unit,
    onExtraTagChange: (String) -> Unit,
    onConfirmImport: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    val lang = state.language
    val preview = state.importPreview

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = pal.islandStart,
        contentColor = pal.txtPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Icon(JournalIcons.Download, contentDescription = null, tint = pal.accentSolid)
                Text(
                    text = Strings.importTitle(lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 19.sp,
                    color = pal.txtPrimary,
                )
            }

            OutlinedButton(
                onClick = onPickFile,
                modifier = Modifier.fillMaxWidth(),
                border = BorderStroke(1.dp, pal.accentSolid),
            ) {
                Text(
                    text = Strings.pickImportFile(lang),
                    fontFamily = LoraFontFamily,
                    color = pal.accentSolid,
                )
            }

            if (preview != null) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(10.dp))
                        .background(pal.accentSoft)
                        .border(1.dp, pal.accentSolid, RoundedCornerShape(10.dp))
                        .padding(12.dp),
                ) {
                    Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                        Text(
                            text = state.importFilename ?: "backup",
                            fontFamily = LoraFontFamily,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 14.sp,
                            color = pal.txtPrimary,
                        )
                        Text(
                            text = "+${preview.newCount}  •  ${preview.duplicateCount} dup (${preview.total} total)",
                            fontFamily = LoraFontFamily,
                            fontSize = 12.sp,
                            color = pal.accentSolid,
                        )
                    }
                }
            }

            CompactInputField(
                value = state.importTargetNotebook,
                placeholder = Strings.targetNotebookHint(lang),
                onValueChange = onTargetNotebookChange,
                modifier = Modifier.fillMaxWidth(),
            )

            if (state.notebooks.isNotEmpty()) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    for (nb in state.notebooks) {
                        FilterPill(
                            label = nb.name,
                            active = state.importTargetNotebook.trim() == nb.name,
                            onClick = { onTargetNotebookChange(nb.name) },
                        )
                    }
                }
            }

            CompactInputField(
                value = state.importExtraTag,
                placeholder = Strings.extraTagHint(lang),
                onValueChange = onExtraTagChange,
                modifier = Modifier.fillMaxWidth(),
            )

            HorizontalDivider(color = pal.borderSubtle)

            val newCount = preview?.newCount?.toInt() ?: 0
            Button(
                onClick = onConfirmImport,
                enabled = newCount > 0,
                modifier = Modifier.fillMaxWidth(),
                colors = ButtonDefaults.buttonColors(
                    containerColor = pal.accentSolid,
                    contentColor = pal.txtInverse,
                ),
            ) {
                Text(
                    text = Strings.importNow(newCount, lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                )
            }

            Spacer(Modifier.height(18.dp))
        }
    }
}
