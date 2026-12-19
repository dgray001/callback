package callback.od.tetris

import android.view.KeyEvent
import uniffi.callback_od_tetris.TetrisInput

private val KEY_BINDINGS: Map<Int, TetrisInput> =
    mapOf(
        KeyEvent.KEYCODE_DPAD_LEFT to TetrisInput.LEFT,
        KeyEvent.KEYCODE_4 to TetrisInput.LEFT,
        KeyEvent.KEYCODE_DPAD_RIGHT to TetrisInput.RIGHT,
        KeyEvent.KEYCODE_6 to TetrisInput.RIGHT,
        KeyEvent.KEYCODE_DPAD_UP to TetrisInput.ROTATE,
        KeyEvent.KEYCODE_2 to TetrisInput.ROTATE,
        KeyEvent.KEYCODE_DPAD_DOWN to TetrisInput.SOFT_DROP,
        KeyEvent.KEYCODE_8 to TetrisInput.SOFT_DROP,
        KeyEvent.KEYCODE_DPAD_CENTER to TetrisInput.HARD_DROP,
        KeyEvent.KEYCODE_ENTER to TetrisInput.HARD_DROP,
        KeyEvent.KEYCODE_5 to TetrisInput.HARD_DROP,
        KeyEvent.KEYCODE_0 to TetrisInput.RESTART,
    )

internal fun tetrisInputFor(keyCode: Int): TetrisInput? = KEY_BINDINGS[keyCode]
