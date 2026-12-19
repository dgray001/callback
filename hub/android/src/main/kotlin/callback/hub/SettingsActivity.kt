package callback.hub

import android.view.View
import android.widget.EditText
import android.widget.TextView
import callback.infrastructure.CallbackActivity
import callback.infrastructure.KeyStorage
import callback.infrastructure.Palette
import callback.infrastructure.TextSizeSp
import callback.infrastructure.actionButton
import callback.infrastructure.column
import callback.infrastructure.label
import callback.infrastructure.scrolling
import callback.infrastructure.textField
import uniffi.callback_infrastructure.SyncStatus
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

class SettingsActivity : CallbackActivity() {
    private lateinit var ownIdLine: TextView
    private lateinit var keyStorageLine: TextView
    private lateinit var partnerLine: TextView
    private lateinit var syncLine: TextView
    private lateinit var partnerField: EditText

    override fun createContent(): View {
        ownIdLine = label("")
        keyStorageLine = label("", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        partnerLine = label("")
        syncLine = label("", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        partnerField = textField("Partner ID (64 characters, 0-9 a-f)")
        return scrolling(
            column(
                label("Callback", TextSizeSp.TITLE),
                label("This phone", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                ownIdLine,
                keyStorageLine,
                label("Log folder: ${callbackApplication.journalDirectory.path}", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                label("Partner", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                partnerLine,
                partnerField,
                actionButton("Pair") { pair() },
                actionButton("Unpair") { mutate { device.unpair() } },
                actionButton("Sync now") { reportingFailures { device.syncNow() } },
                syncLine,
            ),
        )
    }

    override fun refresh() {
        reportingFailures {
            ownIdLine.text = grouped(device.endpointId())
            keyStorageLine.text = "Key storage: ${describe(callbackApplication.identityVault.keyStorage())}"
            partnerLine.text = device.partnerId()?.let(::grouped) ?: "Not paired"
            syncLine.text = describe(device.status())
        }
    }

    override fun onSyncStatusChanged() {
        reportingFailures { syncLine.text = describe(device.status()) }
    }

    private fun pair() {
        mutate {
            if (device.pair(partnerField.text.toString())) {
                partnerField.text.clear()
            } else {
                partnerField.error = "Not a valid partner ID"
            }
        }
    }

    private fun grouped(id: String): String = id.chunked(ID_GROUP_LENGTH).joinToString(" ")

    private fun describe(status: SyncStatus): String {
        val network: String = if (status.online) "Online" else "Starting"
        val lastSync: String = status.lastSyncedUnixMs?.let { "last sync ${clockTime(it.toLong())}" } ?: "never synced"
        val error: String = status.lastError?.let { "\nError: $it" } ?: ""
        return "$network, $lastSync$error"
    }

    private fun describe(storage: KeyStorage): String =
        when (storage) {
            KeyStorage.STRONGBOX -> "StrongBox security chip"
            KeyStorage.TRUSTED_ENVIRONMENT -> "hardware (trusted environment)"
            KeyStorage.SOFTWARE -> "software only"
            KeyStorage.UNREPORTED -> "not reported before Android 12"
        }

    private fun clockTime(unixMillis: Long): String = Instant.ofEpochMilli(unixMillis).atZone(ZoneId.systemDefault()).format(CLOCK_FORMAT)

    private companion object {
        const val ID_GROUP_LENGTH: Int = 4
        val CLOCK_FORMAT: DateTimeFormatter = DateTimeFormatter.ofPattern("HH:mm:ss")
    }
}
