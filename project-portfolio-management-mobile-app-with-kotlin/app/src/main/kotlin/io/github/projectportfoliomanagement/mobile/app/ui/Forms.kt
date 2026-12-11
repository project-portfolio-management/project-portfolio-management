// A text field inside Lily's Field: Field gives the label, description, error and the spoken name; Material 3 draws the
// control (MA-4).
package io.github.projectportfoliomanagement.mobile.app.ui

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import io.github.lilydesignsystem.compose.Field
import io.github.projectportfoliomanagement.mobile.app.R
import androidx.compose.ui.res.stringResource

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
        OutlinedTextField(
            value = value,
            onValueChange = onValueChange,
            readOnly = locked,
            isError = error != null,
            // MA-8.8: disable keyboard auto-correct / learning on record and server fields.
            keyboardOptions = keyboardOptions.copy(autoCorrectEnabled = false),
            keyboardActions = keyboardActions,
            modifier = fieldModifier
                .fillMaxWidth()
                .let { if (focusRequester != null) it.focusRequester(focusRequester) else it },
        )
    }
}
