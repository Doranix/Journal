package io.nindor.journal.theme

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import io.nindor.journal.R

enum class JournalThemeMode(val key: String) {
    NIGHT("night"),
    MORNING("morning"),
    DAY("day"),
    EVENING("evening");

    companion object {
        fun fromKey(key: String?): JournalThemeMode =
            entries.firstOrNull { it.key == key } ?: NIGHT
    }
}

val LoraFontFamily = FontFamily(
    Font(R.font.lora_regular, FontWeight.Normal, FontStyle.Normal),
    Font(R.font.lora_semibold, FontWeight.SemiBold, FontStyle.Normal),
    Font(R.font.lora_bold, FontWeight.Bold, FontStyle.Normal),
    Font(R.font.lora_italic, FontWeight.Normal, FontStyle.Italic),
    Font(R.font.lora_bold_italic, FontWeight.Bold, FontStyle.Italic),
)

data class JournalPalette(
    val mode: JournalThemeMode,
    val isDark: Boolean,
    val canvasStops: List<Color>,
    val islandStart: Color,
    val islandEnd: Color,
    val cardStart: Color,
    val cardEnd: Color,
    val cardSelectedStart: Color,
    val cardSelectedEnd: Color,
    val bgInput: Color,
    val accentSolid: Color,
    val accentSoft: Color,
    val txtPrimary: Color,
    val txtSecondary: Color,
    val txtInverse: Color,
    val borderSubtle: Color,
    val borderMain: Color,
    val statusSuccess: Color,
    val statusWarning: Color,
    val statusError: Color,
)

fun paletteFor(mode: JournalThemeMode): JournalPalette = when (mode) {
    JournalThemeMode.NIGHT -> JournalPalette(
        mode = mode,
        isDark = true,
        canvasStops = listOf(Color(0xFF040912), Color(0xFF081526), Color(0xFF0E233A)),
        islandStart = Color(0xFF102134),
        islandEnd = Color(0xFF091524),
        cardStart = Color(0xFF12263D),
        cardEnd = Color(0xFF0D1C2E),
        cardSelectedStart = Color(0xFF1E3E61),
        cardSelectedEnd = Color(0xFF152E4A),
        bgInput = Color(0xFF0A1726),
        accentSolid = Color(0xFF7DC0DB),
        accentSoft = Color(0x2E7DC0DB),
        txtPrimary = Color(0xFFEDF4FA),
        txtSecondary = Color(0xFF94AFC7),
        txtInverse = Color(0xFF06121F),
        borderSubtle = Color(0x2994BDDB),
        borderMain = Color(0x4794BDDB),
        statusSuccess = Color(0xFF4DAEA0),
        statusWarning = Color(0xFFD6A654),
        statusError = Color(0xFFD45A68),
    )

    JournalThemeMode.MORNING -> JournalPalette(
        mode = mode,
        isDark = false,
        canvasStops = listOf(Color(0xFFE6D1BA), Color(0xFFF0DFCB), Color(0xFFE4C9B6)),
        islandStart = Color(0xFFFBF4EA),
        islandEnd = Color(0xFFF3E6D5),
        cardStart = Color(0xFFFCF7F0),
        cardEnd = Color(0xFFF4E8D8),
        cardSelectedStart = Color(0xFFFCEAD4),
        cardSelectedEnd = Color(0xFFF1C9BA),
        bgInput = Color(0xFFFAF3E8),
        accentSolid = Color(0xFFC46A4A),
        accentSoft = Color(0x26C46A4A),
        txtPrimary = Color(0xFF2F1E16),
        txtSecondary = Color(0xFF735445),
        txtInverse = Color(0xFFFFFBF6),
        borderSubtle = Color(0x2E946648),
        borderMain = Color(0x52946648),
        statusSuccess = Color(0xFF558F62),
        statusWarning = Color(0xFFCC8031),
        statusError = Color(0xFFBA4856),
    )

    JournalThemeMode.DAY -> JournalPalette(
        mode = mode,
        isDark = false,
        canvasStops = listOf(Color(0xFFC3CED8), Color(0xFFD3DCE3), Color(0xFFDDDAD0)),
        islandStart = Color(0xFFE9EEF2),
        islandEnd = Color(0xFFDDE4EA),
        cardStart = Color(0xFFEFF2F5),
        cardEnd = Color(0xFFE4E9EE),
        cardSelectedStart = Color(0xFFEFE9D7),
        cardSelectedEnd = Color(0xFFCFDCE6),
        bgInput = Color(0xFFEEF2F5),
        accentSolid = Color(0xFF4A7491),
        accentSoft = Color(0x244A7491),
        txtPrimary = Color(0xFF1E2934),
        txtSecondary = Color(0xFF526271),
        txtInverse = Color(0xFFF6F9FB),
        borderSubtle = Color(0x2E4A6075),
        borderMain = Color(0x524A6075),
        statusSuccess = Color(0xFF488C6F),
        statusWarning = Color(0xFFBA8733),
        statusError = Color(0xFFB34651),
    )

    JournalThemeMode.EVENING -> JournalPalette(
        mode = mode,
        isDark = true,
        canvasStops = listOf(Color(0xFF091326), Color(0xFF131E3E), Color(0xFF241333)),
        islandStart = Color(0xFF132242),
        islandEnd = Color(0xFF171633),
        cardStart = Color(0xFF182E57),
        cardEnd = Color(0xFF241B40),
        cardSelectedStart = Color(0xFF27487D),
        cardSelectedEnd = Color(0xFF3B2559),
        bgInput = Color(0xFF0F1C37),
        accentSolid = Color(0xFFF0B65B),
        accentSoft = Color(0x29F0B65B),
        txtPrimary = Color(0xFFF3F6FB),
        txtSecondary = Color(0xFFA1B2CC),
        txtInverse = Color(0xFF0C1324),
        borderSubtle = Color(0x2E82A8DC),
        borderMain = Color(0x5282A8DC),
        statusSuccess = Color(0xFF4CAEC9),
        statusWarning = Color(0xFFEDBA52),
        statusError = Color(0xFFC95274),
    )
}

