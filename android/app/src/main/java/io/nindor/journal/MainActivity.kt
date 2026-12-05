package io.nindor.journal

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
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
import io.nindor.journal.ui.SettingsSheet
import io.nindor.journal.ui.SyncSheet
import kotlinx.coroutines.launch
import java.io.File

class MainActivity : ComponentActivity() {
    private val viewModel: JournalViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            JournalAppRoot(viewModel = viewModel)
        }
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

    // 3. SAF Export (JSON / Markdown) & Import
    val exportJsonLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("application/json")
    ) { uri ->
        if (uri != null) {
            scope.launch {
                viewModel.buildExportPayload(isJson = true)
                    .onSuccess { payload ->
                        runCatching {
                            context.contentResolver.openOutputStream(uri)?.use {
                                it.write(payload.toByteArray(Charsets.UTF_8))
                            }
                        }.onSuccess {
                            viewModel.postStatus("JSON backup exported")
                        }.onFailure {
                            viewModel.postStatus(it.message ?: "Export write failed")
                        }
                    }
                    .onFailure { viewModel.postStatus(it.message ?: "Export failed") }
            }
        }
    }

    val exportMdLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("text/markdown")
    ) { uri ->
        if (uri != null) {
            scope.launch {
                viewModel.buildExportPayload(isJson = false)
                    .onSuccess { payload ->
                        runCatching {
                            context.contentResolver.openOutputStream(uri)?.use {
                                it.write(payload.toByteArray(Charsets.UTF_8))
                            }
                        }.onSuccess {
                            viewModel.postStatus("Markdown backup exported")
                        }.onFailure {
                            viewModel.postStatus(it.message ?: "Export write failed")
                        }
                    }
                    .onFailure { viewModel.postStatus(it.message ?: "Export failed") }
            }
        }
    }

    val importLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocument()
    ) { uri ->
        if (uri != null) {
            runCatching {
                val text = context.contentResolver.openInputStream(uri)
                    ?.bufferedReader(Charsets.UTF_8)
                    ?.use { it.readText() }
                    .orEmpty()
                val trimmed = text.trimStart()
                val isJson = trimmed.startsWith("{")
                viewModel.importBackupContent(text, isJson)
            }.onFailure {
                viewModel.postStatus(it.message ?: "Failed to read backup file")
            }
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

    BackHandler(enabled = state.selectedEntryId != null) {
        if (state.isEditing) {
            viewModel.cancelEdit()
        } else {
            viewModel.closeEntry()
        }
    }

    JournalTheme(mode = state.themeMode) {
        AtmosphericBackground {
            Box(modifier = Modifier.fillMaxSize()) {
                if (state.selectedEntryId == null) {
                    EntriesListScreen(
                        state = state,
                        onSearchChange = viewModel::setSearchQuery,
                        onSelectEntry = viewModel::openEntry,
                        onNewEntry = viewModel::startNewEntry,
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
                        onSave = viewModel::saveDraft,
                        onCancelEdit = viewModel::cancelEdit,
                        onDelete = viewModel::deleteEntry,
                        onTitleChange = viewModel::updateDraftTitle,
                        onContentChange = viewModel::updateDraftContent,
                        onStartDictation = {
                            val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
                                putExtra(
                                    RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                                    RecognizerIntent.LANGUAGE_MODEL_FREE_FORM,
                                )
                                putExtra(RecognizerIntent.EXTRA_LANGUAGE, state.language.speechTag)
                                putExtra(
                                    RecognizerIntent.EXTRA_PROMPT,
                                    Strings.dictate(state.language),
                                )
                            }
                            runCatching { speechLauncher.launch(intent) }.onFailure {
                                viewModel.postStatus("Speech recognition is not available on this device")
                            }
                        },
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
                    onExportJson = { exportJsonLauncher.launch("journal_backup.json") },
                    onExportMarkdown = { exportMdLauncher.launch("journal_backup.md") },
                    onImportBackup = {
                        importLauncher.launch(arrayOf("application/json", "text/markdown", "text/plain", "*/*"))
                    },
                    onCheckUpdates = { viewModel.checkForUpdates(manual = true) },
                )
            }
        }
    }
}
