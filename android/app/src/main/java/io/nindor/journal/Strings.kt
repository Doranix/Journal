package io.nindor.journal

import io.nindor.journal.theme.JournalThemeMode

enum class AppLanguage(val code: String, val displayName: String, val speechTag: String) {
    UK("uk", "Українська", "uk-UA"),
    EN("en", "English", "en-US"),
    PL("pl", "Polski", "pl-PL");

    companion object {
        fun fromCode(code: String?): AppLanguage =
            entries.firstOrNull { it.code == code } ?: UK
    }
}

object Strings {
    fun appTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Щоденник"
        AppLanguage.EN -> "Journal"
        AppLanguage.PL -> "Dziennik"
    }

    fun newEntry(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Новий запис"
        AppLanguage.EN -> "New entry"
        AppLanguage.PL -> "Nowy wpis"
    }

    fun searchPlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Пошук записів..."
        AppLanguage.EN -> "Search entries..."
        AppLanguage.PL -> "Szukaj wpisów..."
    }

    fun noEntries(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Записів ще немає. Натисніть «+», щоб почати."
        AppLanguage.EN -> "No entries yet. Tap \"+\" to start writing."
        AppLanguage.PL -> "Brak wpisów. Dotknij \"+\", aby zacząć pisać."
    }

    fun titlePlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Заголовок (необов'язково)"
        AppLanguage.EN -> "Title (optional)"
        AppLanguage.PL -> "Tytuł (opcjonalnie)"
    }

    fun contentPlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Запишіть свої думки... (Markdown)"
        AppLanguage.EN -> "Write your thoughts... (Markdown)"
        AppLanguage.PL -> "Zapisz swoje myśli... (Markdown)"
    }

    fun save(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Зберегти"
        AppLanguage.EN -> "Save"
        AppLanguage.PL -> "Zapisz"
    }

    fun cancel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Скасувати"
        AppLanguage.EN -> "Cancel"
        AppLanguage.PL -> "Anuluj"
    }

    fun edit(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Редагувати"
        AppLanguage.EN -> "Edit"
        AppLanguage.PL -> "Edytuj"
    }

    fun delete(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Видалити"
        AppLanguage.EN -> "Delete"
        AppLanguage.PL -> "Usuń"
    }

    fun dictate(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Диктувати"
        AppLanguage.EN -> "Dictate"
        AppLanguage.PL -> "Dyktuj"
    }

    fun deleteConfirmTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Видалити запис?"
        AppLanguage.EN -> "Delete entry?"
        AppLanguage.PL -> "Usunąć wpis?"
    }

    fun deleteConfirmBody(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Цю дію неможливо скасувати."
        AppLanguage.EN -> "This action cannot be undone."
        AppLanguage.PL -> "Tej operacji nie można cofnąć."
    }

    fun syncTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Синхронізація (LAN)"
        AppLanguage.EN -> "LAN Sync"
        AppLanguage.PL -> "Synchronizacja (LAN)"
    }

    fun syncStandalone(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Автономний режим. Відскануйте QR-код у десктопному Journal, щоб прив'язати ПК і ввімкнути шифровану синхронізацію в локальній мережі."
        AppLanguage.EN -> "Standalone mode. Scan the QR code from Desktop Journal to pair your PC and enable encrypted local Wi-Fi sync."
        AppLanguage.PL -> "Tryb autonomiczny. Zeskanuj kod QR z wersji komputerowej Journal, aby sparować PC i włączyć szyfrowaną synchronizację LAN."
    }

    fun scanQr(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Сканувати QR-код з ПК"
        AppLanguage.EN -> "Scan QR code from PC"
        AppLanguage.PL -> "Zeskanuj kod QR z PC"
    }

    fun pairManualHint(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Або вставте код journal-pair://v1?..."
        AppLanguage.EN -> "Or paste journal-pair://v1?..."
        AppLanguage.PL -> "Lub wklej journal-pair://v1?..."
    }

    fun pairButton(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Прив'язати"
        AppLanguage.EN -> "Pair"
        AppLanguage.PL -> "Sparuj"
    }

    fun syncNow(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Синхронізувати"
        AppLanguage.EN -> "Sync now"
        AppLanguage.PL -> "Synchronizuj"
    }

    fun unpair(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Відв'язати"
        AppLanguage.EN -> "Unpair"
        AppLanguage.PL -> "Rozłącz"
    }

    fun neverSynced(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "ще не синхронізувався"
        AppLanguage.EN -> "not synced yet"
        AppLanguage.PL -> "jeszcze nie zsynchronizowano"
    }

    fun settingsTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Налаштування"
        AppLanguage.EN -> "Settings"
        AppLanguage.PL -> "Ustawienia"
    }

    fun themeLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Тема оформлення"
        AppLanguage.EN -> "Theme"
        AppLanguage.PL -> "Motyw"
    }

    fun themeName(mode: JournalThemeMode, l: AppLanguage) = when (mode) {
        JournalThemeMode.MORNING -> when (l) {
            AppLanguage.UK -> "Ранок"
            AppLanguage.EN -> "Morning"
            AppLanguage.PL -> "Ranek"
        }
        JournalThemeMode.DAY -> when (l) {
            AppLanguage.UK -> "День"
            AppLanguage.EN -> "Day"
            AppLanguage.PL -> "Dzień"
        }
        JournalThemeMode.EVENING -> when (l) {
            AppLanguage.UK -> "Вечір"
            AppLanguage.EN -> "Evening"
            AppLanguage.PL -> "Wieczór"
        }
        JournalThemeMode.NIGHT -> when (l) {
            AppLanguage.UK -> "Ніч"
            AppLanguage.EN -> "Night"
            AppLanguage.PL -> "Noc"
        }
    }

    fun languageLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Мова інтерфейсу"
        AppLanguage.EN -> "Language"
        AppLanguage.PL -> "Język"
    }

    fun backupLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Резервні копії (v2)"
        AppLanguage.EN -> "Backups (v2)"
        AppLanguage.PL -> "Kopie zapasowe (v2)"
    }

    fun exportJson(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Експорт JSON"
        AppLanguage.EN -> "Export JSON"
        AppLanguage.PL -> "Eksport JSON"
    }

    fun exportMd(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Експорт Markdown"
        AppLanguage.EN -> "Export Markdown"
        AppLanguage.PL -> "Eksport Markdown"
    }

    fun importBackup(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Імпорт JSON / MD"
        AppLanguage.EN -> "Import JSON / MD"
        AppLanguage.PL -> "Import JSON / MD"
    }

    fun checkUpdates(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Перевірити оновлення"
        AppLanguage.EN -> "Check for updates"
        AppLanguage.PL -> "Sprawdź aktualizacje"
    }

    fun updateAvailable(version: String, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Доступна версія v$version"
        AppLanguage.EN -> "Update available: v$version"
        AppLanguage.PL -> "Dostępna aktualizacja v$version"
    }

    fun updateNow(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Оновити"
        AppLanguage.EN -> "Update"
        AppLanguage.PL -> "Aktualizuj"
    }

    fun later(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Пізніше"
        AppLanguage.EN -> "Later"
        AppLanguage.PL -> "Później"
    }

    fun upToDate(version: String, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "У вас найновіша версія v$version"
        AppLanguage.EN -> "You are on the latest version v$version"
        AppLanguage.PL -> "Masz najnowszą wersję v$version"
    }
}
