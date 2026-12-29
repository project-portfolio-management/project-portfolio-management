// The app's screens and how one leads to another (MA-1). Which screen shows first follows the state: no settings, the server
// screen; not signed in, the sign-in screen; otherwise the plans, with a stack the system back gesture pops.
package io.github.projectportfoliomanagement.mobile.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.VerticalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.ViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.LocalViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.viewModel
import io.github.projectportfoliomanagement.mobile.app.AppGraph
import io.github.projectportfoliomanagement.mobile.app.R
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** MA-8.1 / MD-1: width at or above which the plans list and detail pane sit side by side. */
const val TABLET_WIDTH_DP = 600

sealed interface Screen {
    data object Plans : Screen
    /** A screen with a model of its own for each opening. [Navigator] clears it when the screen is left. */
    sealed class Opening : Screen, ViewModelStoreOwner {
        override val viewModelStore = ViewModelStore()
    }

    /** The plan and its tasks are held while the screen is shown, or is under another that goes back to it (MA-8.8). */
    class Plan(val pid: String) : Opening()

    /** The form starts empty each time. */
    class NewPlan : Opening()
}

class Navigator {
    private val screens = mutableStateListOf<Screen>(Screen.Plans)
    val top: Screen get() = screens.last()
    val canPop: Boolean get() = screens.size > 1
    fun push(screen: Screen) { screens.add(screen) }
    fun pop() { if (canPop) leave(screens.removeAt(screens.lastIndex)) }
    fun replaceTop(screen: Screen) { leave(screens.set(screens.lastIndex, screen)) }
    /** Replaces any open detail stack when choosing a plan or starting a new plan from the tablet list pane. */
    fun openFromList(screen: Screen.Opening) {
        while (screens.size > 1) leave(screens.removeAt(screens.lastIndex))
        screens.add(screen)
    }
    fun clear() = screens.forEach(::leave)

    /** Leaving the form cancels the wait for a save: a late answer opens nothing. A move goes on ([MovesViewModel]). */
    private fun leave(screen: Screen) { if (screen is Screen.Opening) screen.viewModelStore.clear() }
}

/** Where the person is in one session, and what the session's screens hold. */
class Place : ViewModelStoreOwner {
    val nav = Navigator()
    override val viewModelStore = ViewModelStore()

    fun clear() {
        nav.clear()
        viewModelStore.clear()
    }
}

/**
 * Keeps the [Place] while the activity is made again, as a rotation does (AU-149). In memory only (MA-8.8): it is one of the
 * activity's view models, takes no `SavedStateHandle`, and is gone with the activity or the process.
 */
class KeptPlace : ViewModel() {
    private var generation: Long? = null
    private var place = Place()

    /** The place in this session. A sign-out, a 401 or another server begins another, and drops the record text of the last. */
    fun of(generation: Long): Place {
        if (this.generation != null && this.generation != generation) {
            place.clear()
            place = Place()
        }
        this.generation = generation
        return place
    }

    override fun onCleared() = place.clear()
}

@Composable
fun PpmApp(graph: AppGraph) {
    val kept = viewModel { KeptPlace() }
    // Asked for on every screen, the sign-in screen too, so what an ended session held is dropped at once (MA-8.8).
    val place = remember(kept, graph.sessionGeneration) { kept.of(graph.sessionGeneration) }
    val nav = place.nav
    val appScope = rememberCoroutineScope()
    var editingServer by rememberSaveable { mutableStateOf(false) }
    val settings = graph.settings
    when {
        settings == null || editingServer -> {
            BackHandler(enabled = settings != null) { editingServer = false }
            ServerScreen(graph, onBack = if (settings != null) ({ editingServer = false }) else null, onSaved = { editingServer = false })
        }
        !graph.signedIn && !graph.withoutSignIn -> SignInScreen(graph, onChangeServer = { editingServer = true })
        else -> {
            CompositionLocalProvider(LocalViewModelStoreOwner provides place) {
                BackHandler(enabled = nav.canPop) { nav.pop() }
                val moves = viewModel(key = "moves") { MovesViewModel(graph) }
                val signOut: () -> Unit = {
                    appScope.launch {
                        val url = withContext(graph.io) { graph.signOut() }
                        url?.let(graph.browser::open)
                    }
                }
                BoxWithConstraints(Modifier.fillMaxSize()) {
                    if (maxWidth >= TABLET_WIDTH_DP.dp) {
                        // MD-1 / MA-8.1: tablet and wide multi-window side-by-side list + detail layout.
                        // Both panes share `place` / `nav`, so resizing preserves selection and typed text.
                        Row(Modifier.fillMaxSize()) {
                            Box(Modifier.weight(0.38f).fillMaxHeight()) {
                                PlansScreen(
                                    graph,
                                    onOpen = { nav.openFromList(Screen.Plan(it)) },
                                    onNew = { nav.openFromList(Screen.NewPlan()) },
                                    onSignOut = signOut,
                                )
                            }
                            VerticalDivider()
                            Box(Modifier.weight(0.62f).fillMaxHeight()) {
                                when (val screen = nav.top) {
                                    Screen.Plans -> Box(
                                        Modifier.fillMaxSize().padding(24.dp),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        Text(
                                            stringResource(R.string.plans_select_prompt),
                                            style = MaterialTheme.typography.bodyLarge,
                                        )
                                    }
                                    is Screen.Plan -> key(screen) {
                                        CompositionLocalProvider(LocalViewModelStoreOwner provides screen) {
                                            PlanScreen(graph, moves, screen.pid, onBack = nav::pop, onOpen = { nav.push(Screen.Plan(it)) })
                                        }
                                    }
                                    is Screen.NewPlan -> key(screen) {
                                        CompositionLocalProvider(LocalViewModelStoreOwner provides screen) {
                                            NewPlanScreen(graph, onBack = nav::pop, onCreated = { nav.replaceTop(Screen.Plan(it)) })
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        when (val screen = nav.top) {
                            Screen.Plans -> PlansScreen(
                                graph,
                                onOpen = { nav.push(Screen.Plan(it)) },
                                onNew = { nav.push(Screen.NewPlan()) },
                                onSignOut = signOut,
                            )
                            is Screen.Plan -> key(screen) {
                                CompositionLocalProvider(LocalViewModelStoreOwner provides screen) {
                                    PlanScreen(graph, moves, screen.pid, onBack = nav::pop, onOpen = { nav.push(Screen.Plan(it)) })
                                }
                            }
                            is Screen.NewPlan -> key(screen) {
                                CompositionLocalProvider(LocalViewModelStoreOwner provides screen) {
                                    NewPlanScreen(graph, onBack = nav::pop, onCreated = { nav.replaceTop(Screen.Plan(it)) })
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
