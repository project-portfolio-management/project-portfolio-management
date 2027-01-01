// MA-6: the plans list, the plan screen, a move and a create against a stub service, each screen checked for MA-4 by
// checkScreenSemantics (tap targets, names, clipped text). Robolectric runs them on the JVM. The Accessibility Test
// Framework finds nothing under Robolectric, so it runs on a device instead: src/androidTest/AccessibilityChecksTest.kt.
package io.github.projectportfoliomanagement.mobile.app

import android.os.Bundle
import android.os.Parcel
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.test.core.app.ApplicationProvider
import androidx.test.platform.app.InstrumentationRegistry
import io.github.projectportfoliomanagement.mobile.api.HttpTransport
import io.github.projectportfoliomanagement.mobile.api.OkHttpTransport
import io.github.projectportfoliomanagement.mobile.app.ui.PpmApp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import io.github.projectportfoliomanagement.mobile.app.ui.ServerViewModel
import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.TokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import java.net.SocketTimeoutException
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlin.coroutines.CoroutineContext
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.assert
import org.junit.Assert.assertFalse
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class AppUiTest {
    @get:Rule val rule = createAndroidComposeRule<ComponentActivity>()

    private val base = "https://ppm.example.org"
    private val service = RouteTransport()
    private val opened = mutableListOf<String>()
    private lateinit var graph: AppGraph

    @Before fun service() {
        service.on("GET", "$base/api/plans", 200, """[{"pid":"p1","name":"Alpha"},{"pid":"p2","name":"Beta"}]""")
        service.on("GET", "$base/api/plans/search?q=beta", 200, """[{"pid":"p2","name":"Beta"}]""")
        service.on(
            "GET", "$base/api/plans/p1", 200,
            """{"name":"Alpha","kind":"Project","code":"A-1","status":{"Custom":"Paused for audit"},
               "start_date":"2027-01-04","target_date":"2027-06-30","unknown_field":true}""",
        )
        service.on("GET", "$base/api/plans?parent=p1", 200, """[{"pid":"c1","name":"Alpha child"}]""")
        service.on(
            "GET", "$base/api/plans/p1/tasks", 200,
            """{"tasks":[{"pid":"t1","title":"Write it","status":"todo","points":3,"due_date":"2027-02-01","sprint_pid":null}],"total":1,"truncated":false}""",
        )
    }

    /** Runs calls at once, except while `slow` is set: they then go to another thread, as in the app. */
    private class Calls : CoroutineDispatcher() {
        var slow = false
        val threads = mutableListOf<Thread>()
        override fun dispatch(context: CoroutineContext, block: Runnable) {
            if (slow) threads += Thread(block).also { it.start() } else block.run()
        }
    }

    /** Presses Create with the service's answer held back, runs [meanwhile], then lets the answer arrive. */
    private fun createSlowly(meanwhile: () -> Unit) {
        val arrived = CountDownLatch(1)
        val answer = CountDownLatch(1)
        service.beforeAnswer = {
            if (it.method == "POST") {
                arrived.countDown()
                check(answer.await(10, TimeUnit.SECONDS))
            }
        }
        calls.slow = true
        create()
        assert(arrived.await(10, TimeUnit.SECONDS))
        calls.slow = false
        meanwhile()
        answer.countDown()
        calls.threads.forEach { it.join(10_000) }
        rule.waitForIdle()
    }

    private val calls = Calls()

    private fun start(
        signedIn: Boolean = true,
        url: String = base,
        issuer: String = "https://id.example.org",
        io: CoroutineDispatcher = Dispatchers.Unconfined,
        tokens: TokenStore = InMemoryTokenStore(if (signedIn) Tokens("tok") else null),
        transport: HttpTransport = service,
    ) {
        graph = AppGraph(
            InMemorySettingsStore(ServerSettings(url, issuer, "ppm-mobile")),
            tokens,
            transport,
            { opened += it },
            io = io,
        )
        rule.setContent { PpmTheme { PpmApp(graph) } }
        rule.waitForIdle()
    }

    /** What a rotation does: the activity is made again, with its saved state and its view models. */
    private fun rotate() {
        rule.activityRule.scenario.recreate()
        rule.activityRule.scenario.onActivity { it.setContent { PpmTheme { PpmApp(graph) } } }
        rule.waitForIdle()
    }

    private fun checkScreen() = rule.checkScreenSemantics()

    private fun field(label: String): SemanticsNodeInteraction =
        rule.onNode(hasSetTextAction() and hasContentDescription(label, substring = true))

    private fun dialogButton(text: String) = rule.onNode(hasText(text) and hasClickAction() and hasAnyAncestor(isDialog()))

    @Test fun thePlansListShowsTheActivePlansAndSearches() {
        start()
        rule.onNodeWithText("Alpha").assertExists()
        rule.onNodeWithText("Beta").assertExists()
        assertEquals("Bearer tok", service.sent("GET", "$base/api/plans")!!.headers["Authorization"])
        checkScreen()

        field("Search plans").performTextInput("beta")
        rule.mainClock.advanceTimeBy(400)
        rule.waitForIdle()
        assertNotNull(service.sent("GET", "$base/api/plans/search?q=beta"))
        rule.onNodeWithText("Alpha").assertDoesNotExist()
        rule.onNodeWithText("Beta").assertExists()
    }

    @Test fun thePlanScreenShowsItsFieldsChildrenAndTasks() {
        start()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Alpha child").assertExists()
        rule.onNodeWithText("Write it").assertExists()
        // A custom status is shown by its text; status is a word in a Tag, not a colour.
        rule.onNode(hasContentDescription("Paused for audit", substring = true), useUnmergedTree = true).assertExists()
        rule.onNode(hasContentDescription("To do", substring = true), useUnmergedTree = true).assertExists()
        rule.onNodeWithText("A-1").assertExists()
        checkScreen()
    }

    // AU-150: the service answers a page of each list. One that is not the whole list says so; one that is says nothing.
    @Test fun eachListSaysWhenItIsCut() {
        val more = mapOf("link" to "<$base/api/plans?cursor=c>; rel=\"next\"")
        start()
        rule.onNodeWithText("Alpha").performClick()
        rule.onAllNodesWithText("Only the first", substring = true).assertCountEquals(0)
        back()
        rule.onAllNodesWithText("Only the first", substring = true).assertCountEquals(0)

        service.on("GET", "$base/api/plans", 200, """[{"pid":"p1","name":"Alpha"},{"pid":"p2","name":"Beta"}]""", more)
        service.on("GET", "$base/api/plans/search?q=beta", 200, """[{"pid":"p2","name":"Beta"}]""", more)
        service.on("GET", "$base/api/plans?parent=p1", 200, """[{"pid":"c1","name":"Alpha child"}]""", more)
        service.on(
            "GET", "$base/api/plans/p1/tasks", 200,
            """{"tasks":[{"pid":"t1","title":"Write it","status":"todo"}],"total":2001,"truncated":true}""", more,
        )
        field("Search plans").performTextInput("beta")
        rule.mainClock.advanceTimeBy(400)
        rule.waitForIdle()
        rule.onNodeWithText("Only the first 1 plans are shown", substring = true).assertExists()
        field("Search plans").performTextClearance()
        rule.mainClock.advanceTimeBy(400)
        rule.waitForIdle()
        rule.onNodeWithText("Only the first 2 plans are shown", substring = true).assertExists()
        checkScreen()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Only the first 1 child plans are shown.").assertExists()
        rule.onNodeWithText("Only the first 1 tasks are shown.", substring = true).assertExists()
        checkScreen()
    }

    // AU-150: the words belong to the search that was answered, not to what has been typed since.
    @Test fun aSearchThatFindsNothingNamesWhatWasSearched() {
        service.on("GET", "$base/api/plans/search?q=quay", 200, "[]")
        start()
        field("Search plans").performTextInput("quay")
        rule.mainClock.advanceTimeBy(400)
        rule.waitForIdle()
        rule.onNodeWithText("No plans match “quay”. Search finds whole words.").assertExists()
        rule.mainClock.autoAdvance = false
        field("Search plans").performTextInput("s")
        rule.mainClock.advanceTimeBy(100)
        rule.onNodeWithText("No plans match “quay”. Search finds whole words.").assertExists()
    }

    // AU-18: an empty stored date reads "Not set", as on iOS; a partial one is shown as stored.
    @Test fun anEmptyPlanDateReadsNotSetAndAPartialOneIsShownAsStored() {
        service.on("GET", "$base/api/plans/p1", 200, """{"name":"Alpha","start_date":"","target_date":"2027-06"}""")
        start()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("2027-06").assertExists()
        // Kind, status, code, organisation and the empty start date.
        rule.onAllNodesWithText("Not set", useUnmergedTree = true).assertCountEquals(5)
    }

    @Test fun aMoveSendsThePatchAndShowsTheNewStatus() {
        service.on("PATCH", "$base/api/plans/p1/tasks/t1", 200, """{"pid":"t1","title":"Write it","status":"done"}""")
        start()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Move Write it").performScrollTo().performClick()
        rule.onNodeWithText("Done").performClick()
        dialogButton("Move").performClick()
        rule.waitForIdle()
        val patch = service.sent("PATCH", "$base/api/plans/p1/tasks/t1")!!
        assertEquals("""{"status":"done"}""", patch.body)
        assertEquals("1.0", patch.headers["Accepts-version"])
        rule.onNode(hasContentDescription("Write it moved to Done.", substring = true), useUnmergedTree = true).assertExists()
        rule.onNode(hasContentDescription("To do", substring = true), useUnmergedTree = true).assertDoesNotExist()
        checkScreen()
    }

    @Test fun aRefusedMoveLeavesTheTaskWhereItWasAndNamesTheRule() {
        service.on("PATCH", "$base/api/plans/p1/tasks/t1", 403, """{"status":403,"detail":"rule writers: access=write"}""")
        start()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
        rule.onNodeWithContentDescription("Move Write it").performScrollTo().performClick()
        rule.onNodeWithText("In review").performClick()
        dialogButton("Move").performClick()
        rule.waitForIdle()
        rule.onNode(hasContentDescription("Write it was not moved. It is still To do.", substring = true), useUnmergedTree = true)
            .assertExists()
        rule.onNode(hasContentDescription("rule writers: access=write", substring = true), useUnmergedTree = true).assertExists()
        rule.onNode(hasContentDescription("To do\n", substring = true), useUnmergedTree = true).assertExists()
        checkScreen()
    }

    private fun serveGamma() {
        service.on("POST", "$base/api/plans", 201, """{"pid":"p9","name":"Gamma"}""")
        service.on("GET", "$base/api/plans/p9", 200, """{"name":"Gamma","code":"G-1"}""")
        service.on("GET", "$base/api/plans?parent=p9", 200, "[]")
        service.on("GET", "$base/api/plans/p9/tasks", 200, """{"tasks":[],"total":0,"truncated":false}""")
    }

    /** What a text field holds. `onNodeWithText` did not find typed values here, so the value is read itself. */
    private fun typed(label: String): String = field(label).fetchSemanticsNode().config[SemanticsProperties.EditableText].text

    private fun openNewPlan() {
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
    }

    private fun back() {
        rule.onNodeWithContentDescription("Back").performClick()
        rule.waitForIdle()
    }

    private fun create() {
        rule.onNodeWithText("Create plan").performScrollTo().performClick()
        rule.waitForIdle()
    }

    // AU-19: each opening of the form starts empty.
    @Test fun aSecondNewPlanFormStartsEmpty() {
        serveGamma()
        start()
        openNewPlan()
        field("Name").performTextInput("Gamma")
        field("Code").performTextInput("G-1")
        create()
        back()
        openNewPlan()
        assertEquals("", typed("Name"))
        assertEquals("", typed("Code"))
    }

    // AU-149: a rotation makes the activity again. The form and the place are kept, in memory only (MA-8.8).
    @Test fun aRotationKeepsTheTypedPlanAndThePlace() {
        service.on("POST", "$base/api/plans", 200, """{"pid":"p1","name":"Gamma"}""")
        start()
        rule.onNodeWithText("Alpha").performClick()
        rotate()
        rule.onNodeWithText("Alpha child").assertExists()
        back()
        openNewPlan()
        field("Name").performTextInput("Gamma")
        field("Code").performTextInput("G-1")
        rotate()
        field("Name").assert(hasText("Gamma"))
        field("Code").assert(hasText("G-1"))
        create()
        rule.onNodeWithText("Alpha child").assertExists()
        back()
        openNewPlan()
        field("Name").assert(!hasText("Gamma"))
    }

    // MA-8.8: what the system stores for the activity holds nothing typed and nothing the service answered.
    @Test fun noRecordTextIsInTheSavedState() {
        start()
        rule.onNodeWithText("Alpha").performClick()
        rule.onNodeWithText("Write it").assertExists()
        back()
        openNewPlan()
        field("Name").performTextInput("Gamma")
        rule.activityRule.scenario.onActivity {
            val saved = Bundle()
            InstrumentationRegistry.getInstrumentation().callActivityOnSaveInstanceState(it, saved)
            for (text in listOf("Gamma", "Alpha", "Write it")) assertFalse(text, stored(saved).contains(text))
            assertTrue("the check can find text", stored(saved.apply { putString("k", "Gamma") }).contains("Gamma"))
        }
    }

    private fun stored(bundle: Bundle): String {
        val parcel = Parcel.obtain()
        return try {
            parcel.writeBundle(bundle)
            parcel.marshall().filter { it != 0.toByte() }.toByteArray().toString(Charsets.ISO_8859_1)
        } finally {
            parcel.recycle()
        }
    }

    @Test fun aSaveFinishingAfterARotationOpensThePlan() {
        service.on("POST", "$base/api/plans", 200, """{"pid":"p1","name":"Gamma"}""")
        start(io = calls)
        openNewPlan()
        field("Name").performTextInput("Gamma")
        createSlowly { rotate() }
        rule.onNodeWithText("Alpha child").assertExists()
    }

    // MA-8.8: what a rotation keeps, signing out still drops; and a place in a later session is kept as well.
    @Test fun aRotationKeepsNothingOfAnEndedSession() {
        start()
        openNewPlan()
        field("Name").performTextInput("Gamma")
        rule.runOnIdle { graph.signOut() }
        rotate()
        rule.runOnIdle { graph.signedIn(Tokens("tok2")) }
        rule.onNodeWithText("Beta").assertExists()
        openNewPlan()
        field("Name").assert(!hasText("Gamma"))
        rotate()
        field("Name").assertExists()
    }

    // AU-19: a save that finishes after Back opens nothing.
    @Test fun aSaveFinishingAfterBackOpensNothing() {
        serveGamma()
        start(io = calls)
        openNewPlan()
        field("Name").performTextInput("Gamma")
        createSlowly { back() }
        assertNotNull(service.sent("POST", "$base/api/plans"))
        rule.onNodeWithText("Alpha").assertExists()
        rule.onNodeWithText("This plan has no tasks.").assertDoesNotExist()
    }

    // AU-19: nor does it take over a form opened since.
    @Test fun aSaveFinishingAfterAReopenedFormLeavesThatForm() {
        serveGamma()
        start(io = calls)
        openNewPlan()
        field("Name").performTextInput("Gamma")
        createSlowly {
            back()
            openNewPlan()
            field("Name").performTextInput("Delta")
        }
        assertEquals("Delta", typed("Name"))
    }

    // AU-146: the first try may have made the plan, so a second must be known for the same one. A changed plan is another
    // request, for which the service refuses the first one's key; so is the same plan typed in a new form.
    @Test fun aCreateTriedAgainSendsTheSameKeyAndAnotherPlanAnother() {
        start()
        val keys = { service.requests.filter { it.method == "POST" }.map { it.headers["Idempotency-Key"] } }
        service.beforeAnswer = { if (it.method == "POST") throw SocketTimeoutException() }
        openNewPlan()
        field("Name").performTextInput("Gamma")
        create()
        rule.onNodeWithText("Try again").performScrollTo().performClick()
        rule.waitForIdle()
        assertEquals(2, keys().size)
        assertTrue("a key of visible ASCII", keys()[0].orEmpty().matches(Regex("[!-~]{1,255}")))
        assertEquals("the same plan, tried again", keys()[0], keys()[1])
        field("Code").performTextInput("G-1")
        create()
        assertNotEquals("a changed plan", keys()[0], keys()[2])
        field("Code").performTextClearance()
        create()
        assertEquals("the first plan again", keys()[0], keys()[3])
        back()
        openNewPlan()
        field("Name").performTextInput("Gamma")
        create()
        assertEquals("a key for each form and body", 3, keys().toSet().size)
    }

    // AU-146: the service answers 409 to a key whose first answer was not kept: not a duplicate plan.
    @Test fun aCreateWhoseAnswerWasNotKeptSaysToLookForThePlan() {
        service.on("POST", "$base/api/plans", 409, """{"status":409,"code":"idempotency_answer_not_kept","detail":"x"}""")
        start()
        openNewPlan()
        field("Name").performTextInput("Gamma")
        create()
        rule.onNode(hasContentDescription("may have created it", substring = true), useUnmergedTree = true).assertExists()
        rule.onNode(hasContentDescription("already exists", substring = true), useUnmergedTree = true).assertDoesNotExist()
        checkScreen()
    }

    // AU-146: while the first request runs, the safe thing is the same form again: another form would make a second plan.
    @Test fun aCreateWhoseFirstTryStillRunsSaysToWaitAndPressAgain() {
        serveGamma()
        service.on("POST", "$base/api/plans", 409, """{"status":409,"code":"idempotency_in_progress","detail":"still running"}""")
        start()
        openNewPlan()
        field("Name").performTextInput("Gamma")
        create()
        rule.onNode(hasContentDescription("press Create plan again in this form", substring = true), useUnmergedTree = true).assertExists()
        checkScreen()
        serveGamma()
        create()
        rule.onNodeWithText("This plan has no tasks.").assertExists()
        assertEquals(1, service.requests.filter { it.method == "POST" }.map { it.headers["Idempotency-Key"] }.toSet().size)
    }

    @Test fun aCreatePostsThePlanAndOpensIt() {
        service.on("POST", "$base/api/plans", 201, """{"pid":"p9","name":"Gamma"}""")
        service.on("GET", "$base/api/plans/p9", 200, """{"name":"Gamma","code":"G-1"}""")
        service.on("GET", "$base/api/plans?parent=p9", 200, "[]")
        service.on("GET", "$base/api/plans/p9/tasks", 200, """{"tasks":[],"total":0,"truncated":false}""")
        start()
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        checkScreen()
        field("Name").performTextInput("Gamma")
        field("Code").performTextInput("G-1")
        field("Start date").performTextInput("2027-03-01")
        rule.onNodeWithText("Create plan").performScrollTo().performClick()
        rule.waitForIdle()
        assertEquals(
            """{"name":"Gamma","code":"G-1","start_date":"2027-03-01"}""",
            service.sent("POST", "$base/api/plans")!!.body,
        )
        rule.onNodeWithText("Gamma").assertExists()
        rule.onNodeWithText("This plan has no tasks.").assertExists()
        checkScreen()
    }

    @Test fun aCreateThatTheServiceRefusesShowsEveryProblemBesideItsField() {
        service.on(
            "POST", "$base/api/plans", 422,
            """{"status":422,"code":"validation","detail":"code: exceeds 4096 characters; in_language: \"x\" is not a valid BCP-47 tag"}""",
        )
        start()
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        field("Name").performTextInput("Gamma")
        rule.onNodeWithText("Create plan").performScrollTo().performClick()
        rule.waitForIdle()
        rule.onNodeWithText("There is a problem").assertExists()
        // In the summary (a button that focuses the field) and beside the field (the field's error).
        rule.onNode(hasText("code: exceeds 4096 characters") and hasClickAction()).assertExists()
        rule.onNode(hasText("in_language: \"x\" is not a valid BCP-47 tag") and hasClickAction()).assertExists()
        rule.onNode(hasSetTextAction() and hasContentDescription("Code", substring = true)).assertExists()
        checkScreen()
    }

    @Test fun aCreateWithNoNameIsStoppedBeforeTheService() {
        start()
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Create plan").performScrollTo().performClick()
        rule.waitForIdle()
        rule.onNode(hasText("Enter a name for the plan.") and hasClickAction()).assertExists()
        assertNull(service.sent("POST", "$base/api/plans"))
    }

    @Test fun aDuplicateCreateSaysAPlanLikeThisExists() {
        service.on("POST", "$base/api/plans", 409, """{"status":409,"code":"conflict","detail":"duplicates found"}""")
        start()
        rule.onNodeWithText("New plan").performClick()
        rule.waitForIdle()
        field("Name").performTextInput("Alpha")
        rule.onNodeWithText("Create plan").performScrollTo().performClick()
        rule.waitForIdle()
        rule.onNode(hasContentDescription("A plan like this already exists.", substring = true), useUnmergedTree = true)
            .assertExists()
    }

    @Test fun a401SignsOutAndAsksForSignIn() {
        service.on("GET", "$base/api/plans", 401, """{"status":401}""")
        start()
        rule.waitForIdle()
        rule.onNode(hasContentDescription("Your session has ended. Sign in again.", substring = true), useUnmergedTree = true)
            .assertExists()
        assertTrue(!graph.signedIn)
        checkScreen()
    }

    // AU-150: as on iOS. The notice goes with the next sign-in or another server.
    @Test fun signingOutSaysSo() {
        start()
        val notice = { rule.onNode(hasContentDescription("You are signed out.", substring = true), useUnmergedTree = true) }
        rule.onNodeWithText("Sign out").performClick()
        rule.waitForIdle()
        notice().assertExists()
        checkScreen()
        rule.runOnIdle { graph.signedIn(Tokens("tok2")) }
        rule.onNodeWithText("Alpha").assertExists()
        rule.runOnIdle { graph.sessionExpired(graph.sessionGeneration) }
        rule.onNode(hasContentDescription("Your session has ended", substring = true), useUnmergedTree = true).assertExists()
        notice().assertDoesNotExist()
        rule.runOnIdle { graph.signedIn(Tokens("tok3")); graph.signOut() }
        notice().assertExists()
        rule.runOnIdle { graph.saveSettings(graph.settings!!.copy(serviceUrl = "https://other.example.org")) }
        notice().assertDoesNotExist()
    }

    // AU-150: as on iOS. The rows may answer an earlier search, and would be read as this one's.
    @Test fun aFailedLoadTakesTheOldRowsAway() {
        service.on("GET", "$base/api/plans/search?q=beta", 503, "{}")
        start()
        rule.onNodeWithText("Alpha").assertExists()
        field("Search plans").performTextInput("beta")
        rule.mainClock.advanceTimeBy(400)
        rule.waitForIdle()
        rule.onNode(hasContentDescription("The service could not be reached", substring = true), useUnmergedTree = true).assertExists()
        rule.onNodeWithText("Alpha").assertDoesNotExist()
        service.on("GET", "$base/api/plans/search?q=beta", 200, """[{"pid":"p2","name":"Beta"}]""")
        rule.onNodeWithText("Try again").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Beta").assertExists()
    }

    // AU-54: the notice was about the old server's session.
    @Test fun changingServerDropsTheSessionEndedNotice() {
        service.on("GET", "$base/api/plans", 401, """{"status":401}""")
        start()
        rule.waitForIdle()
        assertTrue(graph.sessionEnded)
        rule.runOnIdle { graph.saveSettings(graph.settings!!.copy(serviceUrl = "https://other.example.org")) }
        rule.waitForIdle()
        assertTrue(!graph.sessionEnded)
        rule.onNode(hasContentDescription("Your session has ended", substring = true), useUnmergedTree = true)
            .assertDoesNotExist()
    }

    // AU-54: an answer to a call made before a sign-out says nothing about what came after it. The screens pass the
    // generation they read before calling; this drives the check itself, not a late answer through a screen.
    @Test fun a401FromAnEndedSessionNeitherSaysSoNorEndsTheNextOne() {
        start()
        rule.waitForIdle()
        val before = graph.sessionGeneration
        rule.runOnIdle { graph.signOut(); graph.sessionExpired(before) }
        assertTrue("a sign-out that was asked for", !graph.sessionEnded)
        rule.runOnIdle { graph.signedIn(Tokens("next")); graph.sessionExpired(before) }
        assertTrue("the next session goes on", graph.signedIn && !graph.sessionEnded)
    }

    // AU-34: the notice does not depend on a screen still being there to read the refused call's answer. Redrawing for
    // the sign-out cancels the screen that made it.
    @Test fun aRefusedRefreshSaysTheSessionEndedWithNoScreenReadingTheAnswer() {
        val id = "https://id.example.org"
        service.on(
            "GET", "$id/.well-known/openid-configuration", 200,
            """{"issuer":"$id","authorization_endpoint":"$id/auth","token_endpoint":"$id/token"}""",
        )
        service.on("POST", "$id/token", 400, """{"error":"invalid_grant"}""")
        start()
        val before = graph.sessionGeneration
        graph.session.signedIn(Tokens("old", refreshToken = "r", expiresAt = 0))
        rule.runOnIdle { graph.api().listPlans() }
        rule.waitForIdle()
        rule.onNode(hasContentDescription("Your session has ended. Sign in again.", substring = true), useUnmergedTree = true)
            .assertExists()
        assertTrue(!graph.signedIn)
        assertTrue("cached screens are dropped", graph.sessionGeneration > before)
    }

    @Test fun aServerThatCannotBeReachedOffersToTryAgain() {
        service.on("GET", "$base/api/plans", 503, "")
        start()
        rule.onNode(hasContentDescription("The service could not be reached", substring = true), useUnmergedTree = true)
            .assertExists()
        service.on("GET", "$base/api/plans", 200, """[{"pid":"p1","name":"Alpha"}]""")
        rule.onNodeWithText("Try again").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Alpha").assertExists()
    }

    @Test fun signInOpensTheBrowserWithPkceAndTheRedirectCompletesIt() {
        val id = "https://id.example.org"
        service.on(
            "GET", "$id/.well-known/openid-configuration", 200,
            """{"issuer":"$id","authorization_endpoint":"$id/auth","token_endpoint":"$id/token"}""",
        )
        service.on("POST", "$id/token", 200, """{"access_token":"fresh","expires_in":300}""")
        start(signedIn = false)
        // Not a development address: no way round signing in.
        rule.onNodeWithText("Continue without signing in").assertDoesNotExist()
        checkScreen()
        rule.onNode(hasText("Sign in") and hasClickAction()).performClick()
        rule.waitForIdle()
        val url = opened.single()
        assertTrue(url, url.startsWith("$id/auth?response_type=code&client_id=ppm-mobile&"))
        assertTrue(url, "code_challenge_method=S256" in url)
        val state = graph.pending!!.state
        graph.redirect = "${ServerSettings.REDIRECT_SCHEME}:/oauth2redirect?code=abc&state=$state"
        rule.waitForIdle()
        assertTrue("code_verifier=" in service.sent("POST", "$id/token")!!.body!!)
        rule.onNodeWithText("Alpha").assertExists()
        assertEquals("Bearer fresh", service.sent("GET", "$base/api/plans")!!.headers["Authorization"])
    }

    // AU-147: a device whose protected store does not work.
    @Test fun aSignInTheDeviceCannotKeepSaysSo() {
        val id = "https://id.example.org"
        service.on(
            "GET", "$id/.well-known/openid-configuration", 200,
            """{"issuer":"$id","authorization_endpoint":"$id/auth","token_endpoint":"$id/token"}""",
        )
        service.on("POST", "$id/token", 200, """{"access_token":"fresh","expires_in":300}""")
        start(signedIn = false, tokens = KeystoreTokenStore(ApplicationProvider.getApplicationContext()))
        rule.onNode(hasText("Sign in") and hasClickAction()).performClick()
        rule.waitForIdle()
        graph.redirect = "${ServerSettings.REDIRECT_SCHEME}:/oauth2redirect?code=abc&state=${graph.pending!!.state}"
        rule.waitForIdle()
        rule.onNode(hasContentDescription("could not keep the sign-in", substring = true), useUnmergedTree = true).assertExists()
        assertTrue(!graph.signedIn)
        assertNull(service.sent("GET", "$base/api/plans"))
        checkScreen()
    }

    // AU-147: saved by an earlier version, it ended the app at every start.
    @Test fun aSavedAddressWithABadPortIsAnErrorAndNotACrash() {
        start(url = "https://ppm.example.org:99999", transport = OkHttpTransport())
        rule.onNode(hasContentDescription("The service could not be reached", substring = true), useUnmergedTree = true).assertExists()
        val vm = ServerViewModel(graph)
        vm.checkAddress()
        assertEquals(listOf("url" to R.string.server_error_url), vm.problems)
        assertTrue(!vm.save())
    }

    // Another redirect (a second press, the end-session return) while the tokens are fetched says that a sign-in was interrupted; it
    // does not cancel the one under way.
    @Test fun aSecondRedirectDoesNotCancelTheSignInUnderWay() {
        val id = "https://id.example.org"
        service.on(
            "GET", "$id/.well-known/openid-configuration", 200,
            """{"issuer":"$id","authorization_endpoint":"$id/auth","token_endpoint":"$id/token"}""",
        )
        service.on("POST", "$id/token", 200, """{"access_token":"fresh","expires_in":300}""")
        start(signedIn = false, io = calls)
        rule.onNode(hasText("Sign in") and hasClickAction()).performClick()
        rule.waitForIdle()
        val redirect = "${ServerSettings.REDIRECT_SCHEME}:/oauth2redirect?code=abc&state=${graph.pending!!.state}"
        val arrived = CountDownLatch(1)
        val answer = CountDownLatch(1)
        service.beforeAnswer = {
            if (it.method == "POST") {
                arrived.countDown()
                check(answer.await(10, TimeUnit.SECONDS))
            }
        }
        calls.slow = true
        graph.redirect = redirect
        rule.waitForIdle()
        assertTrue(arrived.await(10, TimeUnit.SECONDS))
        calls.slow = false
        graph.redirect = redirect
        rule.waitForIdle()
        rule.onNode(hasText("The sign-in was interrupted", substring = true), useUnmergedTree = true).assertExists()
        assertTrue(!graph.signedIn)
        answer.countDown()
        calls.threads.forEach { it.join(10_000) }
        rule.waitForIdle()
        assertTrue(graph.signedIn)
        rule.onNodeWithText("Alpha").assertExists()
    }

    // AU-276: a new process has no sign-in under way, so the redirect that reaches it answers one that was lost.
    @Test fun aRedirectToAProcessThatLostTheSignInSaysInterrupted() {
        start(signedIn = false)
        assertNull(graph.pending)
        graph.redirect = "${ServerSettings.REDIRECT_SCHEME}:/oauth2redirect?code=abc&state=lost"
        rule.waitForIdle()
        rule.onNode(hasContentDescription("The sign-in was interrupted", substring = true), useUnmergedTree = true).assertExists()
        assertNull(service.sent("POST", "https://id.example.org/token"))
        assertTrue(!graph.signedIn)
        checkScreen()
    }

    @Test fun aRefusalFromTheProviderToAProcessThatLostTheSignInSaysInterrupted() {
        start(signedIn = false)
        graph.redirect = "${ServerSettings.REDIRECT_SCHEME}:/oauth2redirect?error=access_denied&state=lost"
        rule.waitForIdle()
        rule.onNode(hasContentDescription("The sign-in was interrupted", substring = true), useUnmergedTree = true).assertExists()
    }

    // The provider sends the browser back after a sign-out with neither a code nor an error: that is not a lost sign-in.
    @Test fun theReturnFromASignOutSaysNothingWasInterrupted() {
        start(signedIn = false)
        for (redirect in listOf("/oauth2redirect", "/oauth2redirect?state=x", "/oauth2redirect?session_state=code")) {
            graph.redirect = "${ServerSettings.REDIRECT_SCHEME}:$redirect"
            rule.waitForIdle()
            rule.onAllNodes(hasContentDescription("interrupted", substring = true), useUnmergedTree = true).assertCountEquals(0)
        }
    }

    @Test fun aRedirectWithTheWrongStateIsRefused() {
        val id = "https://id.example.org"
        service.on(
            "GET", "$id/.well-known/openid-configuration", 200,
            """{"issuer":"$id","authorization_endpoint":"$id/auth","token_endpoint":"$id/token"}""",
        )
        start(signedIn = false)
        rule.onNode(hasText("Sign in") and hasClickAction()).performClick()
        rule.waitForIdle()
        graph.redirect = "${ServerSettings.REDIRECT_SCHEME}:/oauth2redirect?code=abc&state=forged"
        rule.waitForIdle()
        rule.onNode(hasContentDescription("did not match this sign-in", substring = true), useUnmergedTree = true).assertExists()
        assertNull(service.sent("POST", "$id/token"))
        assertTrue(!graph.signedIn)
    }

    @Test fun aDevelopmentAddressOffersToContinueWithoutSigningIn() {
        val dev = "http://10.0.2.2:5150"
        service.on("GET", "$dev/api/plans", 200, """[{"pid":"p1","name":"Local plan"}]""")
        start(signedIn = false, url = dev, issuer = "")
        rule.onNodeWithText("Continue without signing in").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("Local plan").assertExists()
        assertNull(service.sent("GET", "$dev/api/plans")!!.headers["Authorization"])
    }

    // AU-275: something answering at the address is not the service unless it says {"ok":true}.
    @Test fun anAddressThatAnswersAsSomethingElseIsNotReady() {
        graph = AppGraph(InMemorySettingsStore(), InMemoryTokenStore(), service, { }, io = Dispatchers.Unconfined)
        rule.setContent { PpmTheme { PpmApp(graph) } }
        rule.waitForIdle()
        val answers = listOf(
            200 to "<html><body>Welcome</body></html>", 200 to "", 200 to """{"ok":false}""", 200 to """{"ok":"true"}""",
            404 to "Not Found",
        )
        for ((n, answer) in answers.withIndex()) {
            service.on("GET", "https://site$n.example.org/_health/ready", answer.first, answer.second)
            field("Service address").performTextClearanceAndInput("https://site$n.example.org")
            rule.onNodeWithText("Check address").performScrollTo().performClick()
            rule.waitForIdle()
            rule.onNode(hasContentDescription("answered, but not as the portfolio service", substring = true), useUnmergedTree = true)
                .assertExists("$answer")
            rule.onAllNodes(hasContentDescription("is ready", substring = true), useUnmergedTree = true).assertCountEquals(0)
        }
        checkScreen()
    }

    @Test fun theServerScreenChecksTheAddressAndRefusesPlainHttp() {
        service.on("GET", "https://other.example.org/_health/ready", 200, """{"ok":true}""")
        graph = AppGraph(InMemorySettingsStore(), InMemoryTokenStore(), service, { }, io = Dispatchers.Unconfined)
        rule.setContent { PpmTheme { PpmApp(graph) } }
        rule.waitForIdle()
        checkScreen()
        field("Service address").performTextInput("http://other.example.org")
        rule.onNodeWithText("Save").performScrollTo().performClick()
        rule.waitForIdle()
        rule.onNodeWithText("There is a problem").assertExists()
        assertNull(graph.settings)
        checkScreen()
        field("Service address").performTextInput("")
        field("Service address").performTextClearanceAndInput("https://other.example.org")
        rule.onNodeWithText("Check address").performScrollTo().performClick()
        rule.waitForIdle()
        val ready = hasContentDescription("The service answered and is ready.", substring = true)
        rule.onNode(ready, useUnmergedTree = true).assertExists()
        // The answer was for that address: an edit takes it away.
        field("Service address").performTextInput("x")
        rule.waitForIdle()
        rule.onAllNodes(ready, useUnmergedTree = true).assertCountEquals(0)
        field("Service address").performTextClearanceAndInput("https://other.example.org")
        field("Sign-in issuer").performTextInput("https://id.example.org")
        field("Client ID").performTextInput("ppm-mobile")
        rule.onNodeWithText("Save").performScrollTo().performClick()
        rule.waitForIdle()
        assertEquals(ServerSettings("https://other.example.org", "https://id.example.org", "ppm-mobile"), graph.settings)
        rule.onNode(hasText("Sign in") and hasClickAction()).assertExists()
    }

    @Test fun aReadinessAnswerForAnAddressEditedSinceIsDropped() {
        service.on("GET", "https://other.example.org/_health/ready", 200, """{"ok":true}""")
        val arrived = CountDownLatch(1)
        val answer = CountDownLatch(1)
        service.beforeAnswer = {
            if (it.url.endsWith("/_health/ready")) {
                arrived.countDown()
                check(answer.await(10, TimeUnit.SECONDS))
            }
        }
        graph = AppGraph(InMemorySettingsStore(), InMemoryTokenStore(), service, { }, io = calls)
        rule.setContent { PpmTheme { PpmApp(graph) } }
        rule.waitForIdle()
        field("Service address").performTextInput("https://other.example.org")
        calls.slow = true
        rule.onNodeWithText("Check address").performScrollTo().performClick()
        assert(arrived.await(10, TimeUnit.SECONDS))
        calls.slow = false
        rule.waitForIdle()
        // One check at a time.
        rule.onNodeWithText("Check address").assertIsNotEnabled()
        field("Service address").performTextInput(".invalid")
        rule.waitForIdle()
        rule.onNodeWithText("Check address").assertIsEnabled()
        answer.countDown()
        calls.threads.forEach { it.join(10_000) }
        rule.waitForIdle()
        rule.onAllNodes(hasContentDescription("The service answered and is ready.", substring = true), useUnmergedTree = true)
            .assertCountEquals(0)
        assertEquals(1, service.requests.count { it.url.endsWith("/_health/ready") })
    }

    private fun SemanticsNodeInteraction.performTextClearanceAndInput(text: String) {
        performTextClearance()
        performTextInput(text)
    }
}
