// MA-8.8: what each field tells the keyboard and an autofill service, read from the request the platform gets. Under Robolectric:
// whether a real keyboard or autofill service obeys is not tested.
package io.github.projectportfoliomanagement.mobile.app

import android.text.InputType
import android.view.inputmethod.EditorInfo
import androidx.compose.ui.autofill.ContentDataType
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import io.github.projectportfoliomanagement.mobile.app.ui.PpmApp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class KeyboardPrivacyTest {
    @get:Rule val rule = createComposeRule()

    @Before fun start() {
        val base = "https://ppm.example.org"
        val service = RouteTransport()
        service.on("GET", "$base/api/plans", 200, """[{"pid":"p1","name":"Alpha"}]""")
        val graph = AppGraph(
            InMemorySettingsStore(ServerSettings(base, "https://id.example.org", "ppm-mobile")),
            InMemoryTokenStore(Tokens("tok")),
            service,
            {},
            io = Dispatchers.Unconfined,
        )
        rule.setContent { PpmTheme { PpmApp(graph) } }
        rule.waitForIdle()
    }

    private fun field(label: String): SemanticsNodeInteraction =
        rule.onNode(hasSetTextAction() and hasContentDescription(label, substring = true))

    /** Focuses the field and asks its view for what it would tell the keyboard. */
    private fun editorInfo(label: String): EditorInfo {
        field(label).performClick()
        rule.waitForIdle()
        val view = (field(label).fetchSemanticsNode().root as ViewRootForTest).view
        val info = EditorInfo()
        rule.runOnUiThread { assertNotNull("$label has no input connection", view.onCreateInputConnection(info)) }
        return info
    }

    private fun checkField(label: String) {
        val config = field(label).fetchSemanticsNode().config
        assertEquals("$label is open to autofill", ContentDataType.None, config[SemanticsProperties.ContentDataType])
        val info = editorInfo(label)
        assertTrue("$label lets the keyboard learn", info.imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING != 0)
        assertTrue("$label asks for suggestions", info.inputType and InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS != 0)
        assertEquals("$label is not plain text", InputType.TYPE_CLASS_TEXT, info.inputType and InputType.TYPE_MASK_CLASS)
    }

    @Test fun theSearchFieldAsksTheKeyboardNotToLearnAndIsClosedToAutofill() {
        checkField("Search plans")
        // The search key is still asked for.
        assertEquals(EditorInfo.IME_ACTION_SEARCH, editorInfo("Search plans").imeOptions and EditorInfo.IME_MASK_ACTION)
    }

    @Test fun thePlanNameFieldAsksTheKeyboardNotToLearnAndIsClosedToAutofill() {
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        checkField("Name")
    }

    // The picker's typed mode is a field of Material 3's own, which these requests do not reach; the date's own field takes typing.
    @Test fun theDatePickerOffersNoTypedField() {
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        rule.onAllNodesWithText("Choose date")[0].performScrollTo().performClick()
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Change to next month").assertExists()
        rule.onNodeWithContentDescription("Switch to text input mode").assertDoesNotExist()
    }
}
