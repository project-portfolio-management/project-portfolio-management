// MA-1.3 & MA-8.1 (MD-1): the active plans, with a search box (`GET /api/plans`, `GET /api/plans/search?q=`), the way to
// a new plan and to sign out, and a side-by-side split view at regular horizontal widths (iPad portrait, landscape, wide
// Split View) that keeps selection when resizing to or from compact width (iPhone, Slide Over).

import LilyUI
import PortfolioAPI
import SwiftUI

enum Route: Hashable {
    case plan(PlanRef)
}

/// Pure navigation state shared between compact (`NavigationStack`) and regular (`NavigationSplitView`) layouts so
/// resizing across size classes keeps the selected plan and any child-plan drill-down (MD-1).
struct PlansNavigationState: Equatable, Sendable {
    var selected: PlanRef?
    var path: [Route] = []

    mutating func selectPlan(_ ref: PlanRef, isRegular: Bool) {
        if isRegular {
            selected = ref
            path = []
        } else {
            selected = nil
            path.append(.plan(ref))
        }
    }

    mutating func openCreated(_ ref: PlanRef, isRegular: Bool) {
        selectPlan(ref, isRegular: isRegular)
    }

    mutating func adapt(toRegular: Bool) {
        if toRegular {
            if selected == nil, case .plan(let first) = path.first {
                selected = first
                path.removeFirst()
            }
        } else {
            if let current = selected {
                path.insert(.plan(current), at: 0)
                selected = nil
            }
        }
    }
}

struct PlansScreen: View {
    let app: AppModel
    /// Signs out. It ends in a browser, opened after this screen has gone, so the root does it.
    let signOut: () -> Void
    @State private var model: PlansViewModel
    @State private var nav = PlansNavigationState()
    @State private var creating = false
    /// A plan just created, opened once the sheet has gone (a push during the sheet's dismissal can be lost).
    @State private var created: PlanRef?
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var horizontalSizeClass
    #endif

    private var isRegularWidth: Bool {
        #if os(iOS)
        horizontalSizeClass == .regular
        #else
        true
        #endif
    }

    init(app: AppModel, signOut: @escaping () -> Void) {
        self.app = app
        self.signOut = signOut
        _model = State(initialValue: PlansViewModel(app: app))
    }

    var body: some View {
        Group {
            if isRegularWidth {
                NavigationSplitView {
                    plansList(isRegular: true)
                } detail: {
                    NavigationStack(path: $nav.path) {
                        Group {
                            if let selected = nav.selected {
                                PlanScreen(ref: selected, app: app)
                                    .id(selected.pid)
                            } else {
                                Text(verbatim: Copy.plansSelectPrompt.text)
                                    .foregroundStyle(.secondary)
                                    .multilineTextAlignment(.center)
                                    .padding(24)
                            }
                        }
                        .navigationDestination(for: Route.self) { route in
                            switch route {
                            case .plan(let ref): PlanScreen(ref: ref, app: app)
                            }
                        }
                    }
                }
            } else {
                NavigationStack(path: $nav.path) {
                    plansList(isRegular: false)
                        .navigationDestination(for: Route.self) { route in
                            switch route {
                            case .plan(let ref): PlanScreen(ref: ref, app: app)
                            }
                        }
                }
            }
        }
        #if os(iOS)
        .onChange(of: horizontalSizeClass) { _, newValue in
            nav.adapt(toRegular: newValue == .regular)
        }
        #endif
        .sheet(isPresented: $creating, onDismiss: openCreated) {
            NewPlanScreen(app: app) { ref in
                created = ref
                creating = false
            }
        }
    }

    @ViewBuilder
    private func plansList(isRegular: Bool) -> some View {
        List {
            switch model.state {
            case .loading:
                LoadingView()
            case .failed(let presentation):
                FailureView(presentation: presentation) { await model.load() }
            case .loaded(let plans):
                if plans.isEmpty {
                    Text(
                        verbatim: model.answeredQuery.isEmpty
                            ? Copy.plansEmpty.text : Copy.plansNoResults(model.answeredQuery))
                }
                if model.more { Text(verbatim: Copy.plansCut(plans.count)).font(.footnote) }
                ForEach(plans) { plan in
                    if isRegular {
                        let isSelected = nav.selected == plan
                        Button {
                            nav.selectPlan(plan, isRegular: true)
                        } label: {
                            Text(verbatim: plan.name)
                                .fontWeight(isSelected ? .semibold : .regular)
                                .multilineTextAlignment(.leading)
                                .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                                .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        .accessibilityAddTraits(isSelected ? .isSelected : [])
                        .accessibilityIdentifier("plan-row-\(plan.pid)")
                    } else {
                        NavigationLink(value: Route.plan(plan)) {
                            Text(verbatim: plan.name).frame(minHeight: 44, alignment: .leading)
                        }
                        .accessibilityIdentifier("plan-row-\(plan.pid)")
                    }
                }
            }
        }
        .accessibilityIdentifier("plans-list")
        .navigationTitle(Copy.plansTitle.text)
        .searchable(text: $model.query, prompt: Text(verbatim: Copy.plansSearch.text))
        .autocorrectionDisabled()
        .task(id: model.query) {
            // A short pause, so a search is not sent for every letter typed.
            if !model.query.isEmpty { try? await Task.sleep(for: .milliseconds(300)) }
            guard !Task.isCancelled else { return }
            await model.load()
        }
        .refreshable { await model.load() }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button { creating = true } label: {
                    Label { Text(verbatim: Copy.plansNew.text) } icon: { Image(systemName: "plus") }
                }
                .accessibilityIdentifier("new-plan")
            }
            ToolbarItem(placement: .cancellationAction) {
                Menu {
                    Button(Copy.plansServer.text) { app.changeServer() }
                    Button(Copy.plansSignOut.text, action: signOut)
                        .accessibilityIdentifier("sign-out")
                } label: {
                    Label { Text(verbatim: Copy.plansAccount.text) } icon: { Image(systemName: "person.crop.circle") }
                }
                .accessibilityIdentifier("account-menu")
            }
        }
    }

    private func openCreated() {
        guard let ref = created else { return }
        created = nil
        nav.openCreated(ref, isRegular: isRegularWidth)
        Task { await model.load() }
    }
}
