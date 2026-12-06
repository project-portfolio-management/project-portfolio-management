// The app's screens and how one leads to another (MA-1). Which screen shows first follows the state: no settings, the server
// screen; not signed in, the sign-in screen; otherwise the plans, with a stack the system back gesture pops.
package io.github.projectportfoliomanagement.mobile.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.ViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.LocalViewModelStoreOwner
import io.github.projectportfoliomanagement.mobile.app.AppGraph
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

sealed interface Screen {
    data object Plans : Screen
    data class Plan(val pid: String) : Screen
    data object NewPlan : Screen
}

class Navigator {
    val stack = mutableStateListOf<Screen>(Screen.Plans)
    val top: Screen get() = stack.last()
    val canPop: Boolean get() = stack.size > 1
    fun push(screen: Screen) { stack.add(screen) }
    fun pop() { if (canPop) stack.removeAt(stack.lastIndex) }
    fun replaceTop(screen: Screen) { stack[stack.lastIndex] = screen }
}

/** View models that live only while [content] is on screen. */
@Composable
private fun OwnViewModels(content: @Composable () -> Unit) {
    val owner = remember {
        object : ViewModelStoreOwner {
            override val viewModelStore = ViewModelStore()
        }
    }
    DisposableEffect(owner) { onDispose { owner.viewModelStore.clear() } }
    CompositionLocalProvider(LocalViewModelStoreOwner provides owner, content = content)
}

@Composable
fun PpmApp(graph: AppGraph) {
    val nav = remember { Navigator() }
    val appScope = rememberCoroutineScope()
    var editingServer by rememberSaveable { mutableStateOf(false) }
    val settings = graph.settings
    LaunchedEffect(graph.sessionGeneration) {
        if (graph.sessionGeneration > 0L) {
            nav.stack.clear()
            nav.stack.add(Screen.Plans)
        }
    }
    when {
        settings == null || editingServer -> {
            BackHandler(enabled = settings != null) { editingServer = false }
            ServerScreen(graph, onBack = if (settings != null) ({ editingServer = false }) else null, onSaved = { editingServer = false })
        }
        !graph.signedIn && !graph.withoutSignIn -> SignInScreen(graph, onChangeServer = { editingServer = true })
        else -> {
            // Scope authenticated ViewModels to the session generation so sign-out, 401 or server changes evict record text (MA-8.8).
            val sessionStoreOwner = remember(graph.sessionGeneration) {
                object : ViewModelStoreOwner {
                    override val viewModelStore = ViewModelStore()
                }
            }
            DisposableEffect(sessionStoreOwner) {
                onDispose { sessionStoreOwner.viewModelStore.clear() }
            }
            CompositionLocalProvider(LocalViewModelStoreOwner provides sessionStoreOwner) {
                BackHandler(enabled = nav.canPop) { nav.pop() }
                when (val screen = nav.top) {
                    Screen.Plans -> PlansScreen(
                        graph,
                        onOpen = { nav.push(Screen.Plan(it)) },
                        onNew = { nav.push(Screen.NewPlan) },
                        onSignOut = {
                            appScope.launch {
                                val url = withContext(graph.io) { graph.signOut() }
                                url?.let(graph.browser::open)
                            }
                        },
                    )
                    is Screen.Plan -> PlanScreen(graph, screen.pid, onBack = nav::pop, onOpen = { nav.push(Screen.Plan(it)) })
                    // Each opening of the form has its own model, so it starts empty, and leaving it cancels the wait for a
                    // save: a late answer opens nothing.
                    Screen.NewPlan -> OwnViewModels {
                        NewPlanScreen(graph, onBack = nav::pop, onCreated = { nav.replaceTop(Screen.Plan(it)) })
                    }
                }
            }
        }
    }
}
