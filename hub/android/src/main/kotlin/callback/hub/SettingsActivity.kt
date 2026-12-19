package callback.hub

import android.net.wifi.WifiManager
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
import uniffi.callback_infrastructure.PairingStatus
import uniffi.callback_infrastructure.SyncStatus
import java.io.File
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

class SettingsActivity : CallbackActivity() {
    override val isHomeScreen: Boolean = true
    private lateinit var ownIdLine: TextView
    private lateinit var keyStorageLine: TextView
    private lateinit var partnerLine: TextView
    private lateinit var syncLine: TextView
    private lateinit var partnerField: EditText
    private lateinit var pairingLine: TextView
    private lateinit var confirmButton: TextView
    private lateinit var cancelButton: TextView
    private val multicastLock: WifiManager.MulticastLock by lazy {
        val wifi: WifiManager = applicationContext.getSystemService(WifiManager::class.java)
        wifi.createMulticastLock(MULTICAST_LOCK_TAG).apply { setReferenceCounted(false) }
    }

    override fun createContent(): View {
        ownIdLine = label("")
        keyStorageLine = label("", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        partnerLine = label("")
        syncLine = label("", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        partnerField = textField("Partner ID (64 characters, 0-9 a-f)")
        pairingLine = label("", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        confirmButton = actionButton("Codes match") { confirmPairing() }
        cancelButton = actionButton("Cancel pairing") { cancelPairing() }
        return scrolling(
            column(
                label("Callback", TextSizeSp.TITLE),
                label("Version: ${packageManager.getPackageInfo(packageName, 0).versionName}", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                label("This phone", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                ownIdLine,
                keyStorageLine,
                label("Log folder: ${callbackApplication.journalDirectory.path}", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                label("Partner", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                partnerLine,
                pairingLine,
                actionButton("Pair nearby") { startPairing() },
                confirmButton,
                cancelButton,
                partnerField,
                actionButton("Pair by ID") { pair() },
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
            renderPairing()
        }
    }

    override fun onSyncStatusChanged() {
        reportingFailures {
            syncLine.text = describe(device.status())
            renderPairing()
        }
    }

    override fun onDestroy() {
        if (multicastLock.isHeld) multicastLock.release()
        super.onDestroy()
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

    private fun startPairing() {
        reportingFailures {
            multicastLock.acquire()
            device.startPairing(extraBeaconTargets())
        }
    }

    private fun confirmPairing() {
        mutate { device.confirmPairing() }
    }

    private fun cancelPairing() {
        reportingFailures { device.cancelPairing() }
    }

    private fun extraBeaconTargets(): List<String> =
        File(getExternalFilesDir(null), BEACON_TARGETS_FILE).takeIf(File::exists)?.readLines() ?: emptyList()

    private fun renderPairing() {
        val status: PairingStatus = device.pairingStatus()
        val confirming: Boolean = status is PairingStatus.Confirming
        pairingLine.text = describe(status)
        confirmButton.visibility = if (confirming) View.VISIBLE else View.GONE
        cancelButton.visibility = if (confirming || status is PairingStatus.Searching) View.VISIBLE else View.GONE
        if (status !is PairingStatus.Searching && multicastLock.isHeld) multicastLock.release()
    }

    private fun describe(status: PairingStatus): String =
        when (status) {
            is PairingStatus.Idle -> "Pair nearby: both phones on the same Wi-Fi"
            is PairingStatus.Searching -> "Searching this Wi-Fi for the other phone"
            is PairingStatus.Confirming -> "Code ${grouped(status.code)}\nSame code on the other phone? Codes match on both"
            is PairingStatus.Failed -> "Pairing failed: ${status.reason}"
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
        const val MULTICAST_LOCK_TAG: String = "callback-pairing"
        const val BEACON_TARGETS_FILE: String = "beacon-targets"
        val CLOCK_FORMAT: DateTimeFormatter = DateTimeFormatter.ofPattern("HH:mm:ss")
    }
}
