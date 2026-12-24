// MA-1.5 and MA-3: the moves of a session's tasks. They outlive the plan's screen, which drops the plan when it is left (MA-8.8), so a
// move that is refused after that is still said, when the plan is next opened (AG-31).
package io.github.projectportfoliomanagement.mobile.app.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import io.github.projectportfoliomanagement.mobile.api.ApiError
import io.github.projectportfoliomanagement.mobile.api.ApiResult
import io.github.projectportfoliomanagement.mobile.api.Task
import io.github.projectportfoliomanagement.mobile.app.AppGraph
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** One for a session's [Place]. Of a task it holds only what is said. */
class MovesViewModel(private val graph: AppGraph) : ViewModel() {
    /** The last task of [plan] that was moved, and the status it has now. */
    data class Moved(val plan: String, val title: String, val to: String)

    /**
     * A task of [plan] that was not moved, with the status it kept, and why. [attempt] makes the same refusal twice two of them, so
     * the second is said and brought into view too.
     */
    data class Refusal(val plan: String, val task: String, val title: String, val status: String, val error: ApiError, val attempt: Int)

    private var moved by mutableStateOf<List<Moved>>(emptyList())
    private var refusals by mutableStateOf<List<Refusal>>(emptyList())
    private var running by mutableStateOf<Set<Pair<String, String>>>(emptySet())
    private val said = mutableSetOf<Int>()
    private var refused = 0

    private val movedTasks = MutableSharedFlow<Pair<String, Task>>()

    /** Each task that was moved, by its plan's pid, for the screens that show the plan. */
    val answers: SharedFlow<Pair<String, Task>> = movedTasks

    fun movedIn(plan: String): Moved? = moved.firstOrNull { it.plan == plan }

    /** The moves of [plan] that were refused, at most one for each task, until the plan has said them. */
    fun refusalsIn(plan: String): List<Refusal> = refusals.filter { it.plan == plan }

    /** Whether a move of [task] runs. It is not moved again until then, or two answers about it could come in either order. */
    fun runs(plan: String, task: String): Boolean = (plan to task) in running

    /** The plan has drawn these, with no dialog over them and the app in front. */
    fun drew(drawn: List<Refusal>) {
        said += drawn.map { it.attempt }
    }

    /** Forgets what [plan] has said, when the person goes on. A refusal that has not been drawn is still to be said. */
    fun forgetSaid(plan: String) {
        refusals = refusals.filter { it.plan != plan || it.attempt !in said }
    }

    /** When the plan is left: what it has said is not news when it is opened again. */
    fun leave(plan: String) {
        moved = moved.filter { it.plan != plan }
        forgetSaid(plan)
    }

    fun move(plan: String, task: Task, to: String) {
        if (runs(plan, task.pid)) return
        moved = moved.filter { it.plan != plan }
        refusals = refusals.filter { it.plan != plan || it.task != task.pid }
        running += plan to task.pid
        // Only what is said is kept while the move runs, and not the task.
        val (pid, title, status) = Triple(task.pid, task.title, task.status)
        viewModelScope.launch {
            val since = graph.sessionGeneration
            val api = graph.api()
            val result = withContext(graph.io) { api.moveTask(plan, pid, to) }
            running -= plan to pid
            when (result) {
                is ApiResult.Ok -> {
                    movedTasks.emit(plan to result.value)
                    moved = moved.filter { it.plan != plan } + Moved(plan, title, result.value.status)
                }
                // The task keeps the status it had: the list is not touched.
                is ApiResult.Failed ->
                    if (result.error == ApiError.Unauthorized) graph.sessionExpired(since)
                    else refusals += Refusal(plan, pid, title, status, result.error, ++refused)
            }
        }
    }
}
