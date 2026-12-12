package io.nindor.journal

import android.Manifest
import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.OpenableColumns
import android.speech.RecognizerIntent
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.core.content.FileProvider
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
import io.nindor.journal.theme.AtmosphericBackground
import io.nindor.journal.theme.JournalTheme
import io.nindor.journal.ui.EntriesListScreen
import io.nindor.journal.ui.EntryDetailScreen
import io.nindor.journal.ui.ExportSheet
import io.nindor.journal.ui.ImportPreviewSheet
import io.nindor.journal.ui.SettingsSheet
import io.nindor.journal.ui.SyncSheet
import kotlinx.coroutines.launch
import java.io.File

class MainActivity : ComponentActivity() {
    private val viewModel: JournalViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        viewModel.handleQuickAction(intent?.getStringExtra(EXTRA_QUICK_ACTION))
        setContent {
            JournalAppRoot(viewModel = viewModel)
        }
    }

    override fun onStart() {
        super.onStart()
        viewModel.onAppForeground()
    }

    override fun onStop() {
        super.onStop()
        viewModel.onAppBackground()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        viewModel.handleQuickAction(intent.getStringExtra(EXTRA_QUICK_ACTION))
    }
}

@Composable
private fun JournalAppRoot(viewModel: JournalViewModel) {
    val state by viewModel.uiState.collectAsState()
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val snackbarHostState = remember { SnackbarHostState() }

    // 1. Offline QR Scanner for LAN Pairing
    val qrLauncher = rememberLauncherForActivityResult(ScanContract()) { result ->
        val contents = result.contents
        if (!contents.isNullOrBlank()) {
            viewModel.pairWithQrUri(contents)
        }
    }

    // 2. Android System Speech Dictation
    val speechLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.StartActivityForResult()
    ) { result ->
        if (result.resultCode == Activity.RESULT_OK) {
            val matches = result.data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)
            val spoken = matches?.firstOrNull()
            if (!spoken.isNullOrBlank()) {
                viewModel.appendDictatedText(spoken)
            }
        }
    }

    val launchDictation: () -> Unit = {
        val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(
                RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                RecognizerIntent.LANGUAGE_MODEL_FREE_FORM,
            )
            putExtra(RecognizerIntent.EXTRA_LANGUAGE, state.language.speechTag)
            putExtra(RecognizerIntent.EXTRA_PROMPT, Strings.dictate(state.language))
        }
        runCatching { speechLauncher.launch(intent) }.onFailure {
            viewModel.postStatus("Speech recognition is not available on this device")
        }
    }

    // 3. Optional Notification Permission (Android 13+ when enabling gentle reminder)
    val notifPermLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { granted ->
        viewModel.setReminderEnabled(granted)
    }

    // 4. Unified SAF Export Launchers (automatic filename + extension via journal-core)
    val finishExport: (Uri?, ExportFormat) -> Unit = { uri, fmt ->
        if (uri != null) {
            scope.launch {
                val res = if (fmt == ExportFormat.PDF) {
                    viewModel.buildScopedPdfBytes(context)
                } else {
                    viewModel.buildScopedExportText().map { it.toByteArray(Charsets.UTF_8) }
                }
                res.onSuccess { bytes ->
                    runCatching {
                        context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
                    }.onSuccess {
                        viewModel.closeExportSheet()
                        if (state.exportScope == ExportScope.Selected) {
                            viewModel.clearSelection()
                        }
                        viewModel.postStatus("${fmt.label} exported")
                    }.onFailure {
                        viewModel.postStatus(it.message ?: "Export write failed")
                    }
                }.onFailure {
                    viewModel.postStatus(it.message ?: "Export failed")
                }
            }
        }
    }

    val exportJsonLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument(ExportFormat.JSON.mime)
    ) { uri -> finishExport(uri, ExportFormat.JSON) }

    val exportMdLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument(ExportFormat.MARKDOWN.mime)
    ) { uri -> finishExport(uri, ExportFormat.MARKDOWN) }

    val exportPdfLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument(ExportFormat.PDF.mime)
    ) { uri -> finishExport(uri, ExportFormat.PDF) }

    // 5. SAF Import Launcher -> stages dry-run preview before writing to SQLite (#12)
    val importLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocument()
    ) { uri ->
        if (uri != null) {
            runCatching {
                var displayName = "backup.json"
                context.contentResolver.query(uri, null, null, null, null)?.use { cursor ->
                    val nameIdx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (nameIdx >= 0 && cursor.moveToFirst()) {
                        displayName = cursor.getString(nameIdx) ?: displayName
                    }
                }
                val bytes = context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
                    ?: ByteArray(0)
                viewModel.stageImportFile(displayName, bytes)
            }.onFailure {
                viewModel.postStatus(it.message ?: "Failed to read backup file")
            }
        }
    }

    // Trigger immediate dictation if launched from widget "Dictate"
    LaunchedEffect(state.pendingAutoDictate) {
        if (state.pendingAutoDictate) {
            viewModel.consumeAutoDictate()
            launchDictation()
        }
    }

    // Status snackbars
    LaunchedEffect(state.statusMessage) {
        val msg = state.statusMessage ?: return@LaunchedEffect
        snackbarHostState.showSnackbar(msg)
        viewModel.clearStatus()
    }

    // Trigger system APK installer after Rust verifies SHA-256
    LaunchedEffect(state.pendingApkInstallPath) {
        val path = state.pendingApkInstallPath ?: return@LaunchedEffect
        viewModel.consumePendingApkInstall()
        runCatching {
            val apkFile = File(path)
            val contentUri = FileProvider.getUriForFile(
                context,
                "${BuildConfig.APPLICATION_ID}.fileprovider",
                apkFile,
            )
            val installIntent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(contentUri, "application/vnd.android.package-archive")
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            context.startActivity(installIntent)
        }.onFailure {
            viewModel.postStatus(it.message ?: "Could not launch APK installer")
        }
    }

    // Open external release page fallback
    LaunchedEffect(state.pendingOpenUrl) {
        val url = state.pendingOpenUrl ?: return@LaunchedEffect
        viewModel.consumePendingOpenUrl()
        runCatching {
            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        }
    }

    BackHandler(enabled = state.selectedEntryId != null || state.selectionMode) {
        if (state.selectedEntryId != null) {
            if (state.isEditing) {
                if (state.isDirty) {
                    viewModel.saveDraft(exitEdit = true)
                } else {
                    viewModel.cancelEdit()
                }
            } else {
                viewModel.closeEntry()
            }
        } else if (state.selectionMode) {
            viewModel.clearSelection()
        }
    }

    JournalTheme(mode = state.themeMode) {
        AtmosphericBackground {
            Box(modifier = Modifier.fillMaxSize()) {
                if (state.selectedEntryId == null) {
                    EntriesListScreen(
                        state = state,
                        onSearchChange = viewModel::setSearchQuery,
                        onToggleTag = viewModel::toggleTagFilter,
                        onSelectNotebook = viewModel::selectNotebookFilter,
                        onToggleCalendar = viewModel::toggleCalendar,
                        onPrevMonth = viewModel::prevCalendarMonth,
                        onNextMonth = viewModel::nextCalendarMonth,
                        onSelectDay = viewModel::selectCalendarDay,
                        onSelectEntry = viewModel::openEntry,
                        onToggleSelectionMode = viewModel::toggleSelectionMode,
                        onLongPressEntry = viewModel::startSelectionWith,
                        onToggleSelectEntry = viewModel::toggleSelectEntry,
                        onSelectAllFiltered = viewModel::selectAllFiltered,
                        onClearSelection = viewModel::clearSelection,
                        onBatchExport = { viewModel.openExportSheet(ExportScope.Selected) },
                        onBatchMoveNotebook = viewModel::batchMoveNotebook,
                        onBatchPin = viewModel::batchPinSelected,
                        onBatchDelete = viewModel::batchDeleteSelected,
                        onQuickExportFiltered = { viewModel.openExportSheet() },
                        onNewEntry = { viewModel.startNewEntry(false) },
                        onOpenSync = { viewModel.setSyncSheetOpen(true) },
                        onOpenSettings = { viewModel.setSettingsSheetOpen(true) },
                        onInstallUpdate = viewModel::startUpdateInstall,
                        onDismissUpdate = viewModel::dismissUpdateBanner,
                    )
                } else {
                    EntryDetailScreen(
                        state = state,
                        onBack = viewModel::closeEntry,
                        onStartEdit = viewModel::startEditActive,
                        onTogglePreview = viewModel::togglePreview,
                        onTogglePin = viewModel::togglePinActive,
                        onCopyEntry = {
                            scope.launch {
                                val text = viewModel.formatActiveEntryForClipboard()
                                if (!text.isNullOrEmpty()) {
                                    val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                                    cm?.setPrimaryClip(ClipData.newPlainText("Journal", text))
                                    viewModel.postStatus(Strings.copied(state.language))
                                }
                            }
                        },
                        onSave = { viewModel.saveDraft(exitEdit = true) },
                        onCancelEdit = viewModel::cancelEdit,
                        onDelete = viewModel::deleteEntry,
                        onTitleChange = viewModel::updateDraftTitle,
                        onContentChange = viewModel::updateDraftContent,
                        onDateYmdChange = viewModel::updateDraftDateYmd,
                        onTimeHmsChange = viewModel::updateDraftTimeHms,
                        onNotebookChange = viewModel::updateDraftNotebook,
                        onApplyMarkdown = viewModel::applyMarkdownFormat,
                        onSelectTag = viewModel::toggleTagFilter,
                        onSelectNotebook = { viewModel.selectNotebookFilter(it) },
                        onStartDictation = launchDictation,
                    )
                }

                SnackbarHost(
                    hostState = snackbarHostState,
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .navigationBarsPadding()
                        .padding(bottom = 12.dp),
                )
            }

            if (state.syncSheetOpen) {
                SyncSheet(
                    state = state,
                    onDismiss = { viewModel.setSyncSheetOpen(false) },
                    onScanQr = {
                        val opts = ScanOptions().apply {
                            setDesiredBarcodeFormats(ScanOptions.QR_CODE)
                            setPrompt(Strings.scanQr(state.language))
                            setBeepEnabled(false)
                            setOrientationLocked(false)
                        }
                        qrLauncher.launch(opts)
                    },
                    onPairManualUri = viewModel::pairWithQrUri,
                    onSyncPeer = viewModel::syncWithPeer,
                    onUnpairPeer = viewModel::unpairPeer,
                )
            }

            if (state.settingsSheetOpen) {
                SettingsSheet(
                    state = state,
                    onDismiss = { viewModel.setSettingsSheetOpen(false) },
                    onSelectTheme = viewModel::setTheme,
                    onSelectLanguage = viewModel::setLanguage,
                    onToggleReminder = { enable ->
                        if (enable && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                            notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
                        } else {
                            viewModel.setReminderEnabled(enable)
                        }
                    },
                    onOpenExport = { viewModel.openExportSheet() },
                    onOpenImport = { viewModel.openImportSheet() },
                    onCheckUpdates = { viewModel.checkForUpdates(manual = true) },
                )
            }

            if (state.exportSheetOpen) {
                ExportSheet(
                    state = state,
                    resolvedCount = viewModel.resolvedExportCount(),
                    onDismiss = viewModel::closeExportSheet,
                    onSelectScope = viewModel::setExportScope,
                    onSelectFormat = viewModel::setExportFormat,
                    onConfirmExport = {
                        val suggested = viewModel.suggestedExportFilename()
                        when (state.exportFormat) {
                            ExportFormat.PDF -> exportPdfLauncher.launch(suggested)
                            ExportFormat.MARKDOWN -> exportMdLauncher.launch(suggested)
                            ExportFormat.JSON -> exportJsonLauncher.launch(suggested)
                        }
                    },
                )
            }

            if (state.importSheetOpen) {
                ImportPreviewSheet(
                    state = state,
                    onDismiss = viewModel::closeImportSheet,
                    onPickFile = {
                        importLauncher.launch(
                            arrayOf(
                                "application/json",
                                "application/zip",
                                "text/markdown",
                                "text/plain",
                                "*/*",
                            )
                        )
                    },
                    onTargetNotebookChange = viewModel::setImportTargetNotebook,
                    onExtraTagChange = viewModel::setImportExtraTag,
                    onConfirmImport = viewModel::confirmStagedImport,
                )
            }
        }
    }
}
