package io.nindor.journal

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context
import android.content.Intent
import android.os.Build
import android.service.quicksettings.TileService
import android.widget.RemoteViews
import androidx.core.app.NotificationCompat
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import uniffi.journal_ffi.JournalCore
import java.io.File
import java.util.Calendar
import java.util.concurrent.TimeUnit

const val EXTRA_QUICK_ACTION = "journal_quick_action"
const val QUICK_ACTION_NEW = "new_entry"
const val QUICK_ACTION_DICTATE = "dictate"
private const val REMINDER_WORK_NAME = "journal_gentle_reminder"
private const val AUTO_SYNC_WORK_NAME = "journal_wifi_auto_sync"
private const val REMINDER_CHANNEL_ID = "journal_reminder_channel"

class JournalQuickWidget : AppWidgetProvider() {
    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray,
    ) {
        for (widgetId in appWidgetIds) {
            val views = RemoteViews(context.packageName, R.layout.widget_journal_quick)

            val newIntent = Intent(context, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
                putExtra(EXTRA_QUICK_ACTION, QUICK_ACTION_NEW)
            }
            val newPi = PendingIntent.getActivity(
                context,
                101,
                newIntent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )

            val dictateIntent = Intent(context, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
                putExtra(EXTRA_QUICK_ACTION, QUICK_ACTION_DICTATE)
            }
            val dictatePi = PendingIntent.getActivity(
                context,
                102,
                dictateIntent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )

            views.setOnClickPendingIntent(R.id.btn_widget_new, newPi)
            views.setOnClickPendingIntent(R.id.btn_widget_dictate, dictatePi)
            appWidgetManager.updateAppWidget(widgetId, views)
        }
    }
}

class JournalQuickTileService : TileService() {
    override fun onClick() {
        super.onClick()
        val intent = Intent(this, MainActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            putExtra(EXTRA_QUICK_ACTION, QUICK_ACTION_NEW)
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            val pi = PendingIntent.getActivity(
                this,
                103,
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            startActivityAndCollapse(pi)
        } else {
            @Suppress("DEPRECATION")
            startActivityAndCollapse(intent)
        }
    }
}

class GentleReminderWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {
    override suspend fun doWork(): Result {
        val prefs = applicationContext.getSharedPreferences("journal_prefs", Context.MODE_PRIVATE)
        if (!prefs.getBoolean("reminder_enabled", false)) {
            return Result.success()
        }
        val lang = AppLanguage.fromCode(prefs.getString("language", "uk"))
        val nm = applicationContext.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager

        val channel = NotificationChannel(
            REMINDER_CHANNEL_ID,
            Strings.reminderLabel(lang),
            NotificationManager.IMPORTANCE_DEFAULT,
        )
        nm.createNotificationChannel(channel)

        val openIntent = Intent(applicationContext, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
            putExtra(EXTRA_QUICK_ACTION, QUICK_ACTION_NEW)
        }
        val pi = PendingIntent.getActivity(
            applicationContext,
            201,
            openIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val notif = NotificationCompat.Builder(applicationContext, REMINDER_CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_launcher_journal)
            .setContentTitle(Strings.appTitle(lang))
            .setContentText(Strings.reminderNotificationBody(lang))
            .setAutoCancel(true)
            .setContentIntent(pi)
            .build()

        runCatching { nm.notify(201, notif) }
        return Result.success()
    }
}

object ReminderScheduler {
    fun sync(context: Context, enabled: Boolean, hour: Int = 21, minute: Int = 0) {
        val wm = WorkManager.getInstance(context)
        if (!enabled) {
            wm.cancelUniqueWork(REMINDER_WORK_NAME)
            return
        }
        val now = Calendar.getInstance()
        val target = Calendar.getInstance().apply {
            set(Calendar.HOUR_OF_DAY, hour)
            set(Calendar.MINUTE, minute)
            set(Calendar.SECOND, 0)
            if (before(now)) add(Calendar.DAY_OF_YEAR, 1)
        }
        val initialDelayMs = (target.timeInMillis - now.timeInMillis).coerceAtLeast(60_000L)
        val req = PeriodicWorkRequestBuilder<GentleReminderWorker>(24, TimeUnit.HOURS)
            .setInitialDelay(initialDelayMs, TimeUnit.MILLISECONDS)
            .build()
        wm.enqueueUniquePeriodicWork(
            REMINDER_WORK_NAME,
            ExistingPeriodicWorkPolicy.UPDATE,
            req,
        )
    }
}

/**
 * Battery-friendly Wi-Fi-only background sync worker (runs only when paired peers exist).
 */
class AutoSyncWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {
    override suspend fun doWork(): Result {
        val dbFile = File(applicationContext.filesDir, "journal.db")
        if (!dbFile.exists()) return Result.success()
        val prefs = applicationContext.getSharedPreferences("journal_prefs", Context.MODE_PRIVATE)
        val lang = prefs.getString("language", "uk") ?: "uk"
        runCatching {
            val core = JournalCore.open(dbFile.absolutePath)
            try {
                if (core.hasPairedPeers()) {
                    core.syncAllPeersSilent(lang)
                }
            } finally {
                core.close()
            }
        }
        return Result.success()
    }
}

object AutoSyncScheduler {
    fun sync(context: Context, hasPairedPeers: Boolean) {
        val wm = WorkManager.getInstance(context)
        if (!hasPairedPeers) {
            wm.cancelUniqueWork(AUTO_SYNC_WORK_NAME)
            return
        }
        val constraints = Constraints.Builder()
            .setRequiredNetworkType(NetworkType.UNMETERED)
            .build()
        val req = PeriodicWorkRequestBuilder<AutoSyncWorker>(30, TimeUnit.MINUTES)
            .setConstraints(constraints)
            .build()
        wm.enqueueUniquePeriodicWork(
            AUTO_SYNC_WORK_NAME,
            ExistingPeriodicWorkPolicy.KEEP,
            req,
        )
    }
}
