package callback.od.tetris

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.view.View
import callback.infrastructure.Palette
import uniffi.callback_od_tetris.CellGrid

internal class BoardView(
    context: Context,
) : View(context) {
    private val cellPaint: Paint = Paint()

    var grid: CellGrid? = null
        set(value) {
            field = value
            invalidate()
        }

    override fun onDraw(canvas: Canvas) {
        val current: CellGrid = grid ?: return
        val columns: Int = current.columns.toInt()
        val rows: Int = current.rows.toInt()
        val cellSize: Float = minOf(width.toFloat() / columns, height.toFloat() / rows)
        val boardLeft: Float = (width - cellSize * columns) / 2f
        current.cells.forEachIndexed { index: Int, cell: Byte ->
            val left: Float = boardLeft + (index % columns) * cellSize
            val top: Float = (index / columns) * cellSize
            cellPaint.color = PIECE_COLORS[cell.toInt()]
            canvas.drawRect(left, top, left + cellSize - CELL_GAP_PX, top + cellSize - CELL_GAP_PX, cellPaint)
        }
    }

    private companion object {
        const val CELL_GAP_PX: Float = 1f
        val PIECE_COLORS: IntArray =
            intArrayOf(
                Palette.SURFACE,
                0xFF22D3EE.toInt(),
                0xFFFACC15.toInt(),
                0xFFA855F7.toInt(),
                0xFF22C55E.toInt(),
                0xFFEF4444.toInt(),
                0xFF3B82F6.toInt(),
                0xFFF97316.toInt(),
                0xFF475569.toInt(),
            )
    }
}
