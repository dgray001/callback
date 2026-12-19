package callback.od.notes

import android.view.KeyEvent
import android.view.View
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import callback.infrastructure.CallbackActivity
import callback.infrastructure.Palette
import callback.infrastructure.TextSizeSp
import callback.infrastructure.actionButton
import callback.infrastructure.column
import callback.infrastructure.label
import callback.infrastructure.onKeys
import callback.infrastructure.replaceChildren
import callback.infrastructure.scrolling
import callback.infrastructure.textField
import uniffi.callback_od_notes.Note
import uniffi.callback_od_notes.NoteItem
import uniffi.callback_od_notes.Notes

class ListActivity : CallbackActivity() {
    private val notes: Notes by owned { Notes(device.documents()) }
    private val noteId: String by lazy { intent.getStringExtra(NOTE_ID_EXTRA).orEmpty() }
    private lateinit var titleLine: TextView
    private lateinit var itemField: EditText
    private lateinit var itemRows: LinearLayout

    override fun createContent(): View {
        titleLine = label("", TextSizeSp.TITLE)
        itemField = textField("New item")
        itemRows = column()
        return scrolling(
            column(
                headerWithBack(titleLine),
                itemField,
                actionButton("Add item") { addItem() },
                actionButton("Remove checked") { mutate { notes.removeChecked(noteId) } },
                label("On an item: OK check, # more, * less, Clear delete", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                itemRows,
            ),
        )
    }

    override fun refresh() {
        reportingFailures {
            val note: Note = notes.note(noteId) ?: return@reportingFailures finish()
            titleLine.text = note.name
            itemRows.replaceChildren(notes.items(noteId).map { item: NoteItem -> itemRow(item) })
        }
    }

    private fun addItem() {
        mutate { if (notes.add(noteId, itemField.text.toString())) itemField.text.clear() }
    }

    private fun itemRow(item: NoteItem): View {
        val marker: String = if (item.checked) "[x]" else "[ ]"
        val quantity: String = if (item.quantity > 1u) " x${item.quantity}" else ""
        val remove: () -> Unit = { mutate { notes.remove(noteId, item.id) } }
        return actionButton("$marker ${item.name}$quantity") {
            mutate { notes.toggle(noteId, item.id) }
        }.onKeys(
            mapOf(
                KeyEvent.KEYCODE_POUND to { mutate { notes.changeQuantity(noteId, item.id, 1L) } },
                KeyEvent.KEYCODE_STAR to { mutate { notes.changeQuantity(noteId, item.id, -1L) } },
                KeyEvent.KEYCODE_DEL to remove,
                KeyEvent.KEYCODE_CLEAR to remove,
            ),
        )
    }
}
