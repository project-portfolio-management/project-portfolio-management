// MA-1.1: the service's base URL and the sign-in settings, with a check of the address (GET /_health/ready).
package io.github.projectportfoliomanagement.mobile.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.compose.viewModel
import io.github.lilydesignsystem.compose.AlertKind
import io.github.lilydesignsystem.compose.ErrorSummary
import io.github.lilydesignsystem.compose.InsetText
import io.github.lilydesignsystem.compose.LilyAlert
import io.github.lilydesignsystem.compose.Politeness
import io.github.lilydesignsystem.compose.Problem
import io.github.projectportfoliomanagement.mobile.api.Addresses
import io.github.projectportfoliomanagement.mobile.api.ApiClient
import io.github.projectportfoliomanagement.mobile.api.ApiError
import io.github.projectportfoliomanagement.mobile.api.ApiResult
import io.github.projectportfoliomanagement.mobile.app.AppGraph
import io.github.projectportfoliomanagement.mobile.app.R
import io.github.projectportfoliomanagement.mobile.app.ServerSettings
import io.github.projectportfoliomanagement.mobile.app.problems
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class ServerViewModel(private val graph: AppGraph) : ViewModel() {
    /** MA-8.3: the values a management service supplies. They are shown, and cannot be edited here. */
    val managed = graph.managed
    private val initial = managed.fill(graph.settings ?: ServerSettings(""))
    private var typedUrl by mutableStateOf(initial.serviceUrl)

    /** The address as typed. An edit drops the last check's answer: it was for another address (MA-1.1). */
    var serviceUrl: String
        get() = typedUrl
        set(value) {
            if (value == typedUrl || managed.locks("url")) return
            typedUrl = value
            checks++
            check = CheckState.None
        }

    /** Counts checks and edits, so an answer is kept only when nothing has happened since it was asked for. */
    private var checks = 0
    var issuer by mutableStateOf(initial.issuer)
    var clientId by mutableStateOf(initial.clientId)
    var redirectUri by mutableStateOf(initial.redirectUri)

    /** Field key ("url", "issuer", "client", "redirect") to the string resource of its problem. */
    var problems by mutableStateOf<List<Pair<String, Int>>>(emptyList())
        private set

    /** Counts refusals, so the same one twice is said and brought into view twice. */
    var refusals by mutableIntStateOf(0)
        private set
    var check by mutableStateOf<CheckState>(CheckState.None)
        private set

    sealed interface CheckState {
        data object None : CheckState
        data object Checking : CheckState
        data object Ready : CheckState
        data object NotTheService : CheckState
        data class Failed(val error: ApiError) : CheckState
    }

    init {
        // A supplied value the app refused says why at once: the person cannot change it, so waiting for Save would
        // leave a locked field and no reason (MA-8.3).
        if (!managed.isEmpty) problems = entered().problems().filter { managed.locks(it.first) }
    }

    /** What would be saved: the fields as typed, with the managed values over them whatever was typed. */
    private fun entered(): ServerSettings = managed.fill(ServerSettings(serviceUrl, issuer, clientId, redirectUri))

    fun checkAddress() {
        val url = serviceUrl
        if (!Addresses.isAllowed(url)) {
            problems = listOf("url" to R.string.server_error_url)
            refusals++
            return
        }
        if (check == CheckState.Checking) return
        check = CheckState.Checking
        val mine = ++checks
        viewModelScope.launch {
            val result = withContext(graph.io) { ApiClient(url, graph.transport).checkReady() }
            if (mine != checks) return@launch
            check = when (result) {
                is ApiResult.Ok -> if (result.value) CheckState.Ready else CheckState.NotTheService
                is ApiResult.Failed -> CheckState.Failed(result.error)
            }
        }
    }

    fun save(): Boolean {
        val entered = entered()
        problems = entered.problems()
        if (problems.isNotEmpty()) {
            refusals++
            return false
        }
        graph.saveSettings(
            ServerSettings(
                Addresses.normalise(entered.serviceUrl), entered.issuer.trim(), entered.clientId.trim(), entered.redirectUri.trim(),
            ),
        )
        return true
    }
}

