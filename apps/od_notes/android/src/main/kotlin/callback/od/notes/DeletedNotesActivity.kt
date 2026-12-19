package callback.od.notes

import android.view.View
import android.widget.GridLayout
import android.widget.TextView
import callback.infrastructure.CallbackActivity
import callback.infrastructure.Palette
import callback.infrastructure.TextSizeSp
import callback.infrastructure.column
import callback.infrastructure.columnsFitting
import callback.infrastructure.grid
import callback.infrastructure.keys.MenuOption
import callback.infrastructure.label
import callback.infrastructure.replaceChildren
import callback.infrastructure.scrolling
import uniffi.callback_od_notes.Note
import uniffi.callback_od_notes.Notes

class DeletedNotesActivity : CallbackActivity() {
    private val notes: Notes by owned { Notes(device.documents()) }
    private lateinit var emptyLine: TextView
    private lateinit var cards: GridLayout

    override fun createContent(): View {
        emptyLine = label("No deleted notes", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        cards = grid(columnsFitting(CARD_MIN_WIDTH_DP))
        return scrolling(column(label("Deleted notes", TextSizeSp.TITLE), emptyLine, cards))
    }

    override fun refresh() {
        reportingFailures {
            val deleted: List<Note> = notes.deletedNotes()
            emptyLine.visibility = if (deleted.isEmpty()) View.VISIBLE else View.GONE
            cards.replaceChildren(deleted.map { note: Note -> noteCard(note, onOpen = ::openOptions, onOptions = ::openOptions) })
        }
    }

    override fun options(target: View?): List<MenuOption> {
        val noteId: String = target?.tag as? String ?: return emptyList()
        return listOf(
            MenuOption.Action("Restore") { notes.restore(noteId) },
            MenuOption.Submenu("Permadelete", listOf(MenuOption.Action("Confirm permadelete") { notes.permadelete(noteId) })),
        )
    }
}
