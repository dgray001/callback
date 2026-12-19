package callback.infrastructure

import android.app.Activity
import android.os.Bundle
import android.view.KeyEvent
import android.view.View
import android.widget.TextView
import callback.infrastructure.keys.PhoneKey
import callback.infrastructure.keys.SoftKeyBar
import callback.infrastructure.keys.SoftKeys
import uniffi.callback_infrastructure.AppEvent
import uniffi.callback_infrastructure.Device
import uniffi.callback_infrastructure.recordAppEvent

public abstract class CallbackActivity : Activity() {
    private lateinit var statusLine: TextView
    private lateinit var softKeyBar: SoftKeyBar
    private val ownedObjects: MutableList<Lazy<AutoCloseable>> = mutableListOf()

    protected val callbackApplication: CallbackApplication
        get() = application as CallbackApplication

    protected val device: Device
        get() = callbackApplication.device

    private val screenName: String
        get() = javaClass.simpleName.removeSuffix("Activity")

    protected abstract fun createContent(): View

    protected open fun refresh() {}

    protected open val isHomeScreen: Boolean = false

    protected open fun softKeys(): SoftKeys = SoftKeys(left = if (isHomeScreen) null else BACK_LABEL, center = null, right = null)

    protected open fun onMenuKey() {}

    public open fun onDocumentsChanged() {
        redraw()
    }

    public open fun onSyncStatusChanged() {}

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        statusLine = label("", TextSizeSp.CAPTION, Palette.ERROR_TEXT).apply { visibility = View.GONE }
        softKeyBar = SoftKeyBar(this, onLeft = { if (!isHomeScreen) finish() }, onRight = ::onMenuKey)
        val root: View = column(createContent().weighted(), statusLine, softKeyBar.view)
        root.viewTreeObserver.addOnGlobalFocusChangeListener { _: View?, _: View? -> softKeyBar.show(softKeys()) }
        root.setBackgroundColor(Palette.BACKGROUND)
        setContentView(root)
        reportingFailures { device }
    }

    override fun onResume() {
        super.onResume()
        callbackApplication.foreground = this
        recordAppEvent(AppEvent.Screen(screenName, true))
        redraw()
    }

    override fun onPause() {
        recordAppEvent(AppEvent.Screen(screenName, false))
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
            recordAppEvent(AppEvent.Key(event.keyCode))
            statusLine.visibility = View.GONE
        }
        return handleSoftKey(event) || super.dispatchKeyEvent(event)
    }

    private fun handleSoftKey(event: KeyEvent): Boolean =
        when (event.keyCode) {
            PhoneKey.LEFT_SOFT -> isHomeScreen
            PhoneKey.RIGHT_SOFT -> {
                val hasMenu: Boolean = softKeys().right != null
                if (hasMenu && event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) onMenuKey()
                hasMenu
            }
            else -> false
        }

    protected fun databasePath(fileName: String): String = getDatabasePath(fileName).path

    protected fun reportingFailures(action: () -> Unit) {
        try {
            action()
        } catch (failure: Exception) {
            recordAppEvent(AppEvent.Failure(screenName, failure.toString()))
            showError("Error: ${failure.message}")
        }
    }

    protected fun mutate(action: () -> Unit) {
        reportingFailures(action)
        redraw()
    }

    private fun redraw() {
        refresh()
        softKeyBar.show(softKeys())
    }

    private fun showError(text: String) {
        statusLine.text = text
        statusLine.visibility = View.VISIBLE
    }

    private companion object {
        const val BACK_LABEL: String = "Back"
    }
}