val LocalJournalPalette = staticCompositionLocalOf { paletteFor(JournalThemeMode.NIGHT) }

private val JournalTypography = Typography(
    headlineLarge = TextStyle(
        fontFamily = LoraFontFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 26.sp,
        lineHeight = 34.sp,
    ),
    headlineSmall = TextStyle(
        fontFamily = LoraFontFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 20.sp,
        lineHeight = 28.sp,
    ),
    titleMedium = TextStyle(
        fontFamily = LoraFontFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 16.sp,
        lineHeight = 22.sp,
    ),
    bodyLarge = TextStyle(
        fontFamily = LoraFontFamily,
        fontWeight = FontWeight.Normal,
        fontSize = 17.sp,
        lineHeight = 28.sp,
    ),
    bodyMedium = TextStyle(
        fontFamily = LoraFontFamily,
        fontWeight = FontWeight.Normal,
        fontSize = 14.sp,
        lineHeight = 21.sp,
    ),
    labelMedium = TextStyle(
        fontFamily = LoraFontFamily,
        fontWeight = FontWeight.SemiBold,
        fontSize = 12.sp,
        lineHeight = 16.sp,
    ),
)

@Composable
fun JournalTheme(
    mode: JournalThemeMode,
    content: @Composable () -> Unit,
) {
    val palette = paletteFor(mode)
    val colorScheme = if (palette.isDark) {
        darkColorScheme(
            primary = palette.accentSolid,
            onPrimary = palette.txtInverse,
            background = palette.canvasStops.first(),
            onBackground = palette.txtPrimary,
            surface = palette.islandStart,
            onSurface = palette.txtPrimary,
            surfaceVariant = palette.cardStart,
            onSurfaceVariant = palette.txtSecondary,
            error = palette.statusError,
            outline = palette.borderMain,
        )
    } else {
        lightColorScheme(
            primary = palette.accentSolid,
            onPrimary = palette.txtInverse,
            background = palette.canvasStops.first(),
            onBackground = palette.txtPrimary,
            surface = palette.islandStart,
            onSurface = palette.txtPrimary,
            surfaceVariant = palette.cardStart,
            onSurfaceVariant = palette.txtSecondary,
            error = palette.statusError,
            outline = palette.borderMain,
        )
    }

    CompositionLocalProvider(LocalJournalPalette provides palette) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = JournalTypography,
            content = content,
        )
    }
}

@Composable
fun AtmosphericBackground(
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit,
) {
    val pal = LocalJournalPalette.current
    Box(
        modifier = modifier
            .fillMaxSize()
            .background(
                Brush.linearGradient(
                    colors = pal.canvasStops,
                    start = Offset.Zero,
                    end = Offset(1200f, 2200f),
                )
            ),
        content = content,
    )
}
