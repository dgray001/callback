package callback.infrastructure.keys

import android.content.Context
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView
import callback.infrastructure.Palette
import callback.infrastructure.TextSizeSp
import callback.infrastructure.label
import callback.infrastructure.row

public data class SoftKeys(
    val left: String?,
    val center: String?,
    val right: String?,
)

internal class SoftKeyBar(
    context: Context,
    onLeft: () -> Unit,
    onRight: () -> Unit,
) {
    private val left: TextView = context.softKeyLabel(Gravity.START).apply { setOnClickListener { onLeft() } }
    private val center: TextView = context.softKeyLabel(Gravity.CENTER)
    private val right: TextView = context.softKeyLabel(Gravity.END).apply { setOnClickListener { onRight() } }
    val view: LinearLayout = context.row(left, center, right).apply { setBackgroundColor(Palette.SOFT_KEY_BAR) }

    fun show(keys: SoftKeys) {
        left.showOrHide(keys.left)
        center.showOrHide(keys.center)
        right.showOrHide(keys.right)
    }
}

private fun Context.softKeyLabel(alignment: Int): TextView =
    label("", TextSizeSp.CAPTION, Palette.TEXT).apply {
        gravity = alignment
        layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
    }

private fun TextView.showOrHide(text: String?) {
    this.text = text.orEmpty()
    visibility = if (text == null) View.INVISIBLE else View.VISIBLE
}
