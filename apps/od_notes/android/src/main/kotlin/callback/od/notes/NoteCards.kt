package callback.od.notes

import android.content.Context
import android.text.TextUtils
import android.view.Gravity
import android.view.View
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import callback.infrastructure.TextSizeSp
import callback.infrastructure.column
import callback.infrastructure.gridCell
import callback.infrastructure.label
import callback.infrastructure.selectable
import uniffi.callback_od_notes.Note

internal const val CARD_MIN_WIDTH_DP: Int = 96
private const val CARD_ICON_SIZE_DP: Int = 48
private const val BADGE_SIZE_DP: Int = 16

internal fun Context.noteCard(
    note: Note,
    onOpen: (View) -> Unit,
    onOptions: (View) -> Unit,
): View {
    val name: TextView =
        label(note.name, TextSizeSp.CAPTION).apply {
            gravity = Gravity.CENTER
            maxLines = 2
            ellipsize = TextUtils.TruncateAt.END
        }
    val face: LinearLayout = column(noteIcon(note.icon, CARD_ICON_SIZE_DP), name).apply { gravity = Gravity.CENTER_HORIZONTAL }
    val badge: View = sharingBadge(note.shared, BADGE_SIZE_DP)
    val card: FrameLayout = FrameLayout(this)
    card.addView(face)
    card.addView(badge, FrameLayout.LayoutParams(badge.layoutParams).apply { gravity = Gravity.TOP or Gravity.END })
    card.tag = note.id
    card.setOnLongClickListener {
        onOptions(card)
        true
    }
    return card.selectable { onOpen(card) }.gridCell()
}
