package callback.od.notes

import android.content.Intent
import android.view.View
import android.widget.GridLayout
import android.widget.TextView
import callback.infrastructure.CallbackActivity
import callback.infrastructure.Palette
import callback.infrastructure.TextSizeSp
import callback.infrastructure.actionButton
import callback.infrastructure.column
import callback.infrastructure.columnsFitting
import callback.infrastructure.grid
import callback.infrastructure.keys.MenuOption
import callback.infrastructure.label
import callback.infrastructure.replaceChildren
import callback.infrastructure.scrolling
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
                actionButton("New note") { startActivity(Intent(this, NoteFormActivity::class.java)) },
                emptyLine,
                cards,
            ),
        )
    }

    override fun refresh() {
        reportingFailures {
            val all: List<Note> = notes.notes()
            emptyLine.visibility = if (all.isEmpty()) View.VISIBLE else View.GONE
            cards.replaceChildren(
                all.map { note: Note ->
                    noteCard(note, onOpen = { openNote(note.id, note.kind) }, onOptions = ::openOptions)
                },
            )
        }
    }

    override fun options(target: View?): List<MenuOption> {
        val showDeleted: MenuOption = MenuOption.Action("Show deleted") { startActivity(Intent(this, DeletedNotesActivity::class.java)) }
        val noteId: String = target?.tag as? String ?: return listOf(showDeleted)
        val edit: Intent = Intent(this, NoteFormActivity::class.java).putExtra(NOTE_ID_EXTRA, noteId)
        return listOf(
            MenuOption.Action("Edit") { startActivity(edit) },
            MenuOption.Submenu("Delete", listOf(MenuOption.Action("Confirm delete") { notes.delete(noteId) })),
            MenuOption.Separator,
            showDeleted,
        )
    }
}
