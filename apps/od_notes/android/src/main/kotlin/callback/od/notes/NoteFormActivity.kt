package callback.od.notes

import android.view.Gravity
import android.view.View
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.GridLayout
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
import callback.infrastructure.textField
import uniffi.callback_od_notes.Note
import uniffi.callback_od_notes.NoteIcon
import uniffi.callback_od_notes.NoteKind
import uniffi.callback_od_notes.Notes

class NoteFormActivity : CallbackActivity() {
    private val notes: Notes by owned { Notes(device.documents()) }
    private val editingId: String? by lazy { intent.getStringExtra(NOTE_ID_EXTRA) }
    private var loaded: Boolean = false
    private var kind: NoteKind = NoteKind.LIST
    private var shared: Boolean = true
    private var icon: NoteIcon = NoteIcon.CART
    private lateinit var nameField: EditText
    private lateinit var kindButton: TextView
    private lateinit var sharingButton: TextView
    private lateinit var iconCells: Map<NoteIcon, View>

    override fun createContent(): View {
        nameField = textField("Name")
        kindButton =
            actionButton("") { if (editingId == null) mutate { kind = if (kind == NoteKind.LIST) NoteKind.TEXT else NoteKind.LIST } }
        sharingButton = actionButton("") { if (editingId == null) mutate { shared = !shared } }
        iconCells = NoteIcon.entries.associateWith { candidate: NoteIcon -> iconCell(candidate) }
        val iconGrid: GridLayout = grid(columnsFitting(ICON_CELL_MIN_WIDTH_DP))
        iconGrid.replaceChildren(iconCells.values.toList())
        return scrolling(
            column(
                label(if (editingId == null) "New note" else "Edit note", TextSizeSp.TITLE),
                nameField,
                kindButton,
                sharingButton,
                label("Icon", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                iconGrid,
                actionButton(if (editingId == null) "Create" else "Save") { save() },
            ),
        )
    }

    override fun refresh() {
        if (!loaded) reportingFailures { loadEditedNote() }
        val switchHint: String = if (editingId == null) " (press to switch)" else ""
        kindButton.text = (if (kind == NoteKind.LIST) "Type: list" else "Type: note") + switchHint
        sharingButton.text = (if (shared) "Shared with partner" else "Private") + switchHint
        iconCells.forEach { (candidate: NoteIcon, cell: View) -> cell.isSelected = candidate == icon }
    }

    private fun iconCell(candidate: NoteIcon): View {
        val image: View = noteIcon(candidate, ICON_SIZE_DP)
        return FrameLayout(this)
            .apply { addView(image, FrameLayout.LayoutParams(image.layoutParams).apply { gravity = Gravity.CENTER }) }
            .selectable { mutate { icon = candidate } }
            .gridCell()
    }

    private fun loadEditedNote() {
        loaded = true
        val noteId: String = editingId ?: return
        val note: Note = notes.note(noteId) ?: return finish()
        nameField.setText(note.name)
        kind = note.kind
        shared = note.shared
        icon = note.icon
        listOf(kindButton, sharingButton).forEach { locked: TextView -> locked.isFocusable = false }
    }

    private fun save() {
        val noteId: String = editingId ?: return create()
        mutate {
            if (notes.update(noteId, nameField.text.toString(), icon)) finish() else nameField.error = "Type a name first"
        }
    }

    private fun create() {
        mutate {
            val noteId: String? = notes.create(nameField.text.toString(), kind, icon, shared)
            if (noteId == null) {
                nameField.error = "Type a name first"
            } else {
                openNote(noteId, kind)
                finish()
            }
        }
    }

    private companion object {
        const val ICON_CELL_MIN_WIDTH_DP: Int = 60
        const val ICON_SIZE_DP: Int = 40
    }
}
