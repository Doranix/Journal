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
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.QrCodeScanner
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Switch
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.nindor.journal.AppLanguage
import io.nindor.journal.BuildConfig
import io.nindor.journal.JournalUiState
import io.nindor.journal.Strings
import io.nindor.journal.theme.JournalThemeMode
import io.nindor.journal.theme.LocalJournalPalette
import io.nindor.journal.theme.LoraFontFamily
import io.nindor.journal.theme.paletteFor

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SyncSheet(
    state: JournalUiState,
    onDismiss: () -> Unit,
    onScanQr: () -> Unit,
    onPairManualUri: (String) -> Unit,
    onSyncPeer: (String) -> Unit,
    onUnpairPeer: (String) -> Unit,
) {
    val pal = LocalJournalPalette.current
    val lang = state.language
    var manualUri by remember { mutableStateOf("") }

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
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Icon(Icons.Rounded.Sync, contentDescription = null, tint = pal.accentSolid)
                Text(
                    text = Strings.syncTitle(lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 19.sp,
                    color = pal.txtPrimary,
                )
                Spacer(Modifier.weight(1f))
                if (state.busy) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(20.dp),
                        strokeWidth = 2.dp,
                        color = pal.accentSolid,
                    )
                }
            }

            // Visible status/error banner directly inside SyncSheet (never hidden behind sheet!)
            val bannerMsg = state.syncBannerMessage
            if (!bannerMsg.isNullOrBlank()) {
                val bannerColor = if (state.syncBannerIsError) pal.statusError else pal.statusSuccess
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(10.dp))
                        .background(bannerColor.copy(alpha = 0.14f))
                        .border(1.dp, bannerColor, RoundedCornerShape(10.dp))
                        .padding(12.dp),
                ) {
                    Text(
                        text = bannerMsg,
                        fontFamily = LoraFontFamily,
                        fontSize = 13.sp,
                        lineHeight = 19.sp,
                        color = pal.txtPrimary,
                    )
                }
            }

            if (state.peers.isEmpty()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(12.dp))
                        .background(Brush.linearGradient(listOf(pal.cardStart, pal.cardEnd)))
                        .border(1.dp, pal.borderSubtle, RoundedCornerShape(12.dp))
                        .padding(14.dp),
                ) {
                    Text(
                        text = Strings.syncStandalone(lang),
                        fontFamily = LoraFontFamily,
                        fontSize = 14.sp,
                        lineHeight = 21.sp,
                        color = pal.txtSecondary,
                    )
                }
            } else {
                for (peer in state.peers) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(Brush.linearGradient(listOf(pal.cardStart, pal.cardEnd)))
                            .border(1.dp, pal.borderSubtle, RoundedCornerShape(12.dp))
                            .padding(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = peer.deviceName,
                                fontFamily = LoraFontFamily,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 15.sp,
                                color = pal.txtPrimary,
                            )
                            val sub = buildString {
                                peer.lastEndpoint?.let { append(it).append(" • ") }
                                append(peer.lastSyncedHuman ?: Strings.neverSynced(lang))
                            }
                            Text(
                                text = sub,
                                fontFamily = LoraFontFamily,
                                fontSize = 12.sp,
                                color = pal.txtSecondary,
                            )
                        }
                        Button(
                            onClick = { onSyncPeer(peer.peerId) },
                            enabled = !state.busy,
                            colors = ButtonDefaults.buttonColors(
                                containerColor = pal.accentSolid,
                                contentColor = pal.txtInverse,
                            ),
                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                        ) {
                            Text(
                                text = Strings.syncNow(lang),
                                fontFamily = LoraFontFamily,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 12.sp,
                            )
                        }
                        TextButton(
                            onClick = { onUnpairPeer(peer.peerId) },
                            enabled = !state.busy,
                        ) {
                            Text(
                                text = Strings.unpair(lang),
                                fontFamily = LoraFontFamily,
                                fontSize = 12.sp,
                                color = pal.statusError,
                            )
                        }
                    }
                }
            }

            Button(
                onClick = onScanQr,
                enabled = !state.busy,
                modifier = Modifier.fillMaxWidth(),
                colors = ButtonDefaults.buttonColors(
                    containerColor = pal.accentSolid,
                    contentColor = pal.txtInverse,
                ),
            ) {
                Icon(Icons.Rounded.QrCodeScanner, contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(8.dp))
                Text(
                    text = Strings.scanQr(lang),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                )
            }

            HorizontalDivider(color = pal.borderSubtle)

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                OutlinedTextField(
                    value = manualUri,
                    onValueChange = { manualUri = it },
                    placeholder = {
                        Text(
                            Strings.pairManualHint(lang),
                            fontFamily = LoraFontFamily,
                            fontSize = 12.sp,
                            color = pal.txtSecondary,
                        )
                    },
                    singleLine = true,
                    colors = OutlinedTextFieldDefaults.colors(
                        focusedBorderColor = pal.accentSolid,
                        unfocusedBorderColor = pal.borderSubtle,
                        focusedTextColor = pal.txtPrimary,
                        unfocusedTextColor = pal.txtPrimary,
                    ),
                    modifier = Modifier.weight(1f),
                )
                OutlinedButton(
                    onClick = {
                        onPairManualUri(manualUri)
                        manualUri = ""
                    },
                    enabled = !state.busy && manualUri.isNotBlank(),
                    border = BorderStroke(1.dp, pal.accentSolid),
                ) {
                    Text(
                        text = Strings.pairButton(lang),
                        fontFamily = LoraFontFamily,
                        color = pal.accentSolid,
                    )
                }
            }

            Spacer(Modifier.height(20.dp))
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SettingsSheet(
    state: JournalUiState,
    onDismiss: () -> Unit,
    onSelectTheme: (JournalThemeMode) -> Unit,
    onSelectLanguage: (AppLanguage) -> Unit,
    onToggleReminder: (Boolean) -> Unit,
    onExportJson: () -> Unit,
    onExportMarkdown: () -> Unit,
    onExportPdf: () -> Unit,
    onImportBackup: () -> Unit,
    onCheckUpdates: () -> Unit,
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
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Text(
                text = Strings.settingsTitle(lang),
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 19.sp,
                color = pal.txtPrimary,
            )

            // 2x2 Theme Swatches
            Text(
                text = Strings.themeLabel(lang),
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 13.sp,
                color = pal.txtSecondary,
            )
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    ThemeSwatchCard(
                        mode = JournalThemeMode.MORNING,
                        selected = state.themeMode == JournalThemeMode.MORNING,
                        lang = lang,
                        modifier = Modifier.weight(1f),
                        onClick = { onSelectTheme(JournalThemeMode.MORNING) },
                    )
                    ThemeSwatchCard(
                        mode = JournalThemeMode.DAY,
                        selected = state.themeMode == JournalThemeMode.DAY,
                        lang = lang,
                        modifier = Modifier.weight(1f),
                        onClick = { onSelectTheme(JournalThemeMode.DAY) },
                    )
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    ThemeSwatchCard(
                        mode = JournalThemeMode.EVENING,
                        selected = state.themeMode == JournalThemeMode.EVENING,
                        lang = lang,
                        modifier = Modifier.weight(1f),
                        onClick = { onSelectTheme(JournalThemeMode.EVENING) },
                    )
                    ThemeSwatchCard(
                        mode = JournalThemeMode.NIGHT,
                        selected = state.themeMode == JournalThemeMode.NIGHT,
                        lang = lang,
                        modifier = Modifier.weight(1f),
                        onClick = { onSelectTheme(JournalThemeMode.NIGHT) },
                    )
                }
            }

            HorizontalDivider(color = pal.borderSubtle)

            // Language Picker
            Text(
                text = Strings.languageLabel(lang),
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 13.sp,
                color = pal.txtSecondary,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                for (l in AppLanguage.entries) {
                    val sel = l == lang
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (sel) pal.accentSoft else pal.bgInput)
                            .border(
                                width = if (sel) 1.5.dp else 1.dp,
                                color = if (sel) pal.accentSolid else pal.borderSubtle,
                                shape = RoundedCornerShape(10.dp),
                            )
                            .clickable { onSelectLanguage(l) }
                            .padding(vertical = 10.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = l.displayName,
                            fontFamily = LoraFontFamily,
                            fontWeight = if (sel) FontWeight.SemiBold else FontWeight.Normal,
                            fontSize = 13.sp,
                            color = if (sel) pal.accentSolid else pal.txtPrimary,
                        )
                    }
                }
            }

            // Optional Gentle Local Reminder (off by default)
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Icon(Icons.Rounded.Notifications, contentDescription = null, tint = pal.accentSolid, modifier = Modifier.size(18.dp))
                Text(
                    text = Strings.reminderLabel(lang),
                    fontFamily = LoraFontFamily,
                    fontSize = 13.sp,
                    color = pal.txtPrimary,
                    modifier = Modifier.weight(1f),
                )
                Switch(
                    checked = state.reminderEnabled,
                    onCheckedChange = onToggleReminder,
                )
            }

            HorizontalDivider(color = pal.borderSubtle)

            // v3 Backups, PDF & Migration
            Text(
                text = Strings.backupLabel(lang),
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 13.sp,
                color = pal.txtSecondary,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(
                    onClick = onExportJson,
                    modifier = Modifier.weight(1f),
                    border = BorderStroke(1.dp, pal.borderMain),
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                ) {
                    Text(Strings.exportJson(lang), fontFamily = LoraFontFamily, fontSize = 12.sp, color = pal.txtPrimary)
                }
                OutlinedButton(
                    onClick = onExportMarkdown,
                    modifier = Modifier.weight(1f),
                    border = BorderStroke(1.dp, pal.borderMain),
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                ) {
                    Text(Strings.exportMd(lang), fontFamily = LoraFontFamily, fontSize = 12.sp, color = pal.txtPrimary)
                }
                OutlinedButton(
                    onClick = onExportPdf,
                    modifier = Modifier.weight(1f),
                    border = BorderStroke(1.dp, pal.borderMain),
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 8.dp),
                ) {
                    Text(Strings.exportPdf(lang), fontFamily = LoraFontFamily, fontSize = 12.sp, color = pal.txtPrimary)
                }
            }
            OutlinedButton(
                onClick = onImportBackup,
                modifier = Modifier.fillMaxWidth(),
                border = BorderStroke(1.dp, pal.accentSolid),
            ) {
                Text(Strings.importBackup(lang), fontFamily = LoraFontFamily, fontSize = 12.sp, color = pal.accentSolid)
            }

            HorizontalDivider(color = pal.borderSubtle)

            // Updates & Version
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    text = "Journal v${BuildConfig.VERSION_NAME}",
                    fontFamily = LoraFontFamily,
                    fontSize = 13.sp,
                    color = pal.txtSecondary,
                )
                OutlinedButton(
                    onClick = onCheckUpdates,
                    border = BorderStroke(1.dp, pal.borderMain),
                ) {
                    Icon(Icons.Rounded.Download, contentDescription = null, tint = pal.accentSolid, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(6.dp))
                    Text(Strings.checkUpdates(lang), fontFamily = LoraFontFamily, fontSize = 12.sp, color = pal.txtPrimary)
                }
            }

            Spacer(Modifier.height(20.dp))
        }
    }
}

@Composable
private fun ThemeSwatchCard(
    mode: JournalThemeMode,
    selected: Boolean,
    lang: AppLanguage,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val swatchPal = paletteFor(mode)
    Row(
        modifier = modifier
            .clip(RoundedCornerShape(10.dp))
            .background(Brush.linearGradient(swatchPal.canvasStops))
            .border(
                width = if (selected) 2.dp else 1.dp,
                color = if (selected) swatchPal.accentSolid else swatchPal.borderMain,
                shape = RoundedCornerShape(10.dp),
            )
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(12.dp)
                .clip(CircleShape)
                .background(swatchPal.accentSolid),
        )
        Spacer(Modifier.weight(1f))
        Text(
            text = Strings.themeName(mode, lang),
            fontFamily = LoraFontFamily,
            fontWeight = FontWeight.SemiBold,
            fontSize = 13.sp,
            color = swatchPal.txtPrimary,
        )
    }
}
