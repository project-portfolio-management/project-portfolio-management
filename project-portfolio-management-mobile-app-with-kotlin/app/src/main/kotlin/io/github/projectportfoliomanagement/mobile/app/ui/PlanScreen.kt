// MA-1.4 and MA-1.5: one plan's fields, its child plans and its tasks, and moving a task to another status. A failed move
// leaves the task in the status it had (MA-3).
package io.github.projectportfoliomanagement.mobile.app.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.compose.viewModel
import io.github.lilydesignsystem.compose.AlertKind
import io.github.lilydesignsystem.compose.InsetText
import io.github.lilydesignsystem.compose.LilyAlert
import io.github.lilydesignsystem.compose.Politeness
import io.github.lilydesignsystem.compose.RecordList
import io.github.lilydesignsystem.compose.RecordListItem
import io.github.lilydesignsystem.compose.SummaryList
import io.github.lilydesignsystem.compose.SummaryListItem
import io.github.lilydesignsystem.compose.Tag
import io.github.lilydesignsystem.core.RecordListStatus
import io.github.projectportfoliomanagement.mobile.api.ApiError
import io.github.projectportfoliomanagement.mobile.api.ApiResult
import io.github.projectportfoliomanagement.mobile.api.Plan
import io.github.projectportfoliomanagement.mobile.api.PlanPage
import io.github.projectportfoliomanagement.mobile.api.Task
import io.github.projectportfoliomanagement.mobile.api.TaskPage
import io.github.projectportfoliomanagement.mobile.api.TaskStatuses
import io.github.projectportfoliomanagement.mobile.app.AppGraph
import io.github.projectportfoliomanagement.mobile.app.R
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** What one opening of a plan shows. It goes when the plan is left; [MovesViewModel] has the moves, which do not. */
class PlanViewModel(private val graph: AppGraph, private val pid: String, moves: MovesViewModel) : ViewModel() {
    var plan by mutableStateOf<Plan?>(null)
        private set
    var error by mutableStateOf<ApiError?>(null)
        private set
    var children by mutableStateOf<PlanPage?>(null)
        private set
    var childrenError by mutableStateOf<ApiError?>(null)
        private set
    var tasks by mutableStateOf<TaskPage?>(null)
        private set
    var tasksError by mutableStateOf<ApiError?>(null)
        private set

    private var loadJob: Job? = null
    private var loadSeq = 0L

    private fun <T> unauthorised(result: ApiResult<T>, since: Long): Boolean =
        (result is ApiResult.Failed && result.error == ApiError.Unauthorized).also { if (it) graph.sessionExpired(since) }

    fun load() {
        loadJob?.cancel()
        val seq = ++loadSeq
        loadJob = viewModelScope.launch {
            val since = graph.sessionGeneration
            val api = graph.api()
            val planResult = withContext(graph.io) { api.getPlan(pid) }
            if (seq != loadSeq || unauthorised(planResult, since)) return@launch
            when (planResult) {
                is ApiResult.Ok -> { plan = planResult.value; error = null }
                is ApiResult.Failed -> { error = planResult.error; return@launch }
            }
            val childResult = withContext(graph.io) { api.childPlans(pid) }
            if (seq != loadSeq || unauthorised(childResult, since)) return@launch
            when (childResult) {
                is ApiResult.Ok -> { children = childResult.value; childrenError = null }
                is ApiResult.Failed -> childrenError = childResult.error
            }
            val taskResult = withContext(graph.io) { api.tasks(pid) }
            if (seq != loadSeq || unauthorised(taskResult, since)) return@launch
            when (taskResult) {
                is ApiResult.Ok -> { tasks = taskResult.value; tasksError = null }
                is ApiResult.Failed -> {
                    if (taskResult.error == ApiError.TasksDisabled) tasks = null
                    tasksError = taskResult.error
                }
            }
        }
    }

    init {
        viewModelScope.launch { moves.answers.collect { (plan, task) -> if (plan == pid) show(task) } }
    }

