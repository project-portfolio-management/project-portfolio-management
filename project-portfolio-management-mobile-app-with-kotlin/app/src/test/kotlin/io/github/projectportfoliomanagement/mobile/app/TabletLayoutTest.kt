// MD-1 / MA-8.1: tablet side-by-side layout in portrait and landscape, at largest text size, and resize preservation.
package io.github.projectportfoliomanagement.mobile.app

import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmApp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36], qualifiers = "w800dp-h1280dp")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TabletLayoutTest {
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
                """{"tasks":[{"pid":"t1","title":"Alpha task","status":"todo"}],"total":1,"truncated":false}""",
            )
            on(
                "GET", "$base/api/plans/p2", 200,
                """{"name":"Beta","kind":"Project","code":"B-2","status":"Active"}""",
            )
            on("GET", "$base/api/plans?parent=p2", 200, "[]")
            on(
                "GET", "$base/api/plans/p2/tasks", 200,
                """{"tasks":[{"pid":"t2","title":"Beta task","status":"in_progress"}],"total":1,"truncated":false}""",
            )
        }
        return AppGraph(
            InMemorySettingsStore(ServerSettings(base, "https://id.example.org", "ppm-mobile")),
            InMemoryTokenStore(Tokens("tok")),
            service,
            { },
            io = Dispatchers.Unconfined,
        )
    }

    @Test fun tabletPortraitShowsListAndDetailSideBySideAtLargestText() {
        val graph = stubGraph()
        rule.setContent {
            val base = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(base.density, fontScale = 2.0f)) {
                PpmTheme { PpmApp(graph) }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithText("Select a plan to view its details, or create a new plan.").assertExists()
        rule.checkScreenSemantics()

        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        // Both list ("Beta") and detail ("Alpha task") are visible simultaneously.
        rule.onNodeWithText("Beta").assertExists()
        rule.onNodeWithText("Alpha task").assertExists()
        rule.checkScreenSemantics()

        // Selecting another plan swaps the detail pane cleanly.
        rule.onNodeWithText("Beta").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Beta task").assertExists()
        assertTrue(rule.onAllNodesWithText("Alpha task").fetchSemanticsNodes().isEmpty())
    }

    @Test
    @Config(sdk = [36], qualifiers = "w1280dp-h800dp")
    fun tabletLandscapeShowsListAndDetailSideBySideAtLargestText() {
        val graph = stubGraph()
        rule.setContent {
            val base = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(base.density, fontScale = 2.0f)) {
                PpmTheme { PpmApp(graph) }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Beta").assertExists()
        rule.onNodeWithText("Alpha task").assertExists()
        rule.checkScreenSemantics()
    }

    @Test fun resizeBetweenPhoneAndTabletPreservesSelectionAndTypedDraft() {
        val graph = stubGraph()
        var widthDp by mutableStateOf(390)
        rule.setContent {
            PpmTheme {
                Box(Modifier.width(widthDp.dp).fillMaxHeight()) {
                    PpmApp(graph)
                }
            }
        }
        rule.waitForIdle()
        // Open Alpha on phone width, then expand to tablet width: Alpha detail stays open beside Beta list.
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Alpha task").assertExists()

        widthDp = 840
        rule.waitForIdle()
        rule.onNodeWithText("Beta").assertExists()
        rule.onNodeWithText("Alpha task").assertExists()

        // Open New plan on tablet width, type a draft, then shrink to phone width: typed draft stays intact.
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        val draft = "Harbour expansion draft"
        rule.onAllNodes(hasSetTextAction())[1].performTextInput(draft)
        rule.waitForIdle()

        widthDp = 390
        rule.waitForIdle()
        rule.onNodeWithText(draft).assertExists()
    }

    @Test
    @Config(sdk = [36], qualifiers = "w600dp-h960dp")
    fun tabletBreakpoint600dpPassesSemanticsAtLargestText() {
        val graph = stubGraph()
        rule.setContent {
            val base = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(base.density, fontScale = 2.0f)) {
                PpmTheme { PpmApp(graph) }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Beta").assertExists()
        rule.onNodeWithText("Alpha task").assertExists()
        rule.checkScreenSemantics()
    }
}
