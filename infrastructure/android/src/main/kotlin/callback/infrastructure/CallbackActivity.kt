package callback.infrastructure

import android.app.Activity
import android.os.Bundle
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.TextView
import callback.infrastructure.keys.MenuOption
import callback.infrastructure.keys.OptionsPanel
import callback.infrastructure.keys.PhoneKey
import callback.infrastructure.keys.SoftKeyBar
import callback.infrastructure.keys.SoftKeys
import uniffi.callback_infrastructure.AppEvent
import uniffi.callback_infrastructure.Device
import uniffi.callback_infrastructure.recordAppEvent

public abstract class CallbackActivity : Activity() {
    private lateinit var statusLine: TextView
    private lateinit var softKeyBar: SoftKeyBar
    private lateinit var content: View
    private lateinit var optionsPanel: OptionsPanel
    private var focusBeforeOptions: View? = null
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

    protected open fun options(target: View?): List<MenuOption> = emptyList()

    protected open fun softKeys(): SoftKeys =
        SoftKeys(
            left = if (isHomeScreen) null else BACK_LABEL,
            center = null,
            right = if (options(currentFocus).isEmpty()) null else OPTIONS_LABEL,
        )

    public open fun onDocumentsChanged() {
        redraw()
    }

    public open fun onSyncStatusChanged() {}

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        statusLine = label("", TextSizeSp.CAPTION, Palette.ERROR_TEXT).apply { visibility = View.GONE }
        softKeyBar = SoftKeyBar(this, onLeft = ::onLeftSoftKey, onRight = ::onRightSoftKey)
        optionsPanel = OptionsPanel(this, runAction = ::mutate, onOpenChanged = ::onOptionsOpenChanged)
        content = createContent()
        val screen: FrameLayout = FrameLayout(this).apply { addView(content) }.apply { addView(optionsPanel.view) }
        val root: View = column(screen.weighted(), statusLine, softKeyBar.view)
        root.viewTreeObserver.addOnGlobalFocusChangeListener { _: View?, focused: View? ->
            if (focused !is EditText) closeTextInput()
            showSoftKeys()
        }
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

    private fun handleSoftKey(event: KeyEvent): Boolean {
        val pressed: Boolean = event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0
        val handled: Boolean =
            when (event.keyCode) {
                PhoneKey.LEFT_SOFT -> optionsPanel.isOpen || isHomeScreen
                PhoneKey.RIGHT_SOFT -> optionsPanel.isOpen || softKeys().right != null
                else -> false
            }
        if (handled && pressed) {
            if (event.keyCode == PhoneKey.LEFT_SOFT) onLeftSoftKey() else onRightSoftKey()
        }
        return handled
    }

    private fun onLeftSoftKey() {
        when {
            optionsPanel.isOpen -> optionsPanel.back()
            !isHomeScreen -> finish()
        }
    }

    private fun onRightSoftKey() {
        if (optionsPanel.isOpen) optionsPanel.close() else openOptions()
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
        showSoftKeys()
    }

    private fun showSoftKeys() {
        softKeyBar.show(if (optionsPanel.isOpen) SoftKeys(BACK_LABEL, null, CLOSE_LABEL) else softKeys())
    }

    protected fun openOptions(target: View? = null) {
        focusBeforeOptions = currentFocus
        val available: List<MenuOption> = options(target ?: currentFocus)
        if (available.isNotEmpty()) optionsPanel.open(available)
    }

    private fun onOptionsOpenChanged(open: Boolean) {
        (content as? ViewGroup)?.descendantFocusability =
            if (open) ViewGroup.FOCUS_BLOCK_DESCENDANTS else ViewGroup.FOCUS_AFTER_DESCENDANTS
        if (!open) focusBeforeOptions?.requestFocus()
        showSoftKeys()
    }

    private fun closeTextInput() {
        getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(window.decorView.windowToken, 0)
    }

    private fun showError(text: String) {
        statusLine.text = text
        statusLine.visibility = View.VISIBLE
    }

    private companion object {
        const val BACK_LABEL: String = "Back"
        const val OPTIONS_LABEL: String = "Options"
        const val CLOSE_LABEL: String = "Close"
    }
}
