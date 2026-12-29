// MA-1.4: one plan's fields, its child plans and its tasks; MA-1.5: a task moved to another status from a sheet. Status is
// always in words (a Lily `Tag`, the record's status line), never colour alone (MA-4).

import LilyUI
import PortfolioAPI
import SwiftUI

struct PlanScreen: View {
    let app: AppModel
    @State private var model: PlanViewModel
    /// The task whose sheet is open.
    @State private var moving: PlanTask?
    /// Whether this is the screen that is shown, and not one under a child plan's.
    @State private var inFront = false
    /// Where the refusals are drawn and have their place: before that nothing can be scrolled to them. When the plan is loaded
    /// after a failure they are drawn in the new place before they go from the old one.
    @State private var placed: Set<String> = []
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.scenePhase) private var scenePhase

    init(ref: PlanRef, app: AppModel) {
        self.app = app
        _model = State(initialValue: PlanViewModel(ref: ref, app: app))
    }

    var body: some View {
        ScrollViewReader { scroller in
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                switch model.state {
                case .loading:
                    LoadingView()
                case .failed(let presentation):
                    FailureView(presentation: presentation) { await model.load() }
                    // What stops the load may be what stopped the move, so this does not wait for the plan.
                    refusal(in: "failed")
                case .loaded(let content):
                    details(content.plan)
                    children(content.children)
                    refusal(in: "loaded")
                    if content.tasksDisabled {
                        InsetText { Text(verbatim: Copy.planTasksDisabled.text) }
                    } else {
                        tasks(content.tasks, truncated: content.truncated)
                    }
                }
            }
            .padding()
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        // Cancel works while a move is being sent, so its refusal can come with no sheet to say it in, or when the person has
        // left the plan (AG-31). `initial`: the plan may be loaded, and have one to say, when it comes back to the front.
        .onChange(of: news, initial: true) {
            guard news != nil else { return }
            scroller.bring("refusal", animated: !reduceMotion)
            model.saidRefusals()
        }
        }
        .onAppear { inFront = true }
        .onDisappear {
            inFront = false
            model.forgetSaidRefusals()
        }
        .navigationTitle(model.ref.name)
        .inlineTitle()
        .task { await model.load() }
        .refreshable { await model.load() }
        .onChange(of: model.tasksDisabled) {
            if model.tasksDisabled { moving = nil }
        }
        .sheet(item: Binding { moving } set: { if $0 == nil { closeSheet() } else { moving = $0 } }) { task in
            // A move that ends after its sheet was closed must not close the sheet of another task.
            MoveTaskSheet(task: task, model: model) { if moving?.pid == task.pid { closeSheet() } }
        }
    }

    /// The number of the last refusal, when the plan has one to say and the person can see it: drawn, with no sheet over it.
    private var news: Int? {
        guard !placed.isEmpty, moving == nil, inFront, scenePhase == .active, model.hasNews else { return nil }
        return model.moveRefusals
    }

    /// What the plan has said is forgotten, or it would be said again when the sheet closes; one that comes while the sheet is
    /// open is new.
    private func openSheet(of task: PlanTask) {
        model.forgetSaidRefusals()
        moving = task
    }

    /// What the sheet said of its task is forgotten first, or the plan would say it, and VoiceOver read it, once more.
    private func closeSheet() {
        if let moving { model.forgetRefusal(of: moving) }
        moving = nil
    }

    /// MA-3: why a task was not moved, when its sheet is no longer there to say it.
    @ViewBuilder private func refusal(in place: String) -> some View {
        if moving == nil, !model.refusals.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                ForEach(model.refusals) { refusal in
                    LilyAlert(
                        kind: .error, heading: Copy.moveFailed.text,
                        message: "\(refusal.title): \(refusal.error.message)")
                }
            }
            .id("refusal")
            .onGeometryChange(for: Bool.self) { $0.size.height > 0 } action: { laidOut in
                if laidOut { placed.insert(place) } else { placed.remove(place) }
            }
            .onDisappear { placed.remove(place) }
        }
    }

    private func details(_ plan: Plan) -> some View {
        Card(heading: Copy.planDetails.text, headingLevel: .h2) {
            SummaryList(label: Copy.planDetails.text) {
                SummaryListItem(term: Copy.planStatus.text) {
                    if let status = plan.status {
                        Tag(status.label, label: Copy.planStatusTagLabel.text)
                    } else {
                        Text(verbatim: Copy.planNotSet.text)
                    }
                }
                item(Copy.planKind.text, plan.kind?.label)
                item(Copy.planCode.text, plan.code)
                item(Copy.planOwner.text, plan.ownerOrgName)
                item(Copy.planStart.text, plan.startDate?.formatted())
                item(Copy.planTarget.text, plan.targetDate?.formatted())
            }
        }
    }

    private func item(_ term: String, _ value: String?) -> some View {
        SummaryListItem(term: term) { Text(verbatim: value ?? Copy.planNotSet.text) }
    }

    private func children(_ page: PlanPage) -> some View {
        let children = page.plans
        return VStack(alignment: .leading, spacing: 8) {
            Text(verbatim: Copy.planChildren.text)
                .font(.title3.bold())
                .accessibilityAddTraits(.isHeader)
            if children.isEmpty {
                Text(verbatim: Copy.planNoChildren.text)
            }
            if page.more { Text(verbatim: Copy.planChildrenCut(children.count)).font(.footnote) }
            ForEach(children) { child in
                NavigationLink(value: Route.plan(child)) {
                    HStack {
                        Text(verbatim: child.name).multilineTextAlignment(.leading)
                        Spacer(minLength: 8)
                        Image(systemName: "chevron.forward").accessibilityHidden(true)
                    }
                    .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                    .contentShape(Rectangle())
                }
                .accessibilityIdentifier("child-row-\(child.pid)")
            }
        }
    }

    private func tasks(_ tasks: [PlanTask], truncated: Bool) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(verbatim: Copy.planTasks.text)
                .font(.title3.bold())
                .accessibilityAddTraits(.isHeader)
            RecordList(
                status: tasks.isEmpty ? .noneKnown : .known,
                statusLabel: tasks.isEmpty ? Copy.planNoTasks.text : Copy.planTasks.text,
                label: Copy.planTasks.text,
                coverageLabel: truncated ? Copy.planTasksTruncated(tasks.count) : nil
            ) {
                ForEach(tasks) { task in
                    Button { openSheet(of: task) } label: {
                        RecordListItem(
                            status: task.status.wireName, statusLabel: Copy.taskStatusLabel(task.status.label),
                            updatedLabel: secondLine(task)
                        ) {
                            Text(verbatim: task.title).font(.body.weight(.semibold)).multilineTextAlignment(.leading)
                        }
                        .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .accessibilityHint(Text(verbatim: Copy.taskMoveHint.text))
                    .accessibilityIdentifier("task-row-\(task.pid)")
                    Divider()
                }
            }
        }
    }

    private func secondLine(_ task: PlanTask) -> String? {
        let parts = [
            task.dueDate.map { Copy.taskDue($0.formatted()) },
            task.points.map { Copy.taskPoints($0) },
            task.blockedDays.map { Copy.taskBlockedDays($0) },
        ].compactMap { $0 }
        return parts.isEmpty ? nil : parts.joined(separator: " · ")
    }
}