@Composable
fun ServerScreen(graph: AppGraph, onBack: (() -> Unit)?, onSaved: () -> Unit) {
    val vm = viewModel(key = "server") { ServerViewModel(graph) }
    val focus = remember { mapOf("url" to FocusRequester(), "issuer" to FocusRequester(), "client" to FocusRequester(), "redirect" to FocusRequester()) }
    fun errorFor(key: String): Int? = vm.problems.firstOrNull { it.first == key }?.second
    val managedNote = stringResource(R.string.server_managed)
    // A managed field says so in place of its hint, and cannot be edited.
    fun hint(key: String, hint: String?): String? = if (vm.managed.locks(key)) managedNote else hint
    Scaffold(topBar = { AppBar(stringResource(R.string.server_title), onBack) }) { padding ->
        Column(
            Modifier.fillMaxSize().padding(padding).verticalScroll(rememberScrollState()).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            if (vm.problems.isNotEmpty()) {
                // Takes focus when it appears, so each refusal is a new one.
                key(vm.refusals) {
                    ErrorSummary(
                        title = stringResource(R.string.there_is_a_problem),
                        problems = vm.problems.map { (key, res) -> Problem(stringResource(res)) { focus[key]?.requestFocus() } },
                    )
                }
            }
            InsetText { Text(stringResource(R.string.server_intro)) }
            TextFieldRow(
                label = stringResource(R.string.server_url),
                description = hint("url", stringResource(R.string.server_url_hint)),
                locked = vm.managed.locks("url"),
                value = vm.serviceUrl,
                onValueChange = { vm.serviceUrl = it },
                error = errorFor("url")?.let { stringResource(it) },
                required = true,
                focusRequester = focus["url"],
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            )
            OutlinedButton(
                onClick = vm::checkAddress,
                enabled = vm.check != ServerViewModel.CheckState.Checking,
                modifier = TapTarget,
            ) { Text(stringResource(R.string.server_check)) }
            when (val check = vm.check) {
                ServerViewModel.CheckState.None -> Unit
                ServerViewModel.CheckState.Checking -> Text(stringResource(R.string.loading))
                ServerViewModel.CheckState.Ready -> LilyAlert(
                    message = stringResource(R.string.server_ready),
                    kind = AlertKind.Success,
                    politeness = Politeness.Polite,
                )
                ServerViewModel.CheckState.NotTheService -> LilyAlert(
                    message = stringResource(R.string.server_not_the_service),
                    kind = AlertKind.Error,
                )
                is ServerViewModel.CheckState.Failed -> ErrorAlert(check.error)
            }
            TextFieldRow(
                label = stringResource(R.string.server_issuer),
                description = hint("issuer", stringResource(R.string.server_issuer_hint)),
                locked = vm.managed.locks("issuer"),
                value = vm.issuer,
                onValueChange = { vm.issuer = it },
                error = errorFor("issuer")?.let { stringResource(it) },
                focusRequester = focus["issuer"],
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            )
            TextFieldRow(
                label = stringResource(R.string.server_client_id),
                description = hint("client", null),
                locked = vm.managed.locks("client"),
                value = vm.clientId,
                onValueChange = { vm.clientId = it },
                error = errorFor("client")?.let { stringResource(it) },
                focusRequester = focus["client"],
            )
            TextFieldRow(
                label = stringResource(R.string.server_redirect),
                description = hint("redirect", stringResource(R.string.server_redirect_hint)),
                locked = vm.managed.locks("redirect"),
                value = vm.redirectUri,
                onValueChange = { vm.redirectUri = it },
                error = errorFor("redirect")?.let { stringResource(it) },
                focusRequester = focus["redirect"],
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            )
            Button(onClick = { if (vm.save()) onSaved() }, modifier = TapTarget) { Text(stringResource(R.string.server_save)) }
        }
    }
}
