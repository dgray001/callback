package callback.od.notes

import android.view.Gravity
import android.view.View
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import callback.infrastructure.CallbackActivity
import callback.infrastructure.Palette
import callback.infrastructure.SpacingDp
import callback.infrastructure.TextSizeSp
import callback.infrastructure.actionButton
import callback.infrastructure.column
import callback.infrastructure.dp
import callback.infrastructure.keys.MenuOption
import callback.infrastructure.keys.PhoneKey
import callback.infrastructure.label
import callback.infrastructure.onKeys
import callback.infrastructure.replaceChildren
import callback.infrastructure.row
import callback.infrastructure.scrolling
import callback.infrastructure.selectable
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
                titleLine,
                itemField,
                actionButton("Add item") { addItem() },
                label("On an item: OK check, # more, * less", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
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

    override fun options(target: View?): List<MenuOption> {
        val focusedItemId: String? = target?.tag as? String
        val deleteFocused: List<MenuOption> =
            focusedItemId?.let { itemId: String -> listOf(MenuOption.Action("Delete item") { notes.remove(noteId, itemId) }) }.orEmpty()
        return deleteFocused + MenuOption.Action("Remove checked") { notes.removeChecked(noteId) }
    }

    private fun addItem() {
        mutate { if (notes.add(noteId, itemField.text.toString())) itemField.text.clear() }
    }

    private fun itemRow(item: NoteItem): View {
        val quantity: String = if (item.quantity > 1u) " x${item.quantity}" else ""
        val content: List<View> = listOf(checkbox(item.checked, CHECKBOX_SIZE_DP), label("${item.name}$quantity"))
        content.forEach { part: View -> part.alpha = if (item.checked) CHECKED_ALPHA else 1f }
        return row(*content.toTypedArray())
            .apply {
                gravity = Gravity.CENTER_VERTICAL
                setPaddingRelative(dp(SpacingDp.MEDIUM), 0, 0, 0)
                tag = item.id
            }.selectable { mutate { notes.toggle(noteId, item.id) } }
            .onKeys(
                mapOf(
                    PhoneKey.POUND to { mutate { notes.changeQuantity(noteId, item.id, 1L) } },
                    PhoneKey.STAR to { mutate { notes.changeQuantity(noteId, item.id, -1L) } },
                ),
            )
    }

    private companion object {
        const val CHECKBOX_SIZE_DP: Int = 24
        const val CHECKED_ALPHA: Float = 0.45f
    }
}
