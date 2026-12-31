// MA-8.8: record text is never written to device storage, the HTTP client has no cache, and MainActivity sets
// FLAG_SECURE so screenshots, screen recordings and the Recents switcher do not capture record text.
package io.github.projectportfoliomanagement.mobile.app

import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.test.core.app.ApplicationProvider
import io.github.projectportfoliomanagement.mobile.api.OkHttpTransport
import io.github.projectportfoliomanagement.mobile.app.ui.PpmApp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class RecordPrivacyTest {
    @get:Rule val rule = createAndroidComposeRule<ComponentActivity>()

    @Test fun mainActivitySetsFlagSecure() {
        val controller = Robolectric.buildActivity(MainActivity::class.java).setup()
        try {
            val flags = controller.get().window.attributes.flags
            assertTrue(
                "MA-8.8: MainActivity must set FLAG_SECURE",
                (flags and WindowManager.LayoutParams.FLAG_SECURE) != 0,
            )
        } finally {
            controller.destroy()
        }
    }

    @Test fun defaultHttpClientHasNoCache() {
        assertFalse("MA-8.8: OkHttpTransport must have no HTTP cache", OkHttpTransport().hasCache)
    }

    @Test fun canaryRecordTextIsNeverWrittenToDiskOrPreferences() {
        val planCanary = "PPM_MA88_CANARY_PLAN_9F2A"
        val taskCanary = "PPM_MA88_CANARY_TASK_7C4E"
        val draftCanary = "PPM_MA88_CANARY_DRAFT_3B8D"
        val base = "https://ppm.example.org"
        val service = RouteTransport().apply {
            on("GET", "$base/api/plans", 200, """[{"pid":"p1","name":"$planCanary"}]""")
            on(
                "GET", "$base/api/plans/p1", 200,
                """{"name":"$planCanary","kind":"Project","code":"C-88","status":"Active"}""",
            )
            on("GET", "$base/api/plans?parent=p1", 200, "[]")
            on(
                "GET", "$base/api/plans/p1/tasks", 200,
                """{"tasks":[{"pid":"t1","title":"$taskCanary","status":"todo"}],"total":1,"truncated":false}""",
            )
        }
        val context = ApplicationProvider.getApplicationContext<PpmApplication>()
        val settingsStore = PreferencesSettingsStore(context).apply {
            save(ServerSettings(base, "https://id.example.org", "ppm-mobile"))
        }
        val tokens = InMemoryTokenStore(Tokens("access-token"))
        val graph = AppGraph(settingsStore, tokens, service, { }, io = Dispatchers.Unconfined)

        rule.setContent { PpmTheme { PpmApp(graph) } }
        rule.waitForIdle()
        rule.onNodeWithText(planCanary).performClick()
        rule.waitForIdle()
        rule.onNodeWithText(taskCanary).assertExists()

        // Navigate back and type a distinctive draft on New plan without saving.
        rule.activityRule.scenario.onActivity { it.onBackPressedDispatcher.onBackPressed() }
        rule.waitForIdle()
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        rule.onAllNodes(hasSetTextAction())[0].performTextInput(draftCanary)
        rule.waitForIdle()

        val canaries = listOf(planCanary, taskCanary, draftCanary)
        val roots = listOfNotNull(
            context.dataDir,
            context.filesDir,
            context.cacheDir,
            context.noBackupFilesDir,
        ).distinctBy { it.canonicalPath }

        for (root in roots) {
            if (!root.exists()) continue
            root.walkTopDown().filter { it.isFile && it.canRead() }.forEach { file ->
                val text = runCatching { file.readText() }.getOrDefault("")
                for (canary in canaries) {
                    assertFalse(
                        "MA-8.8: canary '$canary' leaked into ${file.path}",
                        text.contains(canary),
                    )
                }
            }
        }
    }
}
