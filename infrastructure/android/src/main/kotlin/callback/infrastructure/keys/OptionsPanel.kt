package callback.infrastructure.keys

import android.content.Context
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import callback.infrastructure.Palette
import callback.infrastructure.SpacingDp
import callback.infrastructure.column
import callback.infrastructure.dp
import callback.infrastructure.label
import callback.infrastructure.selectable

public sealed interface MenuOption {
    public data class Action(
        val label: String,
        val run: () -> Unit,
    ) : MenuOption

    public data class Submenu(
        val label: String,
        val options: List<MenuOption>,
    ) : MenuOption

    public data object Separator : MenuOption
}

internal class OptionsPanel(
    private val context: Context,
    private val runAction: (() -> Unit) -> Unit,
    private val onOpenChanged: (Boolean) -> Unit,
) {
    private val levels: MutableList<List<MenuOption>> = mutableListOf()
    private val entries: LinearLayout = context.column().apply { setBackgroundColor(Palette.MENU) }
    val isOpen: Boolean
        get() = levels.isNotEmpty()
    val view: FrameLayout =
        FrameLayout(context).apply {
            val scrim: View = View(context).apply { setBackgroundColor(Palette.SCRIM) }
            addView(scrim.apply { setOnClickListener { close() } })
            val placement: FrameLayout.LayoutParams = FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.BOTTOM)
            addView(entries, placement.apply { leftMargin = context.dp(SpacingDp.LARGE) })
            visibility = View.GONE
        }

    fun open(options: List<MenuOption>) {
        levels.clear()
        push(options)
    }

    fun back() {
        levels.removeAt(levels.lastIndex)
        if (levels.isEmpty()) close() else render()
    }

    fun close() {
        levels.clear()
        entries.removeAllViews()
        view.visibility = View.GONE
        onOpenChanged(false)
    }

    private fun push(options: List<MenuOption>) {
        val opening: Boolean = !isOpen
        levels.add(options)
        if (opening) {
            view.visibility = View.VISIBLE
            onOpenChanged(true)
        }
        render()
    }

    private fun render() {
        entries.removeAllViews()
        levels.last().forEach { option: MenuOption ->
            val height: Int = if (option == MenuOption.Separator) SEPARATOR_HEIGHT_PX else WRAP_CONTENT
            entries.addView(entry(option), LinearLayout.LayoutParams(MATCH_PARENT, height))
        }
        (0 until entries.childCount).map(entries::getChildAt).firstOrNull(View::isFocusable)?.requestFocus()
    }

    private fun entry(option: MenuOption): View =
        when (option) {
            is MenuOption.Action -> selectableEntry(option.label) { choose(option) }
            is MenuOption.Submenu -> selectableEntry(option.label) { choose(option) }
            MenuOption.Separator -> View(context).apply { setBackgroundColor(Palette.MUTED_TEXT) }
        }

    private fun selectableEntry(
        text: String,
        onChoose: () -> Unit,
    ): View =
        context
            .label(text)
            .apply { gravity = Gravity.CENTER }
            .selectable(Palette.MENU, onChoose)

    private fun choose(option: MenuOption) {
        when (option) {
            is MenuOption.Action -> {
                close()
                runAction(option.run)
            }
            is MenuOption.Submenu -> push(option.options)
            MenuOption.Separator -> Unit
        }
    }

    private companion object {
        const val SEPARATOR_HEIGHT_PX: Int = 1
    }
}