/// MA-1.5: the statuses to move a task to. The task's own row says **Current status** in words.
struct MoveTaskSheet: View {
    let task: PlanTask
    let model: PlanViewModel
    let close: () -> Void
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        NavigationStack {
            ScrollViewReader { scroller in
            List {
                if let error = model.refusal(of: task) {
                    Section { LilyAlert(kind: .error, heading: Copy.moveFailed.text, message: error.message) }
                        .id("failure")
                }
                Section {
                    Text(verbatim: task.title).font(.headline)
                    if model.moving.contains(task.pid) {
                        LoadingView(label: Copy.moveMoving.text)
                    }
                    ForEach(TaskStatus.board) { status in
                        Button {
                            Task { if await model.move(task, to: status) { close() } }
                        } label: {
                            HStack {
                                Text(verbatim: status.label)
                                Spacer(minLength: 8)
                                if status == task.status {
                                    Text(verbatim: Copy.moveCurrent.text).font(.footnote)
                                    Image(systemName: "checkmark").accessibilityHidden(true)
                                }
                            }
                            .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                            .contentShape(Rectangle())
                        }
                        .disabled(model.moving.contains(task.pid))
                        .accessibilityIdentifier("move-\(status.wireName)")
                    }
                }
            }
            // Above the status that was pressed, which at a large text size is off the screen.
            .onChange(of: model.moveRefusals) { scroller.bring("failure", animated: !reduceMotion) }
            }
            .navigationTitle(Copy.moveTitle.text)
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(role: .cancel, action: close) {
                        Label { Text(verbatim: Copy.moveCancel.text) } icon: { Image(systemName: "xmark") }
                    }
                    .accessibilityIdentifier("move-cancel")
                }
            }
        }
        .onAppear { model.forgetRefusal(of: task) }
    }
}
