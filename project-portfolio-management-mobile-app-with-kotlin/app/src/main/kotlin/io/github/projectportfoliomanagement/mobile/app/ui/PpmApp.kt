// The app's screens and how one leads to another (MA-1). Which screen shows first follows the state: no settings, the server
// screen; not signed in, the sign-in screen; otherwise the plans, with a stack the system back gesture pops.
package io.github.projectportfoliomanagement.mobile.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.ViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.LocalViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.viewModel
import io.github.projectportfoliomanagement.mobile.app.AppGraph
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

sealed interface Screen {
    data object Plans : Screen
    data class Plan(val pid: String) : Screen

    /** One opening of the form. It has its own model, so it starts empty; [Navigator] clears it when the form is left. */
    class NewPlan : Screen, ViewModelStoreOwner {
        override val viewModelStore = ViewModelStore()
    }
}

class Navigator {
    private val screens = mutableStateListOf<Screen>(Screen.Plans)
    val top: Screen get() = screens.last()
    val canPop: Boolean get() = screens.size > 1
    fun push(screen: Screen) { screens.add(screen) }
    fun pop() { if (canPop) leave(screens.removeAt(screens.lastIndex)) }
    fun replaceTop(screen: Screen) { leave(screens.set(screens.lastIndex, screen)) }
    fun clear() = screens.forEach(::leave)

    /** Leaving the form cancels the wait for a save: a late answer opens nothing. */
    private fun leave(screen: Screen) { if (screen is Screen.NewPlan) screen.viewModelStore.clear() }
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
                when (val screen = nav.top) {
                    Screen.Plans -> PlansScreen(
                        graph,
                        onOpen = { nav.push(Screen.Plan(it)) },
                        onNew = { nav.push(Screen.NewPlan()) },
                        onSignOut = {
                            appScope.launch {
                                val url = withContext(graph.io) { graph.signOut() }
                                url?.let(graph.browser::open)
                            }
                        },
                    )
                    is Screen.Plan -> PlanScreen(graph, screen.pid, onBack = nav::pop, onOpen = { nav.push(Screen.Plan(it)) })
                    is Screen.NewPlan -> CompositionLocalProvider(LocalViewModelStoreOwner provides screen) {
                        NewPlanScreen(graph, onBack = nav::pop, onCreated = { nav.replaceTop(Screen.Plan(it)) })
                    }
                }
            }
        }
    }
}
