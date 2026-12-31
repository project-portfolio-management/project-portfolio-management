// MA-1.1: the service's address and the sign-in settings, with a readiness check (`GET /_health/ready`).

import LilyUI
import PortfolioAuth
import SwiftUI

struct ServerScreen: View {
    let app: AppModel
    @State private var model: ServerViewModel
    @State private var showSummary: Bool
    @FocusState private var focused: String?
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    init(app: AppModel) {
        self.app = app
        let model = ServerViewModel(app: app)
        _model = State(initialValue: model)
        // A refused managed value is reported on arrival (MA-8.3).
        _showSummary = State(initialValue: !model.orderedErrors.isEmpty)
    }

    /// A managed field says so in place of its hint (MA-8.3).
    private func hint(_ field: String, _ hint: String?) -> String? {
        model.managed.locks(field) ? Copy.serverManaged.text : hint
    }

    var body: some View {
        ScrollViewReader { scroller in
        Form {
            Section {
                InsetText { Text(verbatim: Copy.serverIntro.text) }
            }
            if showSummary && !model.orderedErrors.isEmpty {
                Section {
                    ErrorSummary(
                        title: Copy.errorSummaryTitle.text,
                        problems: model.orderedErrors.map { item in .init(item.message) { focused = item.field } })
                }
                .id("summary")
            }
            Section {
                Field(
                    label: Copy.serverServiceURL.text, description: hint("serviceURL", Copy.serverServiceURLHint.text),
                    error: model.errors["serviceURL"], required: true, requiredLabel: Copy.fieldRequired.text
                ) {
                    TextField("", text: $model.serviceURL, axis: .vertical)
                        .urlEntry().fieldBox()
                        .focused($focused, equals: "serviceURL")
                        .disabled(model.managed.locks("serviceURL"))
                        .accessibilityIdentifier("server-service-url")
                }
                Button(Copy.serverCheck.text) { Task { await model.checkAddress() } }
                    .frame(minHeight: 44)
                    .disabled(model.check == .checking)
                    .accessibilityIdentifier("server-check")
                switch model.check {
                case .idle: EmptyView()
                case .checking: LoadingView(label: Copy.serverChecking.text)
                case .ready: LilyAlert(kind: .success, message: Copy.serverReady.text, politeness: .polite)
                case .failed(let presentation): FailureView(presentation: presentation)
                }
            }
            Section {
                Field(
                    label: Copy.serverIssuer.text, description: hint("issuer", Copy.serverIssuerHint.text),
                    error: model.errors["issuer"]
                ) {
                    TextField("", text: $model.issuer, axis: .vertical)
                        .urlEntry().fieldBox()
                        .focused($focused, equals: "issuer")
                        .disabled(model.managed.locks("issuer"))
                        .accessibilityIdentifier("server-issuer")
                }
                Field(
                    label: Copy.serverClientID.text, description: hint("clientID", nil), error: model.errors["clientID"]
                ) {
                    TextField("", text: $model.clientID, axis: .vertical)
                        .plainEntry().fieldBox()
                        .focused($focused, equals: "clientID")
                        .disabled(model.managed.locks("clientID"))
                        .accessibilityIdentifier("server-client-id")
                }
                Field(
                    label: Copy.serverRedirectURI.text, description: hint("redirectURI", Copy.serverRedirectURIHint.text),
                    error: model.errors["redirectURI"]
                ) {
                    TextField("", text: $model.redirectURI, axis: .vertical)
                        .urlEntry().fieldBox()
                        .focused($focused, equals: "redirectURI")
                        .disabled(model.managed.locks("redirectURI"))
                        .accessibilityIdentifier("server-redirect-uri")
                }
            }
            Section {
                Button(Copy.serverSave.text) {
                    showSummary = !model.save()
                    if showSummary {
                        scroller.bring(
                            model.saveFailed ? "save-failed" : "summary", anchor: model.saveFailed ? .bottom : .top,
                            animated: !reduceMotion)
                    }
                }
                .prominentButton()
                .frame(minHeight: 44)
                .accessibilityIdentifier("server-save")
                if model.saveFailed {
                    LilyAlert(kind: .error, message: Copy.serverSaveFailed.text)
                        .id("save-failed")
                }
            }
        }
        }
        .navigationTitle(Copy.serverTitle.text)
        .toolbar {
            if app.canCancelServer {
                ToolbarItem(placement: .cancellationAction) {
                    Button(Copy.serverCancel.text) { app.cancelServer() }
                        .accessibilityIdentifier("server-cancel")
                }
            }
        }
    }
}
