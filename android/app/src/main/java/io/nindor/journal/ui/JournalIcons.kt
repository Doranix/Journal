package io.nindor.journal.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

/**
 * Minimal hand-crafted 24dp vector icons replacing `material-icons-extended` (~12 MB savings).
 */
object JournalIcons {
    private val stroke = SolidColor(Color.Black)

    private fun strokeIcon(name: String, block: ImageVector.Builder.() -> Unit): ImageVector =
        ImageVector.Builder(
            name = name,
            defaultWidth = 24.dp,
            defaultHeight = 24.dp,
            viewportWidth = 24f,
            viewportHeight = 24f,
        ).apply(block).build()

    val Calendar: ImageVector by lazy {
        strokeIcon("Calendar") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(5f, 4f); horizontalLineTo(19f); quadTo(21f, 4f, 21f, 6f)
                verticalLineTo(19f); quadTo(21f, 21f, 19f, 21f)
                horizontalLineTo(5f); quadTo(3f, 21f, 3f, 19f)
                verticalLineTo(6f); quadTo(3f, 4f, 5f, 4f); close()
                moveTo(16f, 2f); verticalLineTo(6f)
                moveTo(8f, 2f); verticalLineTo(6f)
                moveTo(3f, 10f); horizontalLineTo(21f)
            }
        }
    }

    val ChevronLeft: ImageVector by lazy {
        strokeIcon("ChevronLeft") {
            path(
                stroke = stroke,
                strokeLineWidth = 2.2f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(15f, 18f); lineTo(9f, 12f); lineTo(15f, 6f)
            }
        }
    }

    val ChevronRight: ImageVector by lazy {
        strokeIcon("ChevronRight") {
            path(
                stroke = stroke,
                strokeLineWidth = 2.2f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(9f, 18f); lineTo(15f, 12f); lineTo(9f, 6f)
            }
        }
    }

    val Sync: ImageVector by lazy {
        strokeIcon("Sync") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(21f, 12f)
                arcTo(9f, 9f, 0f, false, false, 5.5f, 5.7f)
                lineTo(3f, 8f)
                moveTo(3f, 3f); verticalLineTo(8f); horizontalLineTo(8f)
                moveTo(3f, 12f)
                arcTo(9f, 9f, 0f, false, false, 18.5f, 18.3f)
                lineTo(21f, 16f)
                moveTo(21f, 21f); verticalLineTo(16f); horizontalLineTo(16f)
            }
        }
    }

    val Pin: ImageVector by lazy {
        strokeIcon("Pin") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(12f, 17f); verticalLineTo(22f)
                moveTo(5f, 16f); horizontalLineTo(19f)
                lineTo(16f, 11f); verticalLineTo(5f)
                horizontalLineTo(17f); verticalLineTo(3f)
                horizontalLineTo(7f); verticalLineTo(5f)
                horizontalLineTo(8f); verticalLineTo(11f); close()
            }
        }
    }

    val Copy: ImageVector by lazy {
        strokeIcon("Copy") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(9f, 9f); horizontalLineTo(20f); verticalLineTo(20f); horizontalLineTo(9f); close()
                moveTo(5f, 15f); horizontalLineTo(4f); verticalLineTo(4f); horizontalLineTo(15f); verticalLineTo(5f)
            }
        }
    }

    val Mic: ImageVector by lazy {
        strokeIcon("Mic") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(9f, 5f); arcTo(3f, 3f, 0f, false, true, 15f, 5f)
                verticalLineTo(11f); arcTo(3f, 3f, 0f, false, true, 9f, 11f); close()
                moveTo(5f, 10f); arcTo(7f, 7f, 0f, false, false, 19f, 10f)
                moveTo(12f, 17f); verticalLineTo(22f)
                moveTo(9f, 22f); horizontalLineTo(15f)
            }
        }
    }

    val Save: ImageVector by lazy {
        strokeIcon("Save") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(5f, 3f); horizontalLineTo(16f); lineTo(21f, 8f)
                verticalLineTo(19f); quadTo(21f, 21f, 19f, 21f)
                horizontalLineTo(5f); quadTo(3f, 21f, 3f, 19f)
                verticalLineTo(5f); quadTo(3f, 3f, 5f, 3f); close()
                moveTo(7f, 21f); verticalLineTo(13f); horizontalLineTo(17f); verticalLineTo(21f)
                moveTo(7f, 3f); verticalLineTo(8f); horizontalLineTo(15f)
            }
        }
    }

    val Visibility: ImageVector by lazy {
        strokeIcon("Visibility") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(2f, 12f); quadTo(12f, 3f, 22f, 12f); quadTo(12f, 21f, 2f, 12f); close()
                moveTo(12f, 9f); arcTo(3f, 3f, 0f, true, true, 11.99f, 9f)
            }
        }
    }

    val VisibilityOff: ImageVector by lazy {
        strokeIcon("VisibilityOff") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(2f, 12f); quadTo(12f, 3f, 22f, 12f); quadTo(12f, 21f, 2f, 12f); close()
                moveTo(3f, 3f); lineTo(21f, 21f)
            }
        }
    }

    val Download: ImageVector by lazy {
        strokeIcon("Download") {
            path(
                stroke = stroke,
                strokeLineWidth = 2.0f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(12f, 3f); verticalLineTo(15f)
                moveTo(7f, 10f); lineTo(12f, 15f); lineTo(17f, 10f)
                moveTo(4f, 20f); horizontalLineTo(20f)
            }
        }
    }

    val Upload: ImageVector by lazy {
        strokeIcon("Upload") {
            path(
                stroke = stroke,
                strokeLineWidth = 2.0f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(12f, 15f); verticalLineTo(3f)
                moveTo(7f, 8f); lineTo(12f, 3f); lineTo(17f, 8f)
                moveTo(4f, 20f); horizontalLineTo(20f)
            }
        }
    }

    val QrScanner: ImageVector by lazy {
        strokeIcon("QrScanner") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                pathFillType = PathFillType.NonZero,
            ) {
                moveTo(3f, 3f); horizontalLineTo(10f); verticalLineTo(10f); horizontalLineTo(3f); close()
                moveTo(14f, 3f); horizontalLineTo(21f); verticalLineTo(10f); horizontalLineTo(14f); close()
                moveTo(3f, 14f); horizontalLineTo(10f); verticalLineTo(21f); horizontalLineTo(3f); close()
                moveTo(14f, 14f); horizontalLineTo(17f); verticalLineTo(17f); horizontalLineTo(14f); close()
                moveTo(18f, 18f); horizontalLineTo(21f); verticalLineTo(21f); horizontalLineTo(18f); close()
            }
        }
    }

    val SelectBox: ImageVector by lazy {
        strokeIcon("SelectBox") {
            path(
                stroke = stroke,
                strokeLineWidth = 1.9f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
            ) {
                moveTo(5f, 3f); horizontalLineTo(19f); quadTo(21f, 3f, 21f, 5f)
                verticalLineTo(19f); quadTo(21f, 21f, 19f, 21f)
                horizontalLineTo(5f); quadTo(3f, 21f, 3f, 19f)
                verticalLineTo(5f); quadTo(3f, 3f, 5f, 3f); close()
                moveTo(8f, 12f); lineTo(11f, 15f); lineTo(16f, 9f)
            }
        }
    }
}
