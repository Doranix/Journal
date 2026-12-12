package io.nindor.journal.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.nindor.journal.theme.LocalJournalPalette
import io.nindor.journal.theme.LoraFontFamily

@Composable
internal fun MarkdownEditorialBody(text: String) {
    val pal = LocalJournalPalette.current
    val lines = remember(text) { text.lines() }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (rawLine in lines) {
            val trimmed = rawLine.trim()
            when {
                trimmed.isEmpty() -> Spacer(Modifier.height(4.dp))
                trimmed == "---" || trimmed == "***" -> HorizontalDivider(color = pal.borderSubtle)
                trimmed.startsWith("### ") -> Text(
                    text = trimmed.removePrefix("### "),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 19.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                )
                trimmed.startsWith("## ") -> Text(
                    text = trimmed.removePrefix("## "),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 21.sp,
                    lineHeight = 30.sp,
                    color = pal.txtPrimary,
                )
                trimmed.startsWith("# ") -> Text(
                    text = trimmed.removePrefix("# "),
                    fontFamily = LoraFontFamily,
                    fontWeight = FontWeight.Bold,
                    fontSize = 23.sp,
                    lineHeight = 32.sp,
                    color = pal.txtPrimary,
                )
                trimmed.startsWith("> ") -> Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(pal.accentSoft, RoundedCornerShape(8.dp))
                        .padding(horizontal = 12.dp, vertical = 8.dp),
                ) {
                    Text(
                        text = formatInlineMarkdown(trimmed.removePrefix("> ")),
                        fontFamily = LoraFontFamily,
                        fontStyle = FontStyle.Italic,
                        fontSize = 16.sp,
                        lineHeight = 26.sp,
                        color = pal.txtPrimary,
                    )
                }
                trimmed.startsWith("- [x] ") || trimmed.startsWith("- [X] ") -> Text(
                    text = formatInlineMarkdown("☑ " + trimmed.drop(6)),
                    fontFamily = LoraFontFamily,
                    fontSize = 17.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                    modifier = Modifier.padding(start = 8.dp),
                )
                trimmed.startsWith("- [ ] ") -> Text(
                    text = formatInlineMarkdown("☐ " + trimmed.drop(6)),
                    fontFamily = LoraFontFamily,
                    fontSize = 17.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                    modifier = Modifier.padding(start = 8.dp),
                )
                trimmed.startsWith("- ") || trimmed.startsWith("* ") -> Text(
                    text = formatInlineMarkdown("• " + trimmed.drop(2)),
                    fontFamily = LoraFontFamily,
                    fontSize = 17.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                    modifier = Modifier.padding(start = 8.dp),
                )
                else -> Text(
                    text = formatInlineMarkdown(rawLine),
                    fontFamily = LoraFontFamily,
                    fontSize = 17.sp,
                    lineHeight = 28.sp,
                    color = pal.txtPrimary,
                )
            }
        }
    }
}

private fun formatInlineMarkdown(input: String) = buildAnnotatedString {
    var i = 0
    while (i < input.length) {
        if (input.startsWith("**", i)) {
            val end = input.indexOf("**", i + 2)
            if (end != -1) {
                withStyle(SpanStyle(fontWeight = FontWeight.Bold)) {
                    append(input.substring(i + 2, end))
                }
                i = end + 2
                continue
            }
        }
        if (input[i] == '*' && !input.startsWith("**", i)) {
            val end = input.indexOf('*', i + 1)
            if (end != -1 && end > i + 1) {
                withStyle(SpanStyle(fontStyle = FontStyle.Italic)) {
                    append(input.substring(i + 1, end))
                }
                i = end + 1
                continue
            }
        }
        if (input[i] == '`') {
            val end = input.indexOf('`', i + 1)
            if (end != -1 && end > i + 1) {
                withStyle(SpanStyle(fontFamily = FontFamily.Monospace)) {
                    append(input.substring(i + 1, end))
                }
                i = end + 1
                continue
            }
        }
        append(input[i])
        i++
    }
}
