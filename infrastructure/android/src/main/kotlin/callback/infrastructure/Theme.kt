package callback.infrastructure

import android.content.Context
import kotlin.math.roundToInt

public object Palette {
    public const val BACKGROUND: Int = 0xFF0F172A.toInt()
    public const val SURFACE: Int = 0xFF1E293B.toInt()
    public const val FOCUS: Int = 0xFF2563EB.toInt()
    public const val SELECTED: Int = 0xFF0F766E.toInt()
    public const val SOFT_KEY_BAR: Int = 0xFF000000.toInt()
    public const val MENU: Int = 0xFF334155.toInt()
    public const val SCRIM: Int = 0x99000000.toInt()
    public const val TEXT: Int = 0xFFF8FAFC.toInt()
    public const val MUTED_TEXT: Int = 0xFF94A3B8.toInt()
    public const val ERROR_TEXT: Int = 0xFFF87171.toInt()
}

public object TextSizeSp {
    public const val TITLE: Float = 22f
    public const val BODY: Float = 18f
    public const val CAPTION: Float = 13f
}

public object SpacingDp {
    public const val SMALL: Int = 4
    public const val MEDIUM: Int = 8
    public const val LARGE: Int = 24
}

public fun Context.dp(value: Int): Int = (value * resources.displayMetrics.density).roundToInt()
