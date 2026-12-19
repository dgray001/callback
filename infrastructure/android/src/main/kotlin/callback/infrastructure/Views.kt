package callback.infrastructure

import android.content.Context
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.Drawable
import android.graphics.drawable.StateListDrawable
import android.text.InputType
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.widget.EditText
import android.widget.GridLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

public fun Context.column(vararg children: View): LinearLayout =
    LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        children.forEach(::addView)
    }

public fun Context.row(vararg children: View): LinearLayout =
    LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        children.forEach(::addView)
    }

public fun <T : View> T.onKeys(bindings: Map<Int, () -> Unit>): T =
    apply {
        setOnKeyListener { _: View, keyCode: Int, event: KeyEvent ->
            val action: (() -> Unit)? = bindings[keyCode]
            if (action != null && event.action == KeyEvent.ACTION_DOWN) action()
            action != null
        }
    }

public fun Context.scrolling(content: View): ScrollView = ScrollView(this).apply { addView(content) }

public fun Context.label(
    text: String,
    sizeSp: Float = TextSizeSp.BODY,
    color: Int = Palette.TEXT,
): TextView =
    TextView(this).apply {
        this.text = text
        textSize = sizeSp
        setTextColor(color)
        setPadding(dp(SpacingDp.MEDIUM), dp(SpacingDp.SMALL), dp(SpacingDp.MEDIUM), dp(SpacingDp.SMALL))
    }

public fun Context.actionButton(
    text: String,
    onClick: () -> Unit,
): TextView = label(text).selectable(onClick = onClick)

public fun <T : View> T.selectable(
    idleColor: Int = Palette.SURFACE,
    onClick: () -> Unit,
): T =
    apply {
        isFocusable = true
        isClickable = true
        background = focusHighlight(idleColor)
        setOnClickListener { onClick() }
    }

public fun Context.textField(
    hint: String,
    inputType: Int = InputType.TYPE_CLASS_TEXT,
): EditText =
    EditText(this).apply {
        this.hint = hint
        this.inputType = inputType
        textSize = TextSizeSp.BODY
        setTextColor(Palette.TEXT)
        setHintTextColor(Palette.MUTED_TEXT)
        setSingleLine()
        background = focusHighlight()
    }

public fun Context.columnsFitting(minColumnWidthDp: Int): Int = maxOf(1, resources.configuration.screenWidthDp / minColumnWidthDp)

public fun Context.grid(columns: Int): GridLayout = GridLayout(this).apply { columnCount = columns }

public fun <T : View> T.gridCell(): T =
    apply {
        val stretchedColumn: GridLayout.Spec = GridLayout.spec(GridLayout.UNDEFINED, 1f)
        layoutParams =
            GridLayout.LayoutParams(GridLayout.spec(GridLayout.UNDEFINED), stretchedColumn).apply {
                width = 0
                setMargins(
                    context.dp(SpacingDp.SMALL),
                    context.dp(SpacingDp.SMALL),
                    context.dp(SpacingDp.SMALL),
                    context.dp(SpacingDp.SMALL),
                )
            }
    }

public fun Context.pixelArt(
    drawable: Int,
    sourcePixels: Int,
    maxSizeDp: Int,
): ImageView =
    ImageView(this).apply {
        val image: Drawable = resources.getDrawable(drawable, theme).mutate()
        image.isFilterBitmap = false
        setImageDrawable(image)
        val sizePx: Int = sourcePixels * maxOf(1, dp(maxSizeDp) / sourcePixels)
        layoutParams = ViewGroup.LayoutParams(sizePx, sizePx)
    }

public fun <T : View> T.weighted(): T = apply { layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f) }

public fun ViewGroup.replaceChildren(children: List<View>) {
    val focusedIndex: Int = indexOfChild(focusedChild)
    removeAllViews()
    children.forEach(::addView)
    if (focusedIndex >= 0 && childCount > 0) {
        getChildAt(minOf(focusedIndex, childCount - 1)).requestFocus()
    }
}

private fun focusHighlight(idleColor: Int = Palette.SURFACE): StateListDrawable =
    StateListDrawable().apply {
        addState(intArrayOf(android.R.attr.state_focused), ColorDrawable(Palette.FOCUS))
        addState(intArrayOf(android.R.attr.state_selected), ColorDrawable(Palette.SELECTED))
        addState(intArrayOf(), ColorDrawable(idleColor))
    }
