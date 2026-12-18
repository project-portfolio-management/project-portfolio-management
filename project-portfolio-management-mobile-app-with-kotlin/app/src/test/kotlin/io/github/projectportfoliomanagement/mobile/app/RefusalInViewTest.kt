// MA-3: a refused create or move is brought into view. The message is above what was pressed, so on a long form or a long list of
// tasks it would otherwise be off the screen, and only a screen reader would say it.
package io.github.projectportfoliomanagement.mobile.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import io.github.projectportfoliomanagement.mobile.app.ui.PpmApp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import kotlinx.coroutines.Dispatchers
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
class RefusalInViewTest {
    @get:Rule val rule = createComposeRule()

    @Before fun start() {
        val base = "https://ppm.example.org"
        val tasks = (1..20).joinToString(",") { """{"pid":"t$it","title":"Task $it","status":"todo"}""" }
        val service = RouteTransport().apply {
            on("GET", "$base/api/plans", 200, """[{"pid":"p1","name":"Alpha"}]""")
            on("GET", "$base/api/plans/p1", 200, """{"name":"Alpha"}""")
            on("GET", "$base/api/plans?parent=p1", 200, "[]")
            on("GET", "$base/api/plans/p1/tasks", 200, """{"tasks":[$tasks],"total":20,"truncated":false}""")
            on("PATCH", "$base/api/plans/p1/tasks/t20", 403, """{"status":403,"detail":"rule writers: access=write"}""")
            on("POST", "$base/api/plans", 409, """{"status":409,"code":"conflict","detail":"duplicates found"}""")
        }
        val graph = AppGraph(
            InMemorySettingsStore(ServerSettings(base, "https://id.example.org", "ppm-mobile")),
            InMemoryTokenStore(Tokens("tok")), service, {}, io = Dispatchers.Unconfined,
        )
        rule.setContent { PpmTheme { PpmApp(graph) } }
        rule.waitForIdle()
    }

    private fun press(text: String) {
        rule.onNodeWithText(text).performScrollTo().performClick()
        rule.waitForIdle()
    }

    // Each is refused twice: the second refusal is the same as the first, and is news all the same.
    @Test fun aRefusedCreateIsBroughtIntoViewEachTime() {
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        rule.onNode(hasSetTextAction() and hasContentDescription("Name", substring = true)).performTextInput("Alpha")
        repeat(2) {
            press("Create plan")
            rule.onNode(hasContentDescription("A plan like this already exists.", substring = true), useUnmergedTree = true)
                .assertIsDisplayed()
        }
    }

    @Test fun theSummaryOfProblemsIsBroughtIntoViewEachTime() {
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        repeat(2) {
            press("Create plan")
            rule.onNodeWithText("There is a problem").assertIsDisplayed()
        }
    }

    @Test fun aRefusedMoveIsBroughtIntoViewEachTimeAndForgottenWhenThePlanIsLeft() {
        val refused = rule.onNode(hasContentDescription("The task was not moved.", substring = true), useUnmergedTree = true)
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        repeat(2) {
            rule.onNodeWithContentDescription("Move Task 20").performScrollTo().performClick()
            rule.onNodeWithText("Done").performClick()
            rule.onNode(hasText("Move") and hasClickAction() and hasAnyAncestor(isDialog())).performClick()
            rule.waitForIdle()
            refused.assertIsDisplayed()
        }
        rule.onNodeWithContentDescription("Back").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Move Task 20").assertExists()
        refused.assertDoesNotExist()
    }
}
