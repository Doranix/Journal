package io.nindor.journal.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.nindor.journal.AppLanguage
import io.nindor.journal.Strings
import io.nindor.journal.theme.LocalJournalPalette
import io.nindor.journal.theme.LoraFontFamily
import java.time.LocalDate
import java.time.YearMonth

@Composable
internal fun FilterPill(
    label: String,
    active: Boolean,
    onClick: () -> Unit,
) {
    val pal = LocalJournalPalette.current
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(99.dp))
            .background(if (active) pal.accentSoft else pal.cardStart)
            .border(
                width = 1.dp,
                color = if (active) pal.accentSolid else pal.borderSubtle,
                shape = RoundedCornerShape(99.dp),
            )
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 5.dp),
    ) {
        Text(
            text = label,
            fontFamily = LoraFontFamily,
            fontWeight = if (active) FontWeight.SemiBold else FontWeight.Normal,
            fontSize = 12.sp,
            color = if (active) pal.accentSolid else pal.txtSecondary,
        )
    }
}

@Composable
internal fun CompactInputField(
    value: String,
    placeholder: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalJournalPalette.current
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(8.dp))
            .background(pal.bgInput)
            .border(1.dp, pal.borderSubtle, RoundedCornerShape(8.dp))
            .padding(horizontal = 10.dp, vertical = 7.dp),
    ) {
        if (value.isEmpty()) {
            Text(
                text = placeholder,
                fontFamily = LoraFontFamily,
                fontSize = 12.sp,
                color = pal.txtSecondary,
            )
        }
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            singleLine = true,
            textStyle = TextStyle(
                fontFamily = LoraFontFamily,
                fontSize = 12.sp,
                color = pal.txtPrimary,
            ),
            cursorBrush = SolidColor(pal.accentSolid),
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
internal fun CalendarIslandCard(
    yearMonth: YearMonth,
    selectedDayYmd: String?,
    entryDates: Set<String>,
    lang: AppLanguage,
    onPrevMonth: () -> Unit,
    onNextMonth: () -> Unit,
    onSelectDay: (String?) -> Unit,
) {
    val pal = LocalJournalPalette.current
    val firstDay = yearMonth.atDay(1)
    val leadingBlanks = (firstDay.dayOfWeek.value - 1).coerceIn(0, 6)
    val daysInMonth = yearMonth.lengthOfMonth()
    val todayYmd = LocalDate.now().toString()

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(Brush.linearGradient(listOf(pal.islandStart, pal.islandEnd)))
            .border(1.dp, pal.borderSubtle, RoundedCornerShape(14.dp))
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = onPrevMonth, modifier = Modifier.size(30.dp)) {
                Icon(JournalIcons.ChevronLeft, contentDescription = null, tint = pal.txtPrimary)
            }
            Text(
                text = "${yearMonth.year}-${yearMonth.monthValue.toString().padStart(2, '0')}",
                fontFamily = LoraFontFamily,
                fontWeight = FontWeight.SemiBold,
                fontSize = 14.sp,
                color = pal.txtPrimary,
                textAlign = TextAlign.Center,
                modifier = Modifier.weight(1f),
            )
            if (selectedDayYmd != null) {
                TextButton(
                    onClick = { onSelectDay(null) },
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 0.dp),
                ) {
                    Text(
                        Strings.allEntries(lang),
                        fontFamily = LoraFontFamily,
                        fontSize = 11.sp,
                        color = pal.accentSolid,
                    )
                }
            }
            IconButton(onClick = onNextMonth, modifier = Modifier.size(30.dp)) {
                Icon(JournalIcons.ChevronRight, contentDescription = null, tint = pal.txtPrimary)
            }
        }

        Row(modifier = Modifier.fillMaxWidth()) {
            for (wd in Strings.weekdaysShort(lang)) {
                Text(
                    text = wd,
                    fontFamily = LoraFontFamily,
                    fontSize = 11.sp,
                    color = pal.txtSecondary,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.weight(1f),
                )
            }
        }

        val totalCells = leadingBlanks + daysInMonth
        val rows = (totalCells + 6) / 7
        for (r in 0 until rows) {
            Row(modifier = Modifier.fillMaxWidth()) {
                for (c in 0 until 7) {
                    val cellIdx = r * 7 + c
                    val dayNum = cellIdx - leadingBlanks + 1
                    if (dayNum < 1 || dayNum > daysInMonth) {
                        Spacer(modifier = Modifier.weight(1f).height(34.dp))
                    } else {
                        val ymd = yearMonth.atDay(dayNum).toString()
                        val hasEntry = entryDates.contains(ymd)
                        val selected = selectedDayYmd == ymd
                        val isToday = todayYmd == ymd

                        Column(
                            modifier = Modifier
                                .weight(1f)
                                .height(34.dp)
                                .clip(RoundedCornerShape(8.dp))
                                .background(
                                    when {
                                        selected -> pal.accentSolid
                                        isToday -> pal.accentSoft
                                        else -> pal.islandStart.copy(alpha = 0f)
                                    }
                                )
                                .clickable { onSelectDay(ymd) },
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.Center,
                        ) {
                            Text(
                                text = dayNum.toString(),
                                fontFamily = LoraFontFamily,
                                fontWeight = if (selected || isToday) FontWeight.SemiBold else FontWeight.Normal,
                                fontSize = 12.sp,
                                color = if (selected) pal.txtInverse else pal.txtPrimary,
                            )
                            if (hasEntry) {
                                Box(
                                    modifier = Modifier
                                        .size(4.dp)
                                        .clip(CircleShape)
                                        .background(if (selected) pal.txtInverse else pal.accentSolid),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
