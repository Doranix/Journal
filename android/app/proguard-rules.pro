# Keep JNA & UniFFI native bridge signatures intact under R8 shrinking
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
-keep class * extends com.sun.jna.Structure { *; }
-keepclassmembers class * extends com.sun.jna.Structure {
    public <fields>;
    public <init>(...);
}
-dontwarn com.sun.jna.**

-keep class uniffi.journal_ffi.** { *; }

# Keep WorkManager workers & Android quick-capture entrypoints instantiated via reflection
-keep class io.nindor.journal.GentleReminderWorker { *; }
-keep class io.nindor.journal.AutoSyncWorker { *; }
-keep class io.nindor.journal.JournalQuickWidget { *; }
-keep class io.nindor.journal.JournalQuickTileService { *; }

# Keep ZXing QR scanner activities/callbacks
-keep class com.journeyapps.barcodescanner.** { *; }
-keep class com.google.zxing.** { *; }
-dontwarn com.google.zxing.**
