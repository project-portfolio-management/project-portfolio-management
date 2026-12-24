// AG-31: a refusal that comes when the plan cannot say it (another task's dialog is open, or the person has left the plan) is said
// once, later.
package io.github.projectportfoliomanagement.mobile.app

import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasStateDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.lifecycle.ViewModel
import io.github.projectportfoliomanagement.mobile.api.Task
import io.github.projectportfoliomanagement.mobile.app.ui.MovesViewModel
import io.github.projectportfoliomanagement.mobile.app.ui.Navigator
import io.github.projectportfoliomanagement.mobile.app.ui.PpmApp
import io.github.projectportfoliomanagement.mobile.app.ui.PpmTheme
import io.github.projectportfoliomanagement.mobile.app.ui.Screen
import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import kotlinx.coroutines.CoroutineDispatcher
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import kotlin.coroutines.CoroutineContext

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class LateRefusalTest {
    @get:Rule val rule = createAndroidComposeRule<ComponentActivity>()

    /** Runs calls at once, except while [hold] is set: they then wait for [answer]. */
    private class Calls : CoroutineDispatcher() {
        var hold = false
        private val held = mutableListOf<Runnable>()
        override fun dispatch(context: CoroutineContext, block: Runnable) {
            if (hold) held += block else block.run()
        }

        fun answerFirst() = held.removeAt(0).run()

        fun answerLast() = held.removeAt(held.lastIndex).run()

        fun answer() {
            val due = held.toList()
            held.clear()
            check(due.isNotEmpty()) { "no call was held" }
            due.forEach(Runnable::run)
        }
    }

    private val calls = Calls()
    private val base = "https://ppm.example.org"
    private val service = RouteTransport()
    private val graph = AppGraph(
        InMemorySettingsStore(ServerSettings(base, "https://id.example.org", "ppm-mobile")),
        InMemoryTokenStore(Tokens("tok")),
        service.apply {
            val tasks = (1..20).joinToString(",") { """{"pid":"t$it","title":"Task $it","status":"todo"}""" }
            on("GET", "$base/api/plans", 200, """[{"pid":"p1","name":"Alpha"}]""")
            on("GET", "$base/api/plans/p1", 200, """{"name":"Alpha"}""")
            // Enough child plans that what is above the tasks is below the first screen.
            val children = (1..20).joinToString(",") { """{"pid":"c$it","name":"Child $it"}""" }
            on("GET", "$base/api/plans?parent=p1", 200, "[$children]")
            on("GET", "$base/api/plans/p1/tasks", 200, """{"tasks":[$tasks],"total":20,"truncated":false}""")
            on("GET", "$base/api/plans/c1", 200, """{"name":"Child 1"}""")
            on("GET", "$base/api/plans?parent=c1", 200, "[]")
            on("GET", "$base/api/plans/c1/tasks", 200, """{"tasks":[{"pid":"t21","title":"Task 21","status":"todo"}],"total":1,"truncated":false}""")
            on("PATCH", "$base/api/plans/c1/tasks/t21", 403, """{"status":403,"detail":"rule writers: access=write"}""")
            on("PATCH", "$base/api/plans/p1/tasks/t18", 200, """{"pid":"t18","title":"Task 18","status":"done"}""")
            on("PATCH", "$base/api/plans/p1/tasks/t19", 403, """{"status":403,"detail":"rule writers: access=write"}""")
            on("PATCH", "$base/api/plans/p1/tasks/t20", 403, """{"status":403,"detail":"rule writers: access=write"}""")
        },
        {},
        io = calls,
    )

    @Before fun openThePlan() {
        rule.setContent { PpmTheme { PpmApp(graph) } }
        openPlan()
    }

    private fun openPlan() {
        rule.waitForIdle()
        rule.onNodeWithText("Alpha").performClick()
        rule.waitForIdle()
    }

    private fun leavePlan() {
        rule.onNodeWithContentDescription("Back").performClick()
        rule.waitForIdle()
    }

    private fun openDialog(task: Int) {
        rule.onNodeWithContentDescription("Move Task $task").performScrollTo().performClick()
        rule.waitForIdle()
    }

    private fun dialogButton(text: String) = rule.onNode(hasText(text) and hasClickAction() and hasAnyAncestor(isDialog()))

    private fun confirm() {
        rule.onNodeWithText("Done").performClick()
        dialogButton("Move").performClick()
        rule.waitForIdle()
    }

    /** Asks for a move whose answer waits for [Calls.answer]. */
    private fun moveHeld(task: Int) {
        openDialog(task)
        calls.hold = true
        confirm()
        calls.hold = false
    }

    private fun answer() {
        rule.runOnUiThread { calls.answer() }
        rule.waitForIdle()
    }

    private fun refusal(task: Int): SemanticsNodeInteraction =
        rule.onNode(hasContentDescription("Task $task was not moved. It is still To do.", substring = true), useUnmergedTree = true)

    @Test fun aRefusalUnderAnotherTasksDialogIsSaidWhenThatTaskIsMoved() {
        moveHeld(20)
        openDialog(18)
        answer()
        refusal(20).assertDoesNotExist()
        confirm()
        refusal(20).assertIsDisplayed()
        rule.onNode(hasContentDescription("Task 18 moved to Done.", substring = true), useUnmergedTree = true).assertExists()
        // Said once: the next dialog begins with nothing left over.
        openDialog(18)
        dialogButton("Cancel").performClick()
        rule.waitForIdle()
        refusal(20).assertDoesNotExist()
    }

    @Test fun twoRefusalsAreBothSaid() {
        moveHeld(20)
        openDialog(19)
        answer()
        confirm()
        refusal(20).assertExists()
        refusal(19).assertExists()
        rule.checkScreenSemantics()
    }

    @Test fun aRefusalIsSaidWhenTheDialogIsCancelled() {
        moveHeld(20)
        openDialog(19)
        answer()
        dialogButton("Cancel").performClick()
        rule.waitForIdle()
        refusal(20).assertIsDisplayed()
    }

    @Test fun aRefusalAfterThePlanWasLeftIsSaidOnceWhenItIsOpenedAgain() {
        moveHeld(20)
        leavePlan()
        answer()
        openPlan()
        refusal(20).assertIsDisplayed()
        leavePlan()
        openPlan()
        rule.onNodeWithContentDescription("Move Task 20").assertExists()
        refusal(20).assertDoesNotExist()
    }

    /** A rotation closes the dialog, and the refusal that it covered has not been seen. */
    @Test fun aRefusalUnderADialogOutlivesARotation() {
        moveHeld(20)
        openDialog(19)
        answer()
        rotate()
        refusal(20).assertIsDisplayed()
    }

    /** A plan opened again is loaded in parts, and its child plans come after the refusal was drawn. */
    @Test fun childPlansThatComeLaterDoNotPushTheRefusalOutOfView() {
        moveHeld(20)
        leavePlan()
        answer()
        calls.hold = true
        openPlan()
        refusal(20).assertDoesNotExist()
        answer()
        refusal(20).assertIsDisplayed()
        rule.onNodeWithText("Child 1").assertDoesNotExist()
        answer()
        rule.onNodeWithText("Child 1").assertExists()
        refusal(20).assertIsDisplayed()
    }

    /** MA-8.8: record text is held while it is shown. What was read of a plan is gone when it is opened again. */
    @Test fun aPlanThatWasLeftIsNotHeld() {
        leavePlan()
        calls.hold = true
        openPlan()
        rule.onNodeWithText("Loading", substring = true).assertExists()
        rule.onNodeWithText("Task 1").assertDoesNotExist()
        answer()
        answer()
        answer()
        rule.onNodeWithText("Task 1").assertExists()
    }

    /** The plan was opened again before the answer, and may have read the task as it was. */
    @Test fun aMoveAnsweredAfterThePlanWasOpenedAgainShowsTheNewStatus() {
        moveHeld(18)
        leavePlan()
        openPlan()
        rule.onNodeWithContentDescription("Move Task 18").assertIsNotEnabled()
        rule.onNode(hasContentDescription("Done\n", substring = true), useUnmergedTree = true).assertDoesNotExist()
        answer()
        rule.onNode(hasContentDescription("Task 18 moved to Done.", substring = true), useUnmergedTree = true).assertExists()
        rule.onNode(hasContentDescription("Done\n", substring = true), useUnmergedTree = true).assertExists()
        rule.onNodeWithContentDescription("Move Task 18").assertIsEnabled()
    }

    /** Not cleared, its model would go on listening for moves, and hold the plan until the session ends. */
    @Test fun leavingAPlanClearsItsModel() {
        val cleared = mutableListOf<String>()
        class Held(val name: String) : ViewModel() {
            override fun onCleared() { cleared += name }
        }
        val nav = Navigator()
        val screens = listOf("p1", "c1", "p2").map { name -> Screen.Plan(name).also { it.viewModelStore.put("plan", Held(name)) } }
        nav.push(screens[0])
        nav.push(screens[1])
        assertEquals(emptyList<String>(), cleared)
        nav.pop()
        assertEquals(listOf("c1"), cleared)
        nav.replaceTop(screens[2])
        assertEquals(listOf("c1", "p1"), cleared)
        nav.clear()
        assertEquals(listOf("c1", "p1", "p2"), cleared)
    }

    private fun task(pid: String) = Task(pid = pid, title = pid, status = "todo")

    @Test fun whatOnePlanHasSaidIsNotTakenForSaidInAnother() = rule.runOnUiThread {
        val moves = MovesViewModel(graph)
        moves.move("p1", task("t20"), "done")
        moves.move("c1", task("t21"), "done")
        moves.drew(moves.refusalsIn("c1"))
        moves.forgetSaid("p1")
        moves.forgetSaid("c1")
        assertEquals(listOf("t20"), moves.refusalsIn("p1").map { it.task })
        assertEquals(emptyList<MovesViewModel.Refusal>(), moves.refusalsIn("c1"))
    }

    @Test fun oneMoveOfATaskIsSentAtATime() = rule.runOnUiThread {
        val moves = MovesViewModel(graph)
        calls.hold = true
        moves.move("p1", task("t20"), "done")
        moves.move("p1", task("t20"), "blocked")
        moves.move("p1", task("t19"), "done")
        calls.answer()
        assertEquals(2, service.requests.count { it.method == "PATCH" })
    }

    /** What stops the plan from loading may be what stopped the move, so the plan does not wait to be loaded. */
    @Test fun aRefusalIsSaidOnAPlanThatCannotBeLoaded() {
        moveHeld(20)
        leavePlan()
        answer()
        service.on("GET", "$base/api/plans/p1", 503, "{}")
        openPlan()
        rule.onNodeWithText("Try again").assertExists()
        refusal(20).assertIsDisplayed()
        leavePlan()
        openPlan()
        refusal(20).assertDoesNotExist()
    }

    /** Asks for a move of task 18, leaves the plan by [leave] and comes back by [back], and answers all but the move and the tasks. */
    private fun moveWhileThePlanLoads(leave: () -> Unit, back: () -> Unit) {
        moveHeld(18)
        leave()
        calls.hold = true
        back()
        repeat(2) {
            rule.runOnUiThread { calls.answerLast() }
            rule.waitForIdle()
        }
        rule.runOnUiThread { calls.answerFirst() }
        rule.waitForIdle()
        calls.hold = false
        answer()
        rule.onNodeWithContentDescription("Move Task 18").assertIsEnabled()
    }

    /** The stub still answers the load with the task as it was, as the service does when it read the task before the move. */
    @Test fun aLoadThatIsOvertakenByAMoveDoesNotBringTheOldStatusBack() {
        moveWhileThePlanLoads(
            leave = { rule.onNodeWithText("Child 1").performScrollTo().performClick(); rule.waitForIdle() },
            back = ::leavePlan,
        )
        rule.onNode(hasContentDescription("Done\n", substring = true), useUnmergedTree = true).assertExists()
    }

    @Test fun theFirstLoadThatIsOvertakenByAMoveIsMadeAgain() {
        moveWhileThePlanLoads(leave = ::leavePlan, back = ::openPlan)
        assertEquals("first, again, and once more", 3, service.requests.count { it.url == "$base/api/plans/p1" })
    }

    private fun rotate() {
        rule.activityRule.scenario.recreate()
        rule.activityRule.scenario.onActivity { it.setContent { PpmTheme { PpmApp(graph) } } }
        rule.waitForIdle()
    }

    /** Two answers about one task could come in either order, and one of them would be false. */
    @Test fun aTaskIsNotMovedAgainWhileItsMoveRuns() {
        moveHeld(20)
        rule.onNodeWithContentDescription("Move Task 20").assertIsNotEnabled()
            .assert(hasStateDescription("Moving the task")).assert(hasText("Moving the task"))
        rule.onNodeWithContentDescription("Move Task 19").assertIsEnabled()
        answer()
        rule.onNodeWithContentDescription("Move Task 20").assertIsEnabled()
        refusal(20).assertIsDisplayed()
    }

    /** No frame is drawn while the app is in the background, so nothing has been said when the activity is made again. */
    @Test fun aRefusalThatWasNeverDrawnOutlivesTheActivity() {
        moveHeld(20)
        rule.mainClock.autoAdvance = false
        rule.runOnUiThread { calls.answer() }
        rule.activityRule.scenario.recreate()
        rule.activityRule.scenario.onActivity { it.setContent { PpmTheme { PpmApp(graph) } } }
        rule.mainClock.autoAdvance = true
        rule.waitForIdle()
        refusal(20).assertIsDisplayed()
    }

    /** The child plan was refused a move as well. */
    @Test fun aRefusalIsBroughtIntoViewOnTheWayBackFromAChildPlan() {
        moveHeld(20)
        rule.onNodeWithText("Child 1").performScrollTo().performClick()
        rule.waitForIdle()
        answer()
        openDialog(21)
        confirm()
        refusal(21).assertIsDisplayed()
        leavePlan()
        refusal(20).assertIsDisplayed()
    }

    /** On the way back the plan is shown as it was, and loaded again. */
    @Test fun aLoadThatFailsAfterwardsDoesNotPushTheRefusalOutOfView() {
        moveHeld(20)
        rule.onNodeWithText("Child 1").performScrollTo().performClick()
        rule.waitForIdle()
        answer()
        service.on("GET", "$base/api/plans/p1", 503, "{}")
        calls.hold = true
        leavePlan()
        calls.hold = false
        refusal(20).assertIsDisplayed()
        answer()
        rule.onNodeWithText("Try again").assertExists()
        refusal(20).assertIsDisplayed()
    }
}
