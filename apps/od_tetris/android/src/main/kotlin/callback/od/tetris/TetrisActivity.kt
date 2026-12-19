package callback.od.tetris

import android.os.Handler
import android.os.Looper
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import android.widget.TextView
import callback.infrastructure.CallbackActivity
import callback.infrastructure.Palette
import callback.infrastructure.TextSizeSp
import callback.infrastructure.column
import callback.infrastructure.dp
import callback.infrastructure.label
import callback.infrastructure.row
import callback.infrastructure.weighted
import uniffi.callback_od_tetris.TetrisGame
import uniffi.callback_od_tetris.TetrisInput
import uniffi.callback_od_tetris.TetrisSnapshot

class TetrisActivity : CallbackActivity() {
    override val isHomeScreen: Boolean = true
    private val game: TetrisGame by owned { TetrisGame(System.nanoTime().toULong(), device.documents()) }
    private val gravityHandler: Handler = Handler(Looper.getMainLooper())
    private val gravityStep: Runnable = Runnable { advance { game.tick() } }
    private lateinit var boardView: BoardView
    private lateinit var nextView: BoardView
    private lateinit var scoreLine: TextView
    private lateinit var statusLine: TextView

    override fun createContent(): View {
        boardView = BoardView(this)
        nextView = BoardView(this).apply { layoutParams = LinearLayout.LayoutParams(dp(PREVIEW_WIDTH_DP), dp(PREVIEW_HEIGHT_DP)) }
        scoreLine = label("")
        statusLine = label("")
        val scores: LinearLayout = column(scoreLine, statusLine).apply { layoutParams = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f) }
        val hints: TextView = label("4/6 move  2 rotate  8 down  5 drop  0 restart", TextSizeSp.CAPTION, Palette.MUTED_TEXT)
        return column(row(scores, nextView), boardView.weighted(), hints)
    }

    override fun refresh() {
        advance { game.snapshot() }
    }

    override fun onPause() {
        gravityHandler.removeCallbacks(gravityStep)
        super.onPause()
    }

    override fun onKeyDown(
        keyCode: Int,
        event: KeyEvent,
    ): Boolean {
        val input: TetrisInput = tetrisInputFor(keyCode) ?: return super.onKeyDown(keyCode, event)
        advance { game.apply(input) }
        return true
    }

    private fun advance(step: () -> TetrisSnapshot) {
        reportingFailures { render(step()) }
    }

    private fun render(snapshot: TetrisSnapshot) {
        boardView.grid = snapshot.board
        nextView.grid = snapshot.next
        scoreLine.text = "Score ${snapshot.score}  Best ${snapshot.bestScore}"
        statusLine.text = if (snapshot.gameOver) "Game over, press 0" else "Lines ${snapshot.lines}  Level ${snapshot.level}"
        gravityHandler.removeCallbacks(gravityStep)
        gravityHandler.postDelayed(gravityStep, snapshot.gravityIntervalMs.toLong())
    }

    private companion object {
        const val PREVIEW_WIDTH_DP: Int = 64
        const val PREVIEW_HEIGHT_DP: Int = 32
    }
}
