// A text field inside Lily's Field: Field gives the label, description, error and the spoken name; Material 3 draws the
// control (MA-4).
package io.github.projectportfoliomanagement.mobile.app.ui

import android.text.InputType
import android.view.inputmethod.EditorInfo
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentDataType
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.InterceptPlatformTextInput
import androidx.compose.ui.platform.PlatformTextInputMethodRequest
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDataType
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.github.lilydesignsystem.compose.ErrorSummary
import io.github.lilydesignsystem.compose.Field
import io.github.lilydesignsystem.compose.Problem
import io.github.projectportfoliomanagement.mobile.app.R

/** Keep Lily's heading and focus on arrival. Its problem links set a minimum height only, so use
 * the app's buttons for the links to keep even short messages at least 48 dp wide (AU-63).
 * Non-field [notes] stay inside the same traversal group directly below the field links. */
@Composable
internal fun FormErrorSummary(problems: List<Problem>, notes: List<String> = emptyList()) {
    Column(Modifier.semantics { isTraversalGroup = true }, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        ErrorSummary(title = stringResource(R.string.there_is_a_problem), problems = emptyList())
        problems.forEach { UnderlinedButton(it.message, onClick = it.onClick) }
        notes.forEach { Text(it) }
    }
}

/**
 * MA-8.8: asks the keyboard, for every field in [content], not to learn from what is typed and not to suggest from it. Compose
 * has no option for either, so the request is changed on its way to the platform. A keyboard may ignore it.
 */
@OptIn(ExperimentalComposeUiApi::class)
@Composable
private fun WithoutKeyboardLearning(content: @Composable () -> Unit) {
    InterceptPlatformTextInput(
        interceptor = { request, next ->
            next.startInputMethod(
                PlatformTextInputMethodRequest { info ->
                    request.createInputConnection(info).also {
                        info.imeOptions = info.imeOptions or EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING
                        info.inputType = info.inputType or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
                    }
                },
            )
        },
        content = content,
    )
}

@Composable
fun TextFieldRow(
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    description: String? = null,
    error: String? = null,
    required: Boolean = false,
    focusRequester: FocusRequester? = null,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    /** Shown and focusable, so it can be read, but not editable (MA-8.3: a value a management service supplies). */
    locked: Boolean = false,
) {
    Field(
        label = label,
        description = description,
        error = error,
        required = required,
        requiredLabel = if (required) stringResource(R.string.required) else null,
        modifier = modifier.fillMaxWidth(),
    ) { fieldModifier ->
        WithoutKeyboardLearning {
            OutlinedTextField(
                value = value,
                onValueChange = onValueChange,
                readOnly = locked,
                isError = error != null,
                // MA-8.8: no auto-correct, and nothing for an autofill service to save or fill, on record and server fields.
                keyboardOptions = keyboardOptions.copy(autoCorrectEnabled = false),
                keyboardActions = keyboardActions,
                modifier = fieldModifier
                    .fillMaxWidth()
                    .semantics { contentDataType = ContentDataType.None }
                    .let { if (focusRequester != null) it.focusRequester(focusRequester) else it },
            )
        }
    }
}
