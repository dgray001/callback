package callback.od.notes

import android.content.Intent
import android.text.TextUtils
import android.view.Gravity
import android.view.View
import android.widget.FrameLayout
import android.widget.GridLayout
import android.widget.LinearLayout
import android.widget.TextView
import callback.infrastructure.CallbackActivity
import callback.infrastructure.Palette
import callback.infrastructure.TextSizeSp
import callback.infrastructure.actionButton
import callback.infrastructure.column
import callback.infrastructure.columnsFitting
import callback.infrastructure.grid
import callback.infrastructure.gridCell
import callback.infrastructure.label
import callback.infrastructure.replaceChildren
import callback.infrastructure.scrolling
import callback.infrastructure.selectable
import uniffi.callback_od_notes.Note
import uniffi.callback_od_notes.Notes

class NotesActivity : CallbackActivity() {
    override val isHomeScreen: Boolean = true
    private val notes: Notes by owned { Notes(device.documents()) }
    private lateinit var emptyLine: TextView
    private lateinit var cards: GridLayout

    override fun createContent(): View {
        emptyLine = label("No notes yet", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        cards = grid(columnsFitting(CARD_MIN_WIDTH_DP))
        return scrolling(
            column(
                actionButton("New note") { startActivity(Intent(this, NewNoteActivity::class.java)) },
                emptyLine,
                cards,
            ),
        )
    }

    override fun refresh() {
        reportingFailures {
            val all: List<Note> = notes.notes()
            emptyLine.visibility = if (all.isEmpty()) View.VISIBLE else View.GONE
            cards.replaceChildren(all.map { note: Note -> noteCard(note) })
        }
    }

    private fun noteCard(note: Note): View {
        val name: TextView =
            label(note.name, TextSizeSp.CAPTION).apply {
                gravity = Gravity.CENTER
                maxLines = 2
                ellipsize = TextUtils.TruncateAt.END
            }
        val face: LinearLayout = column(noteIcon(note.icon, CARD_ICON_SIZE_DP), name).apply { gravity = Gravity.CENTER_HORIZONTAL }
        val badge: View = sharingBadge(note.shared, BADGE_SIZE_DP)
        return FrameLayout(this)
            .apply {
                addView(face)
                addView(badge, FrameLayout.LayoutParams(badge.layoutParams).apply { gravity = Gravity.TOP or Gravity.END })
            }.selectable { openNote(note.id, note.kind) }
            .gridCell()
    }

    private companion object {
        const val CARD_MIN_WIDTH_DP: Int = 96
        const val CARD_ICON_SIZE_DP: Int = 48
        const val BADGE_SIZE_DP: Int = 16
    }
}
