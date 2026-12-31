// MD-4 / MA-8.7: MA-6 UI flows and MA-4 screen semantics checks across phone and tablet sizes in both orientations
// (portrait and landscape), at default text size and largest text size (fontScale = 2.0f). Any failing check at tablet
// or phone size fails the suite.
package io.github.projectportfoliomanagement.mobile.app

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.Density
import io.github.projectportfoliomanagement.mobile.app.ui.PpmApp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import kotlinx.coroutines.Dispatchers
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PhoneAndTabletMatrixTest {
    @get:Rule val rule = createAndroidComposeRule<ComponentActivity>()

    private fun stubGraph(): AppGraph {
        val base = "https://ppm.example.org"
        val service = RouteTransport().apply {
            on("GET", "$base/api/plans", 200, """[{"pid":"p1","name":"Alpha"},{"pid":"p2","name":"Beta"}]""")
            on(
                "GET", "$base/api/plans/p1", 200,
                """{"name":"Alpha","kind":"Project","code":"A-1","status":"Active"}""",
            )
            on("GET", "$base/api/plans?parent=p1", 200, "[]")
            on(
                "GET", "$base/api/plans/p1/tasks", 200,
                """{"tasks":[{"pid":"t1","title":"Write it","status":"todo"}],"total":1,"truncated":false}""",
            )
            on("PATCH", "$base/api/plans/p1/tasks/t1", 200, """{"pid":"t1","title":"Write it","status":"done"}""")
        }
        return AppGraph(
            InMemorySettingsStore(ServerSettings(base, "https://id.example.org", "ppm-mobile")),
            InMemoryTokenStore(Tokens("tok")),
            service,
            { },
            io = Dispatchers.Unconfined,
        )
    }

    private fun runFlowAndAudit(fontScale: Float) {
        val graph = stubGraph()
        rule.setContent {
            val base = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(base.density, fontScale = fontScale)) {
                PpmTheme { PpmApp(graph) }
            }
        }
        rule.waitForIdle()
        rule.checkScreenSemantics()

        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.checkScreenSemantics()

        rule.onNodeWithContentDescription("Move Write it").performScrollTo().performClick()
        rule.waitForIdle()
        rule.checkScreenSemantics()

        rule.onNodeWithText("Done").performClick()
        rule.onNode(hasText("Move") and hasClickAction() and hasAnyAncestor(isDialog())).performClick()
        rule.waitForIdle()
        rule.onNode(hasContentDescription("Write it moved to Done.", substring = true), useUnmergedTree = true)
            .assertExists()
        rule.checkScreenSemantics()

        rule.onNodeWithContentDescription("Back").performClick()
        rule.waitForIdle()
        rule.onNode(hasText("New plan") and hasClickAction()).performClick()
        rule.waitForIdle()
        rule.checkScreenSemantics()
    }

    @Test
    @Config(sdk = [36], qualifiers = "w390dp-h844dp")
    fun phonePortraitPassesAudit() = runFlowAndAudit(fontScale = 1.0f)

    @Test
    @Config(sdk = [36], qualifiers = "w390dp-h844dp")
    fun phonePortraitLargestTextPassesAudit() = runFlowAndAudit(fontScale = 2.0f)

    @Test
    @Config(sdk = [36], qualifiers = "w844dp-h390dp")
    fun phoneLandscapePassesAudit() = runFlowAndAudit(fontScale = 1.0f)

    @Test
    @Config(sdk = [36], qualifiers = "w844dp-h390dp")
    fun phoneLandscapeLargestTextPassesAudit() = runFlowAndAudit(fontScale = 2.0f)

    @Test
    @Config(sdk = [36], qualifiers = "w800dp-h1280dp")
    fun tabletPortraitPassesAudit() = runFlowAndAudit(fontScale = 1.0f)

    @Test
    @Config(sdk = [36], qualifiers = "w800dp-h1280dp")
    fun tabletPortraitLargestTextPassesAudit() = runFlowAndAudit(fontScale = 2.0f)

    @Test
    @Config(sdk = [36], qualifiers = "w1280dp-h800dp")
    fun tabletLandscapePassesAudit() = runFlowAndAudit(fontScale = 1.0f)

    @Test
    @Config(sdk = [36], qualifiers = "w1280dp-h800dp")
    fun tabletLandscapeLargestTextPassesAudit() = runFlowAndAudit(fontScale = 2.0f)
}
