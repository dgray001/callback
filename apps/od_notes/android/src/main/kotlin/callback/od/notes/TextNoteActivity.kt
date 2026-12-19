package callback.od.notes

import android.text.Editable
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.widget.EditText
import android.widget.TextView
import callback.infrastructure.CallbackActivity
import callback.infrastructure.TextSizeSp
import callback.infrastructure.column
import callback.infrastructure.label
import callback.infrastructure.scrolling
import callback.infrastructure.textField
import uniffi.callback_od_notes.Note
import uniffi.callback_od_notes.Notes

class TextNoteActivity : CallbackActivity() {
    private val notes: Notes by owned { Notes(device.documents()) }
    private val noteId: String by lazy { intent.getStringExtra(NOTE_ID_EXTRA).orEmpty() }
    private lateinit var titleLine: TextView
    private lateinit var bodyField: EditText

    override fun createContent(): View {
        titleLine = label("", TextSizeSp.TITLE)
        bodyField =
            textField("Write here").apply {
                setSingleLine(false)
                minLines = BODY_MIN_LINES
                gravity = Gravity.TOP or Gravity.START
                addTextChangedListener(SavingWatcher())
            }
        return scrolling(column(headerWithBack(titleLine), bodyField))
    }

    override fun refresh() {
        reportingFailures {
            val note: Note = notes.note(noteId) ?: return@reportingFailures finish()
            titleLine.text = note.name
            val body: String = notes.body(noteId)
            if (bodyField.text.toString() != body) {
                val cursor: Int = minOf(bodyField.selectionStart.coerceAtLeast(0), body.length)
                bodyField.setText(body)
                bodyField.setSelection(cursor)
            }
        }
    }

    private inner class SavingWatcher : TextWatcher {
        override fun beforeTextChanged(
            text: CharSequence,
            start: Int,
            count: Int,
            after: Int,
        ) {}

        override fun onTextChanged(
            text: CharSequence,
            start: Int,
            before: Int,
            count: Int,
        ) {}

        override fun afterTextChanged(text: Editable) {
            reportingFailures { notes.setBody(noteId, text.toString()) }
        }
    }

    private companion object {
        const val BODY_MIN_LINES: Int = 8
    }
}