    /** Shows a task as the service answered its move. A load that began earlier may hold the status before it, so it is given up. */
    private fun show(moved: Task) {
        val page = tasks ?: return load()
        loadSeq++
        loadJob?.cancel()
        tasks = page.copy(tasks = page.tasks.map { if (it.pid == moved.pid) moved else it })
    }
}

@Composable
fun PlanScreen(graph: AppGraph, moves: MovesViewModel, pid: String, onBack: () -> Unit, onOpen: (String) -> Unit) {
    val vm = viewModel(key = "plan") { PlanViewModel(graph, pid, moves) }
    LaunchedEffect(vm) { vm.load() }
    // A reload can disable tasks while the move dialog is open.
    val tasksDisabled = vm.tasksError == ApiError.TasksDisabled
    var moving by remember(vm, tasksDisabled) { mutableStateOf<Task?>(null) }
    DisposableEffect(vm) { onDispose { moves.leave(pid) } }
    Scaffold(topBar = { AppBar(stringResource(R.string.plan_title), onBack) }) { padding ->
        Column(
            Modifier.fillMaxSize().padding(padding).verticalScroll(rememberScrollState()).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            vm.error?.let { ErrorAlert(it, onRetry = vm::load) }
            val plan = vm.plan
            if (plan == null) {
                // The plan that cannot be loaded says them too: what stops the load may be what stopped the move.
                if (vm.error == null) Text(stringResource(R.string.loading)) else if (moving == null) Refusals(moves, pid, vm)
                return@Column
            }
            Text(plan.name, style = MaterialTheme.typography.headlineSmall, modifier = Modifier.semantics { heading() })
            PlanDetails(plan)

            SectionHeading(stringResource(R.string.plan_children))
            vm.childrenError?.let { ErrorAlert(it, onRetry = vm::load) }
            vm.children?.let { page ->
                val children = page.plans
                RecordList(
                    status = if (children.isEmpty()) RecordListStatus.NoneKnown else RecordListStatus.Known,
                    statusLabel = stringResource(if (children.isEmpty()) R.string.plan_no_children else R.string.plan_children),
                    label = stringResource(R.string.plan_children),
                    coverageLabel = if (page.more) stringResource(R.string.plan_children_cut, children.size) else null,
                ) {
                    val open = stringResource(R.string.plans_open)
                    children.forEach { child ->
                        ListItem(
                            headlineContent = { Text(child.name) },
                            modifier = Modifier.fillMaxWidth().clickable(onClickLabel = open) { onOpen(child.pid) },
                        )
                    }
                }
            }

            SectionHeading(stringResource(R.string.plan_tasks))
            moves.movedIn(pid)?.let { moved ->
                LilyAlert(
                    message = stringResource(R.string.moved, moved.title, taskStatusText(moved.to)),
                    kind = AlertKind.Success,
                    politeness = Politeness.Polite,
                )
            }
            if (moving == null) Refusals(moves, pid, vm)
            vm.tasksError?.let {
                if (tasksDisabled) {
                    InsetText { Text(stringResource(R.string.plan_tasks_disabled)) }
                } else {
                    ErrorAlert(it, onRetry = vm::load)
                }
            }
            vm.tasks?.let { page ->
                val tasks = page.tasks
                RecordList(
                    status = if (tasks.isEmpty()) RecordListStatus.NoneKnown else RecordListStatus.Known,
                    statusLabel = stringResource(if (tasks.isEmpty()) R.string.plan_no_tasks else R.string.plan_tasks),
                    label = stringResource(R.string.plan_tasks),
                    coverageLabel = if (page.truncated) stringResource(R.string.plan_tasks_cut, tasks.size) else null,
                ) {
                    tasks.forEach { task ->
                        TaskRow(task, movable = !moves.runs(pid, task.pid)) {
                            moves.forgetSaid(pid)
                            moving = task
                        }
                    }
                }
            }
        }
    }
    moving?.let { task ->
        val choices = (TaskStatuses.all + task.status).distinct()
        ChoiceDialog(
            title = stringResource(R.string.move_title),
            choices = choices,
            initial = task.status,
            label = { taskStatusText(it) },
            confirmLabel = stringResource(R.string.move_confirm),
            onConfirm = { to ->
                moving = null
                if (vm.tasksError != ApiError.TasksDisabled) moves.move(pid, task, to)
            },
            onDismiss = { moving = null },
        )
    }
}

