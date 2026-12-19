package callback.infrastructure

import android.app.Application
import android.os.Build
import android.os.Handler
import android.os.Looper
import uniffi.callback_infrastructure.AppEvent
import uniffi.callback_infrastructure.Device
import uniffi.callback_infrastructure.DeviceListener
import uniffi.callback_infrastructure.openJournal
import uniffi.callback_infrastructure.recordAppEvent
import java.io.File

public class CallbackApplication : Application() {
    public val identityVault: IdentityVault by lazy { IdentityVault(this) }
    public val device: Device by lazy {
        Device.open(getDatabasePath(DATABASE_FILE).path, identityVault.secretKey(), ForegroundEvents())
    }
    internal var foreground: CallbackActivity? = null
    private val mainHandler: Handler = Handler(Looper.getMainLooper())
    public val journalDirectory: File by lazy {
        File(getExternalFilesDirs(null).filterNotNull().lastOrNull() ?: filesDir, JOURNAL_FOLDER)
    }

    override fun onCreate() {
        super.onCreate()
        runCatching { openJournal(journalDirectory.path) }
        val apkModified: Long = File(applicationInfo.sourceDir).lastModified()
        val versionName: String = packageManager.getPackageInfo(packageName, 0).versionName.orEmpty()
        recordAppEvent(AppEvent.Started(apkModified.toULong(), Build.VERSION.SDK_INT.toUInt(), Build.MODEL, versionName))
        val crashHandler: Thread.UncaughtExceptionHandler? = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread: Thread, failure: Throwable ->
            recordAppEvent(AppEvent.Crash(thread.name, failure.stackTraceToString()))
            crashHandler?.uncaughtException(thread, failure)
        }
    }

    private inner class ForegroundEvents : DeviceListener {
        override fun documentsChanged() {
            mainHandler.post { foreground?.onDocumentsChanged() }
        }

        override fun statusChanged() {
            mainHandler.post { foreground?.onSyncStatusChanged() }
        }
    }

    private companion object {
        const val DATABASE_FILE: String = "callback.sqlite3"
        const val JOURNAL_FOLDER: String = "journal"
    }
}
