// AU-62: Material draws text buttons, focused field labels and the date picker's "today" in `primary` on the
// screen's surfaces, and filled buttons in `onPrimary` on `primary`. Both pairs must read, in light and in dark.
package io.github.projectportfoliomanagement.mobile.app

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.TextButton
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.style.TextDecoration
import io.github.lilydesignsystem.compose.Problem
import io.github.projectportfoliomanagement.mobile.app.ui.FormErrorSummary
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import io.github.projectportfoliomanagement.mobile.app.ui.UnderlinedButton
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class ThemeContrastTest {
    @get:Rule val rule = createComposeRule()

    private fun contrast(a: Color, b: Color): Float {
        val (one, two) = a.luminance() to b.luminance()
        return (maxOf(one, two) + 0.05f) / (minOf(one, two) + 0.05f)
    }

    private fun check(dark: Boolean) {
        lateinit var colors: ColorScheme
        var errorBorder = Color.Unspecified
        rule.setContent {
            PpmTheme(dark = dark) {
                colors = MaterialTheme.colorScheme
                errorBorder = OutlinedTextFieldDefaults.colors().errorIndicatorColor
            }
        }
        rule.waitForIdle()
        val border = contrast(errorBorder, colors.surface)
        assertTrue("error border on surface is $border:1", border >= 3f)
        val pairs = listOf(
            Triple("primary on background", colors.primary, colors.background),
            Triple("primary on surface", colors.primary, colors.surface),
            // Dialogs, among them the date picker, draw on the raised container colour.
            Triple("primary on surfaceContainerHigh", colors.primary, colors.surfaceContainerHigh),
            Triple("onPrimary on primary", colors.onPrimary, colors.primary),
            Triple("onError on error", colors.onError, colors.error),
        )
        val faint = pairs.filter { contrast(it.second, it.third) < 4.5f }
            .map { "${it.first} is ${contrast(it.second, it.third)}:1" }
        assertTrue(faint.joinToString(), faint.isEmpty())
    }

    /** The colours the buttons' own labels are given, so the check does not rest on which role Material draws with. */
    private fun checkButtonLabels(dark: Boolean) {
        lateinit var colors: ColorScheme
        var text = Color.Unspecified
        var outlined = Color.Unspecified
        rule.setContent {
            PpmTheme(dark = dark) {
                colors = MaterialTheme.colorScheme
                TextButton(onClick = {}) { text = LocalContentColor.current }
                OutlinedButton(onClick = {}) { outlined = LocalContentColor.current }
            }
        }
        rule.waitForIdle()
        assertEquals("a text button writes in primary", colors.primary, text)
        for ((what, colour) in listOf("text button" to text, "outlined button" to outlined)) {
            val ratio = contrast(colour, colors.background)
            assertTrue("$what label is $ratio:1", ratio >= 4.5f)
        }
    }

    @Test fun buttonLabelsReadInLight() = checkButtonLabels(dark = false)

    @Test fun buttonLabelsReadInDark() = checkButtonLabels(dark = true)

    @Test fun primaryReadsInLight() = check(dark = false)

    @Test fun primaryReadsInDark() = check(dark = true)

    private fun checkTextAction(label: String) {
        val action = rule.onNodeWithText(label).fetchSemanticsNode()
        assertEquals(Role.Button, action.config[SemanticsProperties.Role])
        val layouts = mutableListOf<TextLayoutResult>()
        rule.onNodeWithText(label, useUnmergedTree = true)
            .performSemanticsAction(SemanticsActions.GetTextLayoutResult) { it(layouts) }
        assertEquals(TextDecoration.Underline, layouts.single().layoutInput.style.textDecoration)
        rule.checkScreenSemantics()
    }

    @Test fun darkTextActionsHaveAnUnderlineAndAButtonRole() {
        rule.setContent { PpmTheme(dark = true) { UnderlinedButton("Action") {} } }
        checkTextAction("Action")
    }

    @Test fun summaryProblemsHaveAnUnderlineAndAButtonRole() {
        rule.setContent { PpmTheme(dark = false) { FormErrorSummary(listOf(Problem("X") {})) } }
        checkTextAction("X")
    }

    @Test fun summaryNotesStayInsideSummaryTraversalGroupWithoutClickAction() {
        rule.setContent { PpmTheme(dark = false) { FormErrorSummary(emptyList(), listOf("General problem")) } }
        val note = rule.onNodeWithText("General problem").fetchSemanticsNode()
        assertTrue(SemanticsProperties.Role !in note.config)
        assertTrue(SemanticsActions.OnClick !in note.config)
        assertEquals(true, note.parent?.config?.get(SemanticsProperties.IsTraversalGroup))
        rule.checkScreenSemantics()
    }
}
