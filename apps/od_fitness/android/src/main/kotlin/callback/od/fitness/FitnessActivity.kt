package callback.od.fitness

import android.text.InputType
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
import uniffi.callback_od_fitness.DaySummary
import uniffi.callback_od_fitness.EntryKind
import uniffi.callback_od_fitness.FitnessEntry
import uniffi.callback_od_fitness.FitnessLog
import java.time.LocalDate

class FitnessActivity : CallbackActivity() {
    override val isHomeScreen: Boolean = true
    private val fitnessLog: FitnessLog by owned { FitnessLog(databasePath(DATABASE_FILE)) }
    private var selectedDay: LocalDate = LocalDate.now()
    private lateinit var descriptionField: EditText
    private lateinit var caloriesField: EditText
    private lateinit var titleLine: TextView
    private lateinit var summaryLine: TextView
    private lateinit var entryRows: LinearLayout

    override fun createContent(): View {
        descriptionField = textField("What")
        caloriesField = textField("Calories", InputType.TYPE_CLASS_NUMBER)
        titleLine = label("", TextSizeSp.TITLE)
        summaryLine = label("")
        entryRows = column()
        return scrolling(
            column(
                titleLine,
                label("Left/right: change day. On an entry: Clear deletes", TextSizeSp.CAPTION, Palette.MUTED_TEXT),
                summaryLine,
                descriptionField,
                caloriesField,
                actionButton("Add food") { logEntry(EntryKind.FOOD) },
                actionButton("Add exercise") { logEntry(EntryKind.EXERCISE) },
                entryRows,
            ),
        )
    }

    override fun refresh() {
        val todayMarker: String = if (selectedDay == LocalDate.now()) " (today)" else ""
        titleLine.text = "Fitness $selectedDay$todayMarker"
        reportingFailures {
            val summary: DaySummary = fitnessLog.daySummary(selectedDay.toString())
            summaryLine.text = "Eaten ${summary.eaten}  Burned ${summary.burned}  Net ${summary.net}"
            entryRows.replaceChildren(summary.entries.map(::entryRow))
        }
    }

    override fun onKeyDown(
        keyCode: Int,
        event: KeyEvent,
    ): Boolean {
        val dayStep: Long = DAY_STEPS[keyCode] ?: return super.onKeyDown(keyCode, event)
        if (currentFocus is EditText) return super.onKeyDown(keyCode, event)
        selectedDay = minOf(selectedDay.plusDays(dayStep), LocalDate.now())
        refresh()
        return true
    }

    private fun logEntry(kind: EntryKind) {
        mutate {
            if (fitnessLog.log(selectedDay.toString(), kind, descriptionField.text.toString(), caloriesField.text.toString())) {
                descriptionField.text.clear()
                caloriesField.text.clear()
            }
        }
    }

    private fun entryRow(entry: FitnessEntry): View {
        val sign: String = if (entry.kind == EntryKind.FOOD) "+" else "-"
        val delete: () -> Unit = { mutate { fitnessLog.delete(entry.id) } }
        return actionButton("$sign${entry.calories}  ${entry.description}") {}
            .onKeys(mapOf(KeyEvent.KEYCODE_DEL to delete, KeyEvent.KEYCODE_CLEAR to delete))
    }

    private companion object {
        const val DATABASE_FILE: String = "fitness.sqlite3"
        val DAY_STEPS: Map<Int, Long> = mapOf(KeyEvent.KEYCODE_DPAD_LEFT to -1L, KeyEvent.KEYCODE_DPAD_RIGHT to 1L)
    }
}
