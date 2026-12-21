package io.nindor.journal

import io.nindor.journal.theme.JournalThemeMode

enum class AppLanguage(val code: String, val displayName: String, val speechTag: String) {
    UK("uk", "Українська", "uk-UA"),
    EN("en", "English", "en-US"),
    PL("pl", "Polski", "pl-PL"),
    RU("ru", "Русский", "ru-RU"),
    KK("kk", "Қазақша", "kk-KZ");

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
        AppLanguage.RU -> "Дневник"
        AppLanguage.KK -> "Күнделік"
    }

    fun newEntry(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Новий запис"
        AppLanguage.EN -> "New entry"
        AppLanguage.PL -> "Nowy wpis"
        AppLanguage.RU -> "Новая запись"
        AppLanguage.KK -> "Жаңа жазба"
    }

    fun searchPlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Пошук (FTS5) за текстом, тегом, датою..."
        AppLanguage.EN -> "Full-text search, #tag, or date..."
        AppLanguage.PL -> "Szukaj (FTS5) tekstu, #tagu, daty..."
        AppLanguage.RU -> "Поиск (FTS5) по тексту, тегу, дате..."
        AppLanguage.KK -> "Іздеу (FTS5): мәтін, #тег, күн..."
    }

    fun noEntries(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Записів не знайдено. Натисніть «+», щоб почати."
        AppLanguage.EN -> "No entries found. Tap \"+\" to start writing."
        AppLanguage.PL -> "Brak wpisów. Dotknij \"+\", aby zacząć pisać."
        AppLanguage.RU -> "Записей не найдено. Нажмите «+», чтобы начать."
        AppLanguage.KK -> "Жазбалар табылмады. Бастау үшін «+» басыңыз."
    }

    fun titlePlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Заголовок (необов'язково)"
        AppLanguage.EN -> "Title (optional)"
        AppLanguage.PL -> "Tytuł (opcjonalnie)"
        AppLanguage.RU -> "Заголовок (необязательно)"
        AppLanguage.KK -> "Тақырып (міндетті емес)"
    }

    fun contentPlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Запишіть свої думки... (Markdown та #теги)"
        AppLanguage.EN -> "Write your thoughts... (Markdown & #tags)"
        AppLanguage.PL -> "Zapisz swoje myśli... (Markdown i #tagi)"
        AppLanguage.RU -> "Запишите свои мысли... (Markdown и #теги)"
        AppLanguage.KK -> "Ойларыңызды жазыңыз... (Markdown және #тегтер)"
    }

    fun save(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Зберегти"
        AppLanguage.EN -> "Save"
        AppLanguage.PL -> "Zapisz"
        AppLanguage.RU -> "Сохранить"
        AppLanguage.KK -> "Сақтау"
    }

    fun cancel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Скасувати"
        AppLanguage.EN -> "Cancel"
        AppLanguage.PL -> "Anuluj"
        AppLanguage.RU -> "Отмена"
        AppLanguage.KK -> "Бас тарту"
    }

    fun discard(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Не зберігати"
        AppLanguage.EN -> "Discard"
        AppLanguage.PL -> "Odrzuć"
        AppLanguage.RU -> "Не сохранять"
        AppLanguage.KK -> "Сақтамау"
    }

    fun edit(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Редагувати"
        AppLanguage.EN -> "Edit"
        AppLanguage.PL -> "Edytuj"
        AppLanguage.RU -> "Редактировать"
        AppLanguage.KK -> "Өңдеу"
    }

    fun preview(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Перегляд"
        AppLanguage.EN -> "Preview"
        AppLanguage.PL -> "Podgląd"
        AppLanguage.RU -> "Просмотр"
        AppLanguage.KK -> "Алдын ала қарау"
    }

    fun delete(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Видалити"
        AppLanguage.EN -> "Delete"
        AppLanguage.PL -> "Usuń"
        AppLanguage.RU -> "Удалить"
        AppLanguage.KK -> "Жою"
    }

    fun pin(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Закріпити"
        AppLanguage.EN -> "Pin"
        AppLanguage.PL -> "Przypnij"
        AppLanguage.RU -> "Закрепить"
        AppLanguage.KK -> "Бекіту"
    }

    fun dictate(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Диктувати"
        AppLanguage.EN -> "Dictate"
        AppLanguage.PL -> "Dyktuj"
        AppLanguage.RU -> "Диктовать"
        AppLanguage.KK -> "Дауыспен енгізу"
    }

    fun autoSaved(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Збережено"
        AppLanguage.EN -> "Saved"
        AppLanguage.PL -> "Zapisano"
        AppLanguage.RU -> "Сохранено"
        AppLanguage.KK -> "Сақталды"
    }

    fun unsavedTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Незбережені зміни"
        AppLanguage.EN -> "Unsaved changes"
        AppLanguage.PL -> "Niezapisane zmiany"
        AppLanguage.RU -> "Несохранённые изменения"
        AppLanguage.KK -> "Сақталмаған өзгерістер"
    }

    fun unsavedBody(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Зберегти зміни перед виходом?"
        AppLanguage.EN -> "Save changes before leaving?"
        AppLanguage.PL -> "Zapisać zmiany przed wyjściem?"
        AppLanguage.RU -> "Сохранить изменения перед выходом?"
        AppLanguage.KK -> "Шығар алдында өзгерістерді сақтау керек пе?"
    }

    fun deleteConfirmTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Видалити запис?"
        AppLanguage.EN -> "Delete entry?"
        AppLanguage.PL -> "Usunąć wpis?"
        AppLanguage.RU -> "Удалить запись?"
        AppLanguage.KK -> "Жазбаны жою керек пе?"
    }

    fun deleteConfirmBody(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Цю дію неможливо скасувати."
        AppLanguage.EN -> "This action cannot be undone."
        AppLanguage.PL -> "Tej operacji nie można cofnąć."
        AppLanguage.RU -> "Это действие невозможно отменить."
        AppLanguage.KK -> "Бұл әрекетті қайтару мүмкін емес."
    }

    fun allEntries(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Усі дні"
        AppLanguage.EN -> "All days"
        AppLanguage.PL -> "Wszystkie"
        AppLanguage.RU -> "Все дни"
        AppLanguage.KK -> "Барлық күндер"
    }

    fun syncTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Синхронізація (LAN)"
        AppLanguage.EN -> "LAN Sync"
        AppLanguage.PL -> "Synchronizacja (LAN)"
        AppLanguage.RU -> "Синхронизация (LAN)"
        AppLanguage.KK -> "Синхрондау (LAN)"
    }

    fun syncStandalone(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Автономний режим. Відскануйте QR-код у десктопному Journal, щоб прив'язати ПК і ввімкнути шифровану синхронізацію в локальній мережі."
        AppLanguage.EN -> "Standalone mode. Scan the QR code from Desktop Journal to pair your PC and enable encrypted local Wi-Fi sync."
        AppLanguage.PL -> "Tryb autonomiczny. Zeskanuj kod QR z wersji komputerowej Journal, aby sparować PC i włączyć szyfrowaną synchronizację LAN."
        AppLanguage.RU -> "Автономный режим. Отсканируйте QR-код в десктопном Journal, чтобы привязать ПК и включить шифрованную синхронизацию в локальной сети."
        AppLanguage.KK -> "Дербес режим. ДК-ді байланыстырып, жергілікті желіде шифрланған синхрондауды қосу үшін Journal ДК нұсқасындағы QR-кодты сканерлеңіз."
    }

    fun scanQr(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Сканувати QR-код з ПК"
        AppLanguage.EN -> "Scan QR code from PC"
        AppLanguage.PL -> "Zeskanuj kod QR z PC"
        AppLanguage.RU -> "Сканировать QR-код с ПК"
        AppLanguage.KK -> "ДК-ден QR-кодты сканерлеу"
    }

    fun pairManualHint(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Або вставте код journal-pair://v1?..."
        AppLanguage.EN -> "Or paste journal-pair://v1?..."
        AppLanguage.PL -> "Lub wklej journal-pair://v1?..."
        AppLanguage.RU -> "Или вставьте код journal-pair://v1?..."
        AppLanguage.KK -> "Немесе journal-pair://v1?... кодын қойыңыз"
    }

    fun pairButton(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Прив'язати"
        AppLanguage.EN -> "Pair"
        AppLanguage.PL -> "Sparuj"
        AppLanguage.RU -> "Привязать"
        AppLanguage.KK -> "Байланыстыру"
    }

    fun syncNow(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Синхронізувати"
        AppLanguage.EN -> "Sync now"
        AppLanguage.PL -> "Synchronizuj"
        AppLanguage.RU -> "Синхронизировать"
        AppLanguage.KK -> "Синхрондау"
    }

    fun unpair(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Відв'язати"
        AppLanguage.EN -> "Unpair"
        AppLanguage.PL -> "Rozłącz"
        AppLanguage.RU -> "Отвязать"
        AppLanguage.KK -> "Ажырату"
    }

    fun neverSynced(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "ще не синхронізувався"
        AppLanguage.EN -> "not synced yet"
        AppLanguage.PL -> "jeszcze nie zsynchronizowano"
        AppLanguage.RU -> "ещё не синхронизировался"
        AppLanguage.KK -> "әлі синхрондалмаған"
    }

    fun settingsTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Налаштування"
        AppLanguage.EN -> "Settings"
        AppLanguage.PL -> "Ustawienia"
        AppLanguage.RU -> "Настройки"
        AppLanguage.KK -> "Баптаулар"
    }

    fun themeLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Тема оформлення"
        AppLanguage.EN -> "Theme"
        AppLanguage.PL -> "Motyw"
        AppLanguage.RU -> "Тема оформления"
        AppLanguage.KK -> "Тақырып"
    }

    fun themeName(mode: JournalThemeMode, l: AppLanguage) = when (mode) {
        JournalThemeMode.MORNING -> when (l) {
            AppLanguage.UK -> "Ранок"
            AppLanguage.EN -> "Morning"
            AppLanguage.PL -> "Ranek"
            AppLanguage.RU -> "Утро"
            AppLanguage.KK -> "Таң"
        }
        JournalThemeMode.DAY -> when (l) {
            AppLanguage.UK -> "День"
            AppLanguage.EN -> "Day"
            AppLanguage.PL -> "Dzień"
            AppLanguage.RU -> "День"
            AppLanguage.KK -> "Күн"
        }
        JournalThemeMode.EVENING -> when (l) {
            AppLanguage.UK -> "Вечір"
            AppLanguage.EN -> "Evening"
            AppLanguage.PL -> "Wieczór"
            AppLanguage.RU -> "Вечер"
            AppLanguage.KK -> "Кеш"
        }
        JournalThemeMode.NIGHT -> when (l) {
            AppLanguage.UK -> "Ніч"
            AppLanguage.EN -> "Night"
            AppLanguage.PL -> "Noc"
            AppLanguage.RU -> "Ночь"
            AppLanguage.KK -> "Түн"
        }
    }

    fun languageLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Мова інтерфейсу"
        AppLanguage.EN -> "Language"
        AppLanguage.PL -> "Język"
        AppLanguage.RU -> "Язык интерфейса"
        AppLanguage.KK -> "Интерфейс тілі"
    }

    fun reminderLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "М'яке вечірнє нагадування (21:00)"
        AppLanguage.EN -> "Gentle evening reminder (21:00)"
        AppLanguage.PL -> "Delikatne przypomnienie (21:00)"
        AppLanguage.RU -> "Мягкое вечернее напоминание (21:00)"
        AppLanguage.KK -> "Кешкі жұмсақ еске салу (21:00)"
    }

    fun reminderNotificationBody(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Кілька хвилин тиші — запишіть думки за сьогодні."
        AppLanguage.EN -> "A quiet moment — capture a few thoughts from today."
        AppLanguage.PL -> "Chwila spokoju — zapisz kilka myśli z dzisiejszego dnia."
        AppLanguage.RU -> "Несколько минут тишины — запишите мысли за сегодня."
        AppLanguage.KK -> "Бірнеше минут тыныштық — бүгінгі ойларыңызды жазып қойыңыз."
    }

    fun backupLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Експорт та імпорт"
        AppLanguage.EN -> "Export & Import"
        AppLanguage.PL -> "Eksport i import"
        AppLanguage.RU -> "Экспорт и импорт"
        AppLanguage.KK -> "Экспорт және импорт"
    }

    fun exportJson(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "JSON"
        AppLanguage.EN -> "JSON"
        AppLanguage.PL -> "JSON"
        AppLanguage.RU -> "JSON"
        AppLanguage.KK -> "JSON"
    }

    fun exportMd(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Markdown"
        AppLanguage.EN -> "Markdown"
        AppLanguage.PL -> "Markdown"
        AppLanguage.RU -> "Markdown"
        AppLanguage.KK -> "Markdown"
    }

    fun exportPdf(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "PDF (Lora)"
        AppLanguage.EN -> "PDF (Lora)"
        AppLanguage.PL -> "PDF (Lora)"
        AppLanguage.RU -> "PDF (Lora)"
        AppLanguage.KK -> "PDF (Lora)"
    }

    fun importBackup(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Імпорт (Journal / Day One / Diarium / Journey)"
        AppLanguage.EN -> "Import (Journal / Day One / Diarium / Journey)"
        AppLanguage.PL -> "Import (Journal / Day One / Diarium / Journey)"
        AppLanguage.RU -> "Импорт (Journal / Day One / Diarium / Journey)"
        AppLanguage.KK -> "Импорт (Journal / Day One / Diarium / Journey)"
    }

    fun checkUpdates(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Перевірити оновлення"
        AppLanguage.EN -> "Check for updates"
        AppLanguage.PL -> "Sprawdź aktualizacje"
        AppLanguage.RU -> "Проверить обновления"
        AppLanguage.KK -> "Жаңартуларды тексеру"
    }

    fun updateAvailable(version: String, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Доступна версія v$version"
        AppLanguage.EN -> "Update available: v$version"
        AppLanguage.PL -> "Dostępna aktualizacja v$version"
        AppLanguage.RU -> "Доступна версия v$version"
        AppLanguage.KK -> "Жаңа нұсқа қолжетімді: v$version"
    }

    fun updateNow(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Оновити"
        AppLanguage.EN -> "Update"
        AppLanguage.PL -> "Aktualizuj"
        AppLanguage.RU -> "Обновить"
        AppLanguage.KK -> "Жаңарту"
    }

    fun later(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Пізніше"
        AppLanguage.EN -> "Later"
        AppLanguage.PL -> "Później"
        AppLanguage.RU -> "Позже"
        AppLanguage.KK -> "Кейінірек"
    }

    fun upToDate(version: String, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "У вас найновіша версія v$version"
        AppLanguage.EN -> "You are on the latest version v$version"
        AppLanguage.PL -> "Masz najnowszą wersję v$version"
        AppLanguage.RU -> "У вас последняя версия v$version"
        AppLanguage.KK -> "Сізде соңғы нұсқа v$version"
    }

    fun weekdaysShort(l: AppLanguage): List<String> = when (l) {
        AppLanguage.UK -> listOf("Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Нд")
        AppLanguage.PL -> listOf("Pn", "Wt", "Śr", "Cz", "Pt", "So", "Nd")
        AppLanguage.EN -> listOf("Mo", "Tu", "We", "Th", "Fr", "Sa", "Su")
        AppLanguage.RU -> listOf("Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс")
        AppLanguage.KK -> listOf("Дс", "Сс", "Ср", "Бс", "Жм", "Сб", "Жс")
    }

    fun notebookLabel(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Щоденник"
        AppLanguage.EN -> "Notebook"
        AppLanguage.PL -> "Notatnik"
        AppLanguage.RU -> "Дневник"
        AppLanguage.KK -> "Күнделік"
    }

    fun allNotebooks(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Усі"
        AppLanguage.EN -> "All"
        AppLanguage.PL -> "Wszystkie"
        AppLanguage.RU -> "Все"
        AppLanguage.KK -> "Барлығы"
    }

    fun defaultNotebook(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Особистий"
        AppLanguage.EN -> "Personal"
        AppLanguage.PL -> "Osobisty"
        AppLanguage.RU -> "Личный"
        AppLanguage.KK -> "Жеке"
    }

    fun notebookPlaceholder(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Щоденник: Особистий (або напр. Робота, Сни)..."
        AppLanguage.EN -> "Notebook: Personal (or e.g. Work, Dreams)..."
        AppLanguage.PL -> "Notatnik: Osobisty (lub np. Praca, Sny)..."
        AppLanguage.RU -> "Дневник: Личный (или напр. Работа, Сны)..."
        AppLanguage.KK -> "Күнделік: Жеке (немесе мыс. Жұмыс, Түстер)..."
    }

    fun copy(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Копіювати"
        AppLanguage.EN -> "Copy"
        AppLanguage.PL -> "Kopiuj"
        AppLanguage.RU -> "Копировать"
        AppLanguage.KK -> "Көшіру"
    }

    fun copied(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Скопійовано в буфер обміну"
        AppLanguage.EN -> "Copied to clipboard"
        AppLanguage.PL -> "Skopiowano do schowka"
        AppLanguage.RU -> "Скопировано в буфер обмена"
        AppLanguage.KK -> "Алмасу буферіне көшірілді"
    }

    fun selectAll(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Усі"
        AppLanguage.EN -> "All"
        AppLanguage.PL -> "Wszystkie"
        AppLanguage.RU -> "Все"
        AppLanguage.KK -> "Барлығы"
    }

    fun selectedCount(count: Int, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Обрано: $count"
        AppLanguage.EN -> "Selected: $count"
        AppLanguage.PL -> "Zaznaczono: $count"
        AppLanguage.RU -> "Выбрано: $count"
        AppLanguage.KK -> "Таңдалды: $count"
    }

    fun moveNotebook(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "У щоденник"
        AppLanguage.EN -> "Move"
        AppLanguage.PL -> "Przenieś"
        AppLanguage.RU -> "В дневник"
        AppLanguage.KK -> "Күнделікке"
    }

    fun exportTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Експорт записів"
        AppLanguage.EN -> "Export Entries"
        AppLanguage.PL -> "Eksport wpisów"
        AppLanguage.RU -> "Экспорт записей"
        AppLanguage.KK -> "Жазбаларды экспорттау"
    }

    fun exportSource(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Що експортувати"
        AppLanguage.EN -> "Source"
        AppLanguage.PL -> "Źródło"
        AppLanguage.RU -> "Что экспортировать"
        AppLanguage.KK -> "Нені экспорттау"
    }

    fun exportFormat(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Формат (розширення підставляється автоматично)"
        AppLanguage.EN -> "Format (extension added automatically)"
        AppLanguage.PL -> "Format (rozszerzenie dodawane automatycznie)"
        AppLanguage.RU -> "Формат (расширение подставляется автоматически)"
        AppLanguage.KK -> "Формат (кеңейтім автоматты түрде қосылады)"
    }

    fun exportNow(count: Int, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Експортувати ($count)"
        AppLanguage.EN -> "Export ($count)"
        AppLanguage.PL -> "Eksportuj ($count)"
        AppLanguage.RU -> "Экспортировать ($count)"
        AppLanguage.KK -> "Экспорттау ($count)"
    }

    fun importTitle(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Імпорт із прев'ю"
        AppLanguage.EN -> "Import Preview"
        AppLanguage.PL -> "Podgląd importu"
        AppLanguage.RU -> "Импорт с предпросмотром"
        AppLanguage.KK -> "Алдын ала қарап импорттау"
    }

    fun pickImportFile(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Обрати файл (JSON / MD / ZIP)"
        AppLanguage.EN -> "Choose file (JSON / MD / ZIP)"
        AppLanguage.PL -> "Wybierz plik (JSON / MD / ZIP)"
        AppLanguage.RU -> "Выбрать файл (JSON / MD / ZIP)"
        AppLanguage.KK -> "Файлды таңдау (JSON / MD / ZIP)"
    }

    fun targetNotebookHint(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Нотатник (необов'язково, інакше як у файлі)"
        AppLanguage.EN -> "Target notebook (optional)"
        AppLanguage.PL -> "Docelowy notatnik (opcjonalnie)"
        AppLanguage.RU -> "Дневник (необязательно, иначе как в файле)"
        AppLanguage.KK -> "Күнделік (міндетті емес, әйтпесе файлдағыдай)"
    }

    fun extraTagHint(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Додати #тег усім (необов'язково)"
        AppLanguage.EN -> "Add #tag to all (optional)"
        AppLanguage.PL -> "Dodaj #tag do wszystkich (opcjonalnie)"
        AppLanguage.RU -> "Добавить #тег всем (необязательно)"
        AppLanguage.KK -> "Барлығына #тег қосу (міндетті емес)"
    }

    fun importNow(count: Int, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Імпортувати ($count)"
        AppLanguage.EN -> "Import ($count)"
        AppLanguage.PL -> "Importuj ($count)"
        AppLanguage.RU -> "Импортировать ($count)"
        AppLanguage.KK -> "Импорттау ($count)"
    }

    fun syncedAt(time: String, l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Синхр. · $time"
        AppLanguage.EN -> "Synced · $time"
        AppLanguage.PL -> "Synchr. · $time"
        AppLanguage.RU -> "Синхр. · $time"
        AppLanguage.KK -> "Синхр. · $time"
    }

    fun autoSyncHint(l: AppLanguage) = when (l) {
        AppLanguage.UK -> "Автоматична синхронізація при відкритті, збереженні та по Wi-Fi активна."
        AppLanguage.EN -> "Automatic sync on open, save, and Wi-Fi is active."
        AppLanguage.PL -> "Automatyczna synchronizacja przy otwarciu, zapisie i Wi-Fi jest aktywna."
        AppLanguage.RU -> "Автоматическая синхронизация при открытии, сохранении и по Wi-Fi активна."
        AppLanguage.KK -> "Ашқанда, сақтағанда және Wi-Fi арқылы автоматты синхрондау белсенді."
    }
}
