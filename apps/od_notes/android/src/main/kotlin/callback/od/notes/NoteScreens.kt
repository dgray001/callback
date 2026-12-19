package callback.od.notes

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.view.Gravity
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import callback.infrastructure.SpacingDp
import callback.infrastructure.actionButton
import callback.infrastructure.dp
import callback.infrastructure.pixelArt
import callback.infrastructure.row
import uniffi.callback_od_notes.NoteIcon
import uniffi.callback_od_notes.NoteKind

internal const val NOTE_ID_EXTRA: String = "callback.od.notes.NOTE_ID"
private const val ICON_PIXELS: Int = 16
private const val BADGE_PIXELS: Int = 8

internal fun Context.openNote(
    noteId: String,
    kind: NoteKind,
) {
    val screen: Class<out Activity> =
        when (kind) {
            NoteKind.LIST -> ListActivity::class.java
            NoteKind.TEXT -> TextNoteActivity::class.java
        }
    startActivity(Intent(this, screen).putExtra(NOTE_ID_EXTRA, noteId))
}

internal fun Activity.headerWithBack(title: View): LinearLayout {
    val back: View = actionButton("<") { finish() }
    return row(back, title).apply {
        gravity = Gravity.CENTER_VERTICAL
        (back.layoutParams as LinearLayout.LayoutParams).marginEnd = dp(SpacingDp.MEDIUM)
    }
}

internal fun Context.noteIcon(
    icon: NoteIcon,
    maxSizeDp: Int,
): ImageView = pixelArt(icon.drawable, ICON_PIXELS, maxSizeDp)

internal fun Context.sharingBadge(
    shared: Boolean,
    maxSizeDp: Int,
): ImageView = pixelArt(if (shared) R.drawable.notes_badge_shared else R.drawable.notes_badge_private, BADGE_PIXELS, maxSizeDp)

private val NoteIcon.drawable: Int
    get() =
        when (this) {
            NoteIcon.CART -> R.drawable.notes_icon_cart
            NoteIcon.HOME -> R.drawable.notes_icon_home
            NoteIcon.HEART -> R.drawable.notes_icon_heart
            NoteIcon.STAR -> R.drawable.notes_icon_star
            NoteIcon.GIFT -> R.drawable.notes_icon_gift
            NoteIcon.BOOK -> R.drawable.notes_icon_book
            NoteIcon.PENCIL -> R.drawable.notes_icon_pencil
            NoteIcon.CHECK -> R.drawable.notes_icon_check
            NoteIcon.CALENDAR -> R.drawable.notes_icon_calendar
            NoteIcon.PLANE -> R.drawable.notes_icon_plane
            NoteIcon.CAR -> R.drawable.notes_icon_car
            NoteIcon.FOOD -> R.drawable.notes_icon_food
            NoteIcon.COFFEE -> R.drawable.notes_icon_coffee
            NoteIcon.WRENCH -> R.drawable.notes_icon_wrench
            NoteIcon.DUMBBELL -> R.drawable.notes_icon_dumbbell
            NoteIcon.PILL -> R.drawable.notes_icon_pill
            NoteIcon.COIN -> R.drawable.notes_icon_coin
            NoteIcon.MUSIC -> R.drawable.notes_icon_music
            NoteIcon.PAW -> R.drawable.notes_icon_paw
            NoteIcon.TREE -> R.drawable.notes_icon_tree
        }
