// Pieces the screens share: the failed-call block (Lily's alert with a native retry button), the loading row, and the few
// modifiers that differ between iOS and the macOS build the unit tests use.

import LilyThemes
import LilyUI
import SwiftUI

/// A prominent button whose label can be read (AU-61). Lily tints with the theme's link colour, pale in the dark theme,
/// where the system's white label is about 1.4:1. The label takes the page's base colour instead: Lily holds link on
/// base at 4.5:1 or better in every theme. A disabled button's label is the faint system style.
private struct ProminentButton: ViewModifier {
    @Environment(\.lilyTokens) private var tokens
    @Environment(\.isEnabled) private var isEnabled

    // No `if`: the audit reports a Form row inside a taken branch as not supporting Dynamic Type (spec S-6).
    func body(content: Content) -> some View {
        content.buttonStyle(.borderedProminent)
            .foregroundStyle(isEnabled ? AnyShapeStyle(tokens.base100) : AnyShapeStyle(.tertiary))
    }
}

extension View {
    /// The screen's main action.
    func prominentButton() -> some View { modifier(ProminentButton()) }
}

/// A failed call: Lily's error alert, and **Try again** when trying again can help (MA-3). Never a stack trace.
struct FailureView: View {
    let presentation: ErrorPresentation
    var retry: (() async -> Void)?

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            LilyAlert(kind: .error, heading: presentation.heading, message: presentation.message)
            if presentation.canRetry, let retry {
                Button(Copy.retry.text) { Task { await retry() } }
                    .prominentButton()
                    .frame(minHeight: 44)
                    .accessibilityIdentifier("retry")
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// A spinner with its words, so VoiceOver says what is happening.
struct LoadingView: View {
    var label: String = Copy.loading.text

    var body: some View {
        ProgressView { Text(verbatim: label) }
            .frame(maxWidth: .infinity, minHeight: 44)
    }
}

extension View {
    /// An address field: no capitalisation or correction, and the URL keyboard on iOS.
    func urlEntry() -> some View {
        #if os(iOS)
            self.keyboardType(.URL).textInputAutocapitalization(.never).autocorrectionDisabled()
        #else
            self.autocorrectionDisabled()
        #endif
    }

    /// Plain identifier entry (a client id, a code).
    func plainEntry() -> some View {
        #if os(iOS)
            self.textInputAutocapitalization(.never).autocorrectionDisabled()
        #else
            self.autocorrectionDisabled()
        #endif
    }

    /// The bordered look for a text field inside a Lily `Field`.
    func fieldBox() -> some View {
        self.textFieldStyle(.roundedBorder).frame(minHeight: 44)
    }

    func inlineTitle() -> some View {
        #if os(iOS)
            self.navigationBarTitleDisplayMode(.inline)
        #else
            self
        #endif
    }
}

extension ScrollViewProxy {
    /// Brings what was just said into view (MA-3), once it has been drawn; without movement when the person asks for less.
    @MainActor func bring(_ id: String, anchor: UnitPoint = .top, animated: Bool) {
        Task { @MainActor in withAnimation(animated ? .default : nil) { scrollTo(id, anchor: anchor) } }
    }
}
