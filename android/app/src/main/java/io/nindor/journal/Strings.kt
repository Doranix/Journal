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
        AppLanguage.UK -> "Пошук (FTS5) за текстом, тегом, датою..."
        AppLanguage.EN -> "Full-text search, #tag, or date..."
        AppLanguage.PL -> "Szukaj (FTS5) tekstu, #tagu, daty..."
    }

    fun noEntries(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Записів не знайдено. Натисніть «+», щоб почати."
        AppLanguage.EN -> "No entries found. Tap \"+\" to start writing."
        AppLanguage.PL -> "Brak wpisów. Dotknij \"+\", aby zacząć pisać."
    }

    fun titlePlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Заголовок (необов'язково)"
        AppLanguage.EN -> "Title (optional)"
        AppLanguage.PL -> "Tytuł (opcjonalnie)"
    }

    fun contentPlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Запишіть свої думки... (Markdown та #теги)"
        AppLanguage.EN -> "Write your thoughts... (Markdown & #tags)"
        AppLanguage.PL -> "Zapisz swoje myśli... (Markdown i #tagi)"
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

    fun discard(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Не зберігати"
        AppLanguage.EN -> "Discard"
        AppLanguage.PL -> "Odrzuć"
    }

    fun edit(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Редагувати"
        AppLanguage.EN -> "Edit"
        AppLanguage.PL -> "Edytuj"
    }

    fun preview(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Перегляд"
        AppLanguage.EN -> "Preview"
        AppLanguage.PL -> "Podgląd"
    }

    fun delete(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Видалити"
        AppLanguage.EN -> "Delete"
        AppLanguage.PL -> "Usuń"
    }

    fun pin(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Закріпити"
        AppLanguage.EN -> "Pin"
        AppLanguage.PL -> "Przypnij"
    }

    fun dictate(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Диктувати"
        AppLanguage.EN -> "Dictate"
        AppLanguage.PL -> "Dyktuj"
    }

    fun autoSaved(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Збережено"
        AppLanguage.EN -> "Saved"
        AppLanguage.PL -> "Zapisano"
    }

    fun unsavedTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Незбережені зміни"
        AppLanguage.EN -> "Unsaved changes"
        AppLanguage.PL -> "Niezapisane zmiany"
    }

    fun unsavedBody(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Зберегти зміни перед виходом?"
        AppLanguage.EN -> "Save changes before leaving?"
        AppLanguage.PL -> "Zapisać zmiany przed wyjściem?"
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

    fun allEntries(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Усі дні"
        AppLanguage.EN -> "All days"
        AppLanguage.PL -> "Wszystkie"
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

    fun reminderLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "М'яке вечірнє нагадування (21:00)"
        AppLanguage.EN -> "Gentle evening reminder (21:00)"
        AppLanguage.PL -> "Delikatne przypomnienie (21:00)"
    }

    fun reminderNotificationBody(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Кілька хвилин тиші — запишіть думки за сьогодні."
        AppLanguage.EN -> "A quiet moment — capture a few thoughts from today."
        AppLanguage.PL -> "Chwila spokoju — zapisz kilka myśli z dzisiejszego dnia."
    }

    fun backupLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Експорт та імпорт"
        AppLanguage.EN -> "Export & Import"
        AppLanguage.PL -> "Eksport i import"
    }

    fun exportJson(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "JSON"
        AppLanguage.EN -> "JSON"
        AppLanguage.PL -> "JSON"
    }

    fun exportMd(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Markdown"
        AppLanguage.EN -> "Markdown"
        AppLanguage.PL -> "Markdown"
    }

    fun exportPdf(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "PDF (Lora)"
        AppLanguage.EN -> "PDF (Lora)"
        AppLanguage.PL -> "PDF (Lora)"
    }

    fun importBackup(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Імпорт (Journal / Day One / Diarium / Journey)"
        AppLanguage.EN -> "Import (Journal / Day One / Diarium / Journey)"
        AppLanguage.PL -> "Import (Journal / Day One / Diarium / Journey)"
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

    fun weekdaysShort(l: AppLanguage): List<String> = when (l) {
        AppLanguage.UK -> listOf("Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Нд")
        AppLanguage.PL -> listOf("Pn", "Wt", "Śr", "Cz", "Pt", "So", "Nd")
        AppLanguage.EN -> listOf("Mo", "Tu", "We", "Th", "Fr", "Sa", "Su")
    }

    fun notebookLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Щоденник"
        AppLanguage.EN -> "Notebook"
        AppLanguage.PL -> "Notatnik"
    }

    fun allNotebooks(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Усі"
        AppLanguage.EN -> "All"
        AppLanguage.PL -> "Wszystkie"
    }

    fun defaultNotebook(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Особистий"
        AppLanguage.EN -> "Personal"
        AppLanguage.PL -> "Osobisty"
    }

    fun notebookPlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Щоденник: Особистий (або напр. Робота, Сни)..."
        AppLanguage.EN -> "Notebook: Personal (or e.g. Work, Dreams)..."
        AppLanguage.PL -> "Notatnik: Osobisty (lub np. Praca, Sny)..."
    }

    fun copy(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Копіювати"
        AppLanguage.EN -> "Copy"
        AppLanguage.PL -> "Kopiuj"
    }

    fun copied(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Скопійовано в буфер обміну"
        AppLanguage.EN -> "Copied to clipboard"
        AppLanguage.PL -> "Skopiowano do schowka"
    }

    fun selectAll(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Усі"
        AppLanguage.EN -> "All"
        AppLanguage.PL -> "Wszystkie"
    }

    fun selectedCount(count: Int, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Обрано: $count"
        AppLanguage.EN -> "Selected: $count"
        AppLanguage.PL -> "Zaznaczono: $count"
    }

    fun moveNotebook(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "У щоденник"
        AppLanguage.EN -> "Move"
        AppLanguage.PL -> "Przenieś"
    }

    fun exportTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Експорт записів"
        AppLanguage.EN -> "Export Entries"
        AppLanguage.PL -> "Eksport wpisów"
    }

    fun exportSource(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Що експортувати"
        AppLanguage.EN -> "Source"
        AppLanguage.PL -> "Źródło"
    }

    fun exportFormat(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Формат (розширення підставляється автоматично)"
        AppLanguage.EN -> "Format (extension added automatically)"
        AppLanguage.PL -> "Format (rozszerzenie dodawane automatycznie)"
    }

    fun exportNow(count: Int, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Експортувати ($count)"
        AppLanguage.EN -> "Export ($count)"
        AppLanguage.PL -> "Eksportuj ($count)"
    }

    fun importTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Імпорт із прев'ю"
        AppLanguage.EN -> "Import Preview"
        AppLanguage.PL -> "Podgląd importu"
    }

    fun pickImportFile(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Обрати файл (JSON / MD / ZIP)"
        AppLanguage.EN -> "Choose file (JSON / MD / ZIP)"
        AppLanguage.PL -> "Wybierz plik (JSON / MD / ZIP)"
    }

    fun targetNotebookHint(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Нотатник (необов'язково, інакше як у файлі)"
        AppLanguage.EN -> "Target notebook (optional)"
        AppLanguage.PL -> "Docelowy notatnik (opcjonalnie)"
    }

    fun extraTagHint(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Додати #тег усім (необов'язково)"
        AppLanguage.EN -> "Add #tag to all (optional)"
        AppLanguage.PL -> "Dodaj #tag do wszystkich (opcjonalnie)"
    }

    fun importNow(count: Int, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Імпортувати ($count)"
        AppLanguage.EN -> "Import ($count)"
        AppLanguage.PL -> "Importuj ($count)"
    }

    fun syncedAt(time: String, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Синхр. · $time"
        AppLanguage.EN -> "Synced · $time"
        AppLanguage.PL -> "Synchr. · $time"
    }

    fun autoSyncHint(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Автоматична синхронізація при відкритті, збереженні та по Wi-Fi активна."
        AppLanguage.EN -> "Automatic sync on open, save, and Wi-Fi is active."
        AppLanguage.PL -> "Automatyczna synchronizacja przy otwarciu, zapisie i Wi-Fi jest aktywna."
    }
}
