package callback.infrastructure

import android.app.Application
import android.os.Handler
import android.os.Looper
import uniffi.callback_infrastructure.Device
import uniffi.callback_infrastructure.DeviceListener

public class CallbackApplication : Application() {
    public val identityVault: IdentityVault by lazy { IdentityVault(this) }
    public val device: Device by lazy {
        Device.open(getDatabasePath(DATABASE_FILE).path, identityVault.secretKey(), ForegroundEvents())
    }
    internal var foreground: CallbackActivity? = null
    private val mainHandler: Handler = Handler(Looper.getMainLooper())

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
    }
}
