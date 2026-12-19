package callback.infrastructure

import android.app.Activity
import android.os.Bundle
import android.view.KeyEvent
import android.view.View
import android.widget.TextView
import uniffi.callback_infrastructure.Device

public abstract class CallbackActivity : Activity() {
    private lateinit var statusLine: TextView
    private val ownedObjects: MutableList<Lazy<AutoCloseable>> = mutableListOf()

    protected val callbackApplication: CallbackApplication
        get() = application as CallbackApplication

    protected val device: Device
        get() = callbackApplication.device

    protected abstract fun createContent(): View

    protected open fun refresh() {}

    public open fun onDocumentsChanged() {
        refresh()
    }

    public open fun onSyncStatusChanged() {}

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        statusLine = label("Last key: none", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        val root: View = column(createContent().weighted(), statusLine)
        root.setBackgroundColor(Palette.BACKGROUND)
        setContentView(root)
        reportingFailures { device }
    }

    override fun onResume() {
        super.onResume()
        callbackApplication.foreground = this
        refresh()
    }

    override fun onPause() {
        if (callbackApplication.foreground === this) {
            callbackApplication.foreground = null
        }
        super.onPause()
    }

    override fun onDestroy() {
        ownedObjects.filter(Lazy<AutoCloseable>::isInitialized).forEach { owned: Lazy<AutoCloseable> -> owned.value.close() }
        super.onDestroy()
    }

    protected fun <T : AutoCloseable> owned(create: () -> T): Lazy<T> = lazy(create).also(ownedObjects::add)

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if (event.action == KeyEvent.ACTION_DOWN) {
            showStatus("Last key: ${KeyEvent.keyCodeToString(event.keyCode)} (${event.keyCode})", Palette.MUTED_TEXT)
        }
        return super.dispatchKeyEvent(event)
    }

    protected fun databasePath(fileName: String): String = getDatabasePath(fileName).path

    protected fun reportingFailures(action: () -> Unit) {
        try {
            action()
        } catch (failure: Exception) {
            showStatus("Error: ${failure.message}", Palette.ERROR_TEXT)
        }
    }

    protected fun mutate(action: () -> Unit) {
        reportingFailures(action)
        refresh()
    }

    private fun showStatus(
        text: String,
        color: Int,
    ) {
        statusLine.text = text
        statusLine.setTextColor(color)
    }
}
