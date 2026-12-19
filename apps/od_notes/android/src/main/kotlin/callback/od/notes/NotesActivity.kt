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

class NotesActivity : CallbackActivity() {
    private val notes: Notes by owned { Notes(device.documents()) }
    private var selectedListId: String? = null
    private lateinit var nameField: EditText
    private lateinit var titleLine: TextView
    private lateinit var itemRows: LinearLayout

    override fun createContent(): View {
        nameField = textField("Item or list name")
        titleLine = label("", TextSizeSp.TITLE)
        itemRows = column()
        return scrolling(
            column(
                titleLine,
                nameField,
                actionButton("Add item") { addItem() },
                actionButton("Next list") { selectNextList() },
                actionButton("New shared list") { createList(shared = true) },
                actionButton("New private list") { createList(shared = false) },
                actionButton("Remove checked") { withSelectedList(notes::removeChecked) },
                label("On an item: OK check, # more, * less, Clear delete", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                itemRows,
            ),
        )
    }

    override fun refresh() {
        reportingFailures {
            val lists: List<Note> = notes.lists()
            val selected: Note? = lists.find { list: Note -> list.id == selectedListId } ?: lists.firstOrNull()
            selectedListId = selected?.id
            titleLine.text = selected?.let { list: Note -> describe(list, lists) } ?: "No lists yet: type a name, then New list"
            val items: List<NoteItem> = selected?.let { list: Note -> notes.items(list.id) }.orEmpty()
            itemRows.replaceChildren(items.map { item: NoteItem -> itemRow(item) })
        }
    }

    private fun addItem() {
        withSelectedList { listId: String ->
            if (notes.add(listId, nameField.text.toString())) nameField.text.clear()
        }
    }

    private fun createList(shared: Boolean) {
        mutate {
            notes.createList(nameField.text.toString(), shared)?.let { listId: String ->
                selectedListId = listId
                nameField.text.clear()
            }
        }
    }

    private fun selectNextList() {
        mutate {
            val ids: List<String> = notes.lists().map(Note::id)
            if (ids.isNotEmpty()) selectedListId = ids[(ids.indexOf(selectedListId) + 1) % ids.size]
        }
    }

    private fun withSelectedList(action: (String) -> Unit) {
        val listId: String = selectedListId ?: return
        mutate { action(listId) }
    }

    private fun describe(
        list: Note,
        lists: List<Note>,
    ): String {
        val sharing: String = if (list.shared) "shared" else "private"
        return "${list.name} ($sharing) ${lists.indexOf(list) + 1}/${lists.size}"
    }

    private fun itemRow(item: NoteItem): View {
        val marker: String = if (item.checked) "[x]" else "[ ]"
        val quantity: String = if (item.quantity > 1u) " x${item.quantity}" else ""
        val remove: () -> Unit = { withSelectedList { listId: String -> notes.remove(listId, item.id) } }
        return actionButton("$marker ${item.name}$quantity") {
            withSelectedList { listId: String -> notes.toggle(listId, item.id) }
        }.onKeys(
            mapOf(
                KeyEvent.KEYCODE_POUND to { withSelectedList { listId: String -> notes.changeQuantity(listId, item.id, 1L) } },
                KeyEvent.KEYCODE_STAR to { withSelectedList { listId: String -> notes.changeQuantity(listId, item.id, -1L) } },
                KeyEvent.KEYCODE_DEL to remove,
                KeyEvent.KEYCODE_CLEAR to remove,
            ),
        )
    }
}