/** MA-3: why tasks were not moved. Not to be drawn under a dialog, which would cover it: it is said when that closes. */
@Composable
private fun Refusals(moves: MovesViewModel, pid: String, vm: PlanViewModel) {
    val refusals = moves.refusalsIn(pid)
    if (refusals.isEmpty()) return
    // Above the tasks, so a refused move of a task far down the list is said off the screen.
    val inView = remember { BringIntoViewRequester() }
    // Again when what is drawn above it comes, and pushes it down.
    LaunchedEffect(refusals.last().attempt, vm.error, vm.children, vm.childrenError) {
        // On a screen that has just been opened nothing has its place before the first frame. There is no frame
        // while the app is in the background, so what comes then is not taken for said.
        withFrameNanos { }
        moves.drew(refusals)
        inView.bringIntoView()
    }
    Column(Modifier.bringIntoViewRequester(inView), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        refusals.forEach { refusal ->
            key(refusal.task) {
                ErrorAlert(
                    refusal.error,
                    extra = stringResource(R.string.move_failed, refusal.title, taskStatusText(refusal.status)),
                )
            }
        }
    }
}

@Composable
private fun SectionHeading(text: String) {
    Text(text, style = MaterialTheme.typography.titleLarge, modifier = Modifier.semantics { heading() })
}

@Composable
private fun PlanDetails(plan: Plan) {
    val notSet = stringResource(R.string.not_set)
    SummaryList(label = stringResource(R.string.plan_details)) {
        SummaryListItem(term = stringResource(R.string.plan_kind)) { Text(plan.kind?.let { planKindText(it) } ?: notSet) }
        SummaryListItem(term = stringResource(R.string.plan_status)) {
            val status = plan.status
            if (status == null) Text(notSet) else Tag(text = planStatusText(status), label = stringResource(R.string.plan_status))
        }
        SummaryListItem(term = stringResource(R.string.plan_code)) { Text(plan.code ?: notSet) }
        SummaryListItem(term = stringResource(R.string.plan_start_date)) { Text(plan.startDate?.takeIf { it.isNotEmpty() }?.let(::localDate) ?: notSet) }
        SummaryListItem(term = stringResource(R.string.plan_target_date)) { Text(plan.targetDate?.takeIf { it.isNotEmpty() }?.let(::localDate) ?: notSet) }
        SummaryListItem(term = stringResource(R.string.plan_organisation)) { Text(plan.ownerOrgName ?: notSet) }
    }
}

@Composable
private fun TaskRow(task: Task, movable: Boolean, onMove: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        RecordListItem {
            Text(task.title, style = MaterialTheme.typography.titleMedium)
            // Status is a word, never a colour alone (MA-4).
            Tag(text = taskStatusText(task.status), label = stringResource(R.string.task_status))
            task.dueDate?.let { Text(stringResource(R.string.task_due, localDate(it))) }
            task.points?.let { Text(pluralStringResource(R.plurals.task_points, it, it)) }
            task.blockedDays?.let { Text(pluralStringResource(R.plurals.task_blocked_days, it, it)) }
        }
        val label = stringResource(R.string.task_move_label, task.title)
        val state = if (movable) null else stringResource(R.string.task_moving)
        OutlinedButton(
            onClick = onMove, enabled = movable,
            modifier = TapTarget.semantics {
                contentDescription = label
                state?.let { stateDescription = it }
            },
        ) {
            Text(state ?: stringResource(R.string.task_move))
        }
    }
}
