// MA-1.2 and MA-2: sign in with the authorization-code flow and PKCE in a Custom Tab; "Continue without signing in" only for
// a development address.
package io.github.projectportfoliomanagement.mobile.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.compose.viewModel
import io.github.lilydesignsystem.compose.AlertKind
import io.github.lilydesignsystem.compose.InsetText
import io.github.lilydesignsystem.compose.LilyAlert
import io.github.lilydesignsystem.compose.Politeness
import io.github.projectportfoliomanagement.mobile.app.AppGraph
import io.github.projectportfoliomanagement.mobile.app.R
import io.github.projectportfoliomanagement.mobile.auth.AuthFailure
import io.github.projectportfoliomanagement.mobile.auth.AuthResult
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.IOException

class SignInViewModel(private val graph: AppGraph) : ViewModel() {
    sealed interface State {
        data object Idle : State
        data object Waiting : State
        /** [count] makes the same failure twice two states, so the second is said and brought into view too. */
        data class Failed(val failure: AuthFailure?, val count: Int) : State
    }

    var state by mutableStateOf<State>(State.Idle)
        private set

    private var attempt = 0L

    /** Not [attempt]: a failure that is only shown must not cancel a sign-in still under way. */
    private var failures = 0

    private fun failed(failure: AuthFailure?) = State.Failed(failure, ++failures)

    fun onSessionChanged() {
        attempt++
        state = State.Idle
    }

    fun signIn() {
        val oidc = graph.oidc() ?: return
        val gen = graph.sessionGeneration
        val seq = ++attempt
        state = State.Waiting
        viewModelScope.launch {
            val begun = withContext(graph.io) { oidc.begin() }
            if (graph.sessionGeneration != gen || attempt != seq) return@launch
            when (begun) {
                is AuthResult.Failed -> state = failed(begun.failure)
                is AuthResult.Ok -> {
                    graph.pending = begun.value
                    // A stray redirect may have said "interrupted" meanwhile; this sign-in goes on.
                    state = State.Waiting
                    graph.browser.open(begun.value.url)
                }
            }
        }
    }

    /**
     * Completes the sign-in the redirect answers. With no sign-in under way, a redirect that carries a `code` or an `error`
     * answers one this process no longer holds, as after the system ended it (AU-276). The end-session return carries neither.
     */
    fun complete(redirect: String) {
        val pending = graph.pending ?: run {
            if (state == State.Waiting || (state == State.Idle && answersASignIn(redirect))) state = failed(null)
            return
        }
        val oidc = graph.oidc() ?: return
        val gen = graph.sessionGeneration
        val seq = ++attempt
        graph.pending = null
        viewModelScope.launch {
            val done = withContext(graph.io) { oidc.complete(pending, redirect) }
            if (graph.sessionGeneration != gen || attempt != seq) return@launch
            when (done) {
                is AuthResult.Failed -> state = failed(done.failure)
                is AuthResult.Ok -> {
                    state = State.Idle
                    try {
                        graph.signedIn(done.value)
                    } catch (_: IOException) {
                        state = failed(AuthFailure.NotKept)
                    }
                }
            }
        }
    }
}

private fun answersASignIn(redirect: String): Boolean =
    redirect.substringAfter('?', "").substringBefore('#').split('&').any { it.substringBefore('=') in setOf("code", "error") }

@Composable
fun authFailureText(failure: AuthFailure?): String = when (failure) {
    null -> stringResource(R.string.auth_interrupted)
    AuthFailure.Insecure -> stringResource(R.string.auth_insecure)
    is AuthFailure.IssuerMismatch -> stringResource(R.string.auth_issuer_mismatch, failure.found)
    AuthFailure.StateMismatch -> stringResource(R.string.auth_state_mismatch)
    is AuthFailure.Provider -> stringResource(R.string.auth_provider, failure.description ?: failure.error)
    AuthFailure.NoCode -> stringResource(R.string.auth_no_code)
    is AuthFailure.Unreachable -> stringResource(R.string.auth_unreachable)
    AuthFailure.NotKept -> stringResource(R.string.auth_not_kept)
}

@Composable
fun SignInScreen(graph: AppGraph, onChangeServer: () -> Unit) {
    val vm = viewModel(key = "sign-in") { SignInViewModel(graph) }
    LaunchedEffect(graph.sessionGeneration) {
        if (graph.sessionGeneration > 0L) vm.onSessionChanged()
    }
    val redirect = graph.redirect
    LaunchedEffect(redirect) {
        if (redirect != null) {
            graph.redirect = null
            vm.complete(redirect)
        }
    }
    val scroll = rememberScrollState()
    // A failure is said at the top, above the button that was pressed.
    LaunchedEffect(vm.state) { if (vm.state is SignInViewModel.State.Failed) scroll.animateScrollTo(0) }
    Scaffold(topBar = { AppBar(stringResource(R.string.sign_in_title)) }) { padding ->
        Column(
            Modifier.fillMaxSize().padding(padding).verticalScroll(scroll).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            if (graph.sessionEnded) {
                LilyAlert(message = stringResource(R.string.session_ended), kind = AlertKind.Warning)
            }
            if (graph.signedOut) {
                LilyAlert(message = stringResource(R.string.signed_out), kind = AlertKind.Info, politeness = Politeness.Polite)
            }
            when (val state = vm.state) {
                SignInViewModel.State.Idle -> Unit
                SignInViewModel.State.Waiting -> LilyAlert(
                    message = stringResource(R.string.sign_in_waiting),
                    kind = AlertKind.Info,
                    politeness = Politeness.Polite,
                )
                is SignInViewModel.State.Failed -> LilyAlert(
                    heading = stringResource(R.string.auth_failed_heading),
                    message = authFailureText(state.failure),
                    kind = AlertKind.Error,
                )
            }
            InsetText { Text(stringResource(R.string.sign_in_intro)) }
            if (graph.oidc() != null) {
                Button(onClick = vm::signIn, modifier = TapTarget) { Text(stringResource(R.string.sign_in)) }
            } else {
                Text(stringResource(R.string.sign_in_no_issuer))
            }
            if (graph.mayContinueWithoutSignIn) {
                Text(stringResource(R.string.sign_in_without_note))
                OutlinedButton(onClick = graph::continueWithoutSignIn, modifier = TapTarget) { Text(stringResource(R.string.sign_in_without)) }
            }
            TextButton(onClick = onChangeServer, modifier = TapTarget) { Text(stringResource(R.string.sign_in_change_server)) }
        }
    }
}
