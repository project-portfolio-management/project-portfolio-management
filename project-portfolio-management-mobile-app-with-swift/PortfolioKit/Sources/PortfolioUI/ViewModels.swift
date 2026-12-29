// The screens' state and actions, apart from their views, so the behaviour is unit-tested on macOS (spec/mobile-apps.md
// MA-6). Each calls the service through the app model's client and hands a `401` to the app model.

import Foundation
import Observation
import PortfolioAPI
import PortfolioAuth

public enum Loadable<Value: Sendable & Equatable>: Sendable, Equatable {
    case loading
    case loaded(Value)
    case failed(ErrorPresentation)
}

/// Which of the loads running at once shows its answer: the newest that has one. An older answer waits while a newer load
/// runs, and is shown if that one is given up (AU-148).
struct LoadTurns<Answer> {
    typealias Outcome = Result<Answer, APIError>
    private var last = 0
    private var running: [Int] = []
    private var waiting: (turn: Int, outcome: Outcome)?

    /// No load runs that may still show something.
    var isEmpty: Bool { running.isEmpty }

    mutating func begin() -> Int {
        last += 1
        running.append(last)
        return last
    }

    /// Ends a load, with nil when it was given up. Returns what to show now, if anything.
    mutating func end(_ turn: Int, _ outcome: Outcome?) -> Outcome? {
        guard let place = running.firstIndex(of: turn) else { return nil }
        running.remove(at: place)
        if let outcome {
            // Those that began earlier have nothing to add.
            running.removeAll { $0 < turn }
            waiting = (turn, outcome)
        }
        guard running.isEmpty, let ready = waiting else { return nil }
        waiting = nil
        return ready.outcome
    }

    /// What the running loads read is out of date: none of them shows anything.
    mutating func supersede() {
        running = []
        waiting = nil
    }
}

extension Result where Failure == APIError {
    /// How a load that failed ended: nil when its own task was cancelled (the search text changed, the screen went). A
    /// `.cancelled` in a task that nobody cancelled is a failure like another, as nothing follows it. A `401` always counts.
    static func failed(_ error: APIError) -> Self? {
        Task.isCancelled && error != .unauthorized ? nil : .failure(error)
    }
}

// MARK: - Server (MA-1.1)

@MainActor @Observable
public final class ServerViewModel {
    public enum Check: Sendable, Equatable {
        case idle, checking, ready
        case failed(ErrorPresentation)
    }

    /// The address as typed. An edit drops the last check's answer: it was for another address (MA-1.1).
    public var serviceURL: String {
        didSet {
            guard serviceURL != oldValue else { return }
            // A managed address cannot be edited (MA-8.3).
            if let supplied = managed.serviceURL, serviceURL != supplied {
                serviceURL = supplied
                return
            }
            checks += 1
            check = .idle
        }
    }
    /// Counts checks and edits, so an answer is kept only when nothing has happened since it was asked for.
    @ObservationIgnored private var checks = 0
    public var issuer: String
    public var clientID: String
    public var redirectURI: String
    /// Problems by field (`serviceURL`, `issuer`, `clientID`, `redirectURI`), after a save or a check.
    public private(set) var errors: [String: String] = [:]
    public private(set) var check: Check = .idle
    /// The last save found no problem in the fields but the device could not store the settings (S-5).
    public private(set) var saveFailed = false
    @ObservationIgnored private let app: AppModel
    /// MA-8.3: the values a management service supplies. They are shown, and cannot be edited here.
    public let managed: ManagedSettings

    public static let fieldOrder = ["serviceURL", "issuer", "clientID", "redirectURI"]

    public init(app: AppModel) {
        self.app = app
        managed = app.environment.managed
        let entry = managed.fill(ServerEntry(app.settings))
        serviceURL = entry.serviceURL
        issuer = entry.issuer
        clientID = entry.clientID
        redirectURI = entry.redirectURI
        // A supplied value the app refused says why at once: the person cannot change it, so waiting for Save would
        // leave a locked field and no reason (MA-8.3).
        if !managed.isEmpty {
            errors = entry.validated().errors.filter { managed.locks($0.key) }
        }
    }

    /// The problems in field order, for the error summary.
    public var orderedErrors: [(field: String, message: String)] {
        Self.fieldOrder.compactMap { field in errors[field].map { (field, $0) } }
    }

    /// The settings as typed, with the managed values over them whatever was typed, or nil with `errors` filled.
    public func validated() -> ServerSettings? {
        let entry = managed.fill(
            ServerEntry(serviceURL: serviceURL, issuer: issuer, clientID: clientID, redirectURI: redirectURI))
        let (settings, found) = entry.validated()
        errors = found
        return settings
    }

    /// `GET /_health/ready` at the typed address.
    public func checkAddress() async {
        errors["serviceURL"] = nil
        let url: URL
        switch ServerAddress.parse(serviceURL) {
        case .success(let parsed): url = parsed
        case .failure(let problem):
            errors["serviceURL"] =
                problem == .notAURL ? Copy.serverErrorNotAURL.text : Copy.serverErrorNeedsHTTPS.text
            check = .idle
            return
        }
        check = .checking
        checks += 1
        let mine = checks
        do {
            try await PortfolioClient(baseURL: url, transport: app.environment.transport).checkReady()
            guard mine == checks else { return }
            check = .ready
        } catch {
            guard mine == checks else { return }
            check = Task.isCancelled ? .idle : .failed(ErrorPresentation.of(error, subject: .list) ?? Self.unreachable)
        }
    }

    /// Validates and stores the settings; false when there are problems.
    @discardableResult
    public func save() -> Bool {
        saveFailed = false
        guard let settings = validated() else { return false }
        saveFailed = !app.save(settings)
        return !saveFailed
    }

    static let unreachable = ErrorPresentation(
        heading: Copy.errorUnreachable.text, message: Copy.errorUnreachableDetail.text, canRetry: true)
}

// MARK: - Plans (MA-1.3)

@MainActor @Observable
public final class PlansViewModel {
    public var query = ""
    public private(set) var state: Loadable<[PlanRef]> = .loading
    /// The query the loaded rows answer ("" for the plain list).
    public private(set) var answeredQuery = ""
    /// The service has more plans than the loaded rows (AU-150).
    public private(set) var more = false
    @ObservationIgnored private let app: AppModel
    @ObservationIgnored private var turns = LoadTurns<(query: String, page: PlanPage)>()
    /// What the last load that ended showed. A cancelled one goes back to it (AU-148).
    @ObservationIgnored private var settled: Loadable<[PlanRef]> = .loading

    public init(app: AppModel) {
        self.app = app
    }

    /// The active plans, or the search's matches when the box is not empty.
    public func load() async {
        guard let client = app.client else { return }
        let session = app.sessionID
        let turn = turns.begin()
        let q = query.trimmingCharacters(in: .whitespacesAndNewlines)
        if case .loaded = state {} else { state = .loading }
        let outcome: Result<(query: String, page: PlanPage), APIError>?
        do {
            outcome = .success((q, q.isEmpty ? try await client.listPlans() : try await client.searchPlans(q)))
        } catch {
            outcome = .failed(error)
        }
        let shown = turns.end(turn, outcome)
        guard session == app.sessionID else { return }
        switch shown {
        case nil:
            // Given up, or an older one: the screen goes back to what it showed, unless another load is on its way.
            if turns.isEmpty { state = settled }
            return
        case .success(let answer):
            answeredQuery = answer.query
            more = answer.page.more
            state = .loaded(answer.page.plans)
        case .failure(let error):
            if app.handle(error) { return }
            state = .failed(ErrorPresentation.of(error, subject: .list) ?? ServerViewModel.unreachable)
        }
        settled = state
    }
}

// MARK: - Plan (MA-1.4, MA-1.5)

@MainActor @Observable
public final class PlanViewModel {
    public struct Content: Sendable, Equatable {
        public var plan: Plan
        public var children: PlanPage
        public var tasks: [PlanTask]
        public var tasksDisabled: Bool
        public var truncated: Bool
    }

    /// A task that was not moved, and why. Of the task it holds only what is said, as it may outlive the plan's screen (MA-8.8).
    public struct Refusal: Sendable, Equatable, Identifiable {
        /// The task's pid.
        public var id: String
        public var title: String
        public var error: ErrorPresentation
        /// Which of the plan's refusals it is, from 1.
        var number: Int
    }

    public let ref: PlanRef
    public private(set) var state: Loadable<Content> = .loading
    /// The tasks whose moves run. One begun before the plan was left and opened again counts: a second move of the task could be
    /// answered first, and the plan would say that a task it has moved was not.
    public var moving: Set<String> { app.moves[ref.pid]?.running ?? [] }
    /// The moves that failed, at most one for each task, until each is forgotten; the task kept its status. A task's sheet
    /// may have been closed by then, another's opened, or the plan left: the app keeps them, not this model.
    public var refusals: [Refusal] { app.moves[ref.pid]?.refusals ?? [] }
    /// Counts refused moves, so the same refusal twice is brought into view twice.
    public var moveRefusals: Int { app.moves[ref.pid]?.refused ?? 0 }
    /// Whether a move was refused that the plan has not said.
    public var hasNews: Bool { refusals.contains { $0.number > said } }
    @ObservationIgnored private let app: AppModel
    @ObservationIgnored private var turns = LoadTurns<Content>()
    /// What the last load or move that ended showed. A cancelled load goes back to it (AU-148).
    @ObservationIgnored private var settled: Loadable<Content> = .loading

    public init(ref: PlanRef, app: AppModel) {
        self.ref = ref
        self.app = app
    }

    public func load() async {
        guard let client = app.client else { return }
        let session = app.sessionID
        let turn = turns.begin()
        if case .loaded = state {} else { state = .loading }
        let outcome: Result<Content, APIError>?
        do {
            async let plan = client.plan(ref.pid)
            async let children = client.listPlans(parent: ref.pid)
            async let tasks = client.tasks(planPID: ref.pid)
            let list: TaskList?
            do { list = try await tasks } catch APIError.tasksDisabled { list = nil }
            outcome = .success(Content(
                plan: try await plan, children: try await children, tasks: list?.tasks ?? [],
                tasksDisabled: list == nil, truncated: list?.truncated ?? false))
        } catch {
            outcome = .failed(error as? APIError ?? .unreachable(.offline))
        }
        let shown = turns.end(turn, outcome)
        guard session == app.sessionID else { return }
        switch shown {
        case nil:
            if turns.isEmpty { state = settled }
            return
        case .success(let content):
            // A refusal stays, also of a task that is gone: that may be why it was refused (AG-31).
            state = .loaded(content)
        case .failure(let error):
            if app.handle(error) { return }
            state = .failed(ErrorPresentation.of(error, subject: .plan) ?? ServerViewModel.unreachable)
        }
        settled = state
    }

    var tasksDisabled: Bool {
        if case .loaded(let content) = state { return content.tasksDisabled }
        return false
    }

    /// Moves a task (MA-1.5). The task changes status only when the service says it moved; a failed move leaves it as it
    /// was (MA-3). Returns whether it moved.
    @discardableResult
    public func move(_ task: PlanTask, to status: TaskStatus) async -> Bool {
        guard let client = app.client, case .loaded = state, !tasksDisabled, !moving.contains(task.pid) else { return false }
        let session = app.sessionID
        if task.status == status { return true }
        app.moves[ref.pid, default: .init()].running.insert(task.pid)
        forgetRefusal(of: task)
        // Another session has its own moves.
        defer { if session == app.sessionID { app.moves[ref.pid]?.running.remove(task.pid) } }
        do {
            let moved = try await client.moveTask(planPID: ref.pid, taskPID: task.pid, to: status)
            guard session == app.sessionID else { return false }
            // A load has failed since: the next one shows the task as it is now.
            guard case .loaded(var content) = state else { return true }
            // Supersede any earlier in-flight load() so stale pre-move task data cannot overwrite this move.
            turns.supersede()
            if let index = content.tasks.firstIndex(where: { $0.pid == moved.pid }) { content.tasks[index] = moved }
            state = .loaded(content)
            settled = state
            return true
        } catch {
            if session != app.sessionID || app.handle(error) { return false }
            let why = ErrorPresentation.of(error, subject: .task) ?? ServerViewModel.unreachable
            let number = moveRefusals + 1
            app.moves[ref.pid]?.refused = number
            app.moves[ref.pid]?.refusals.append(Refusal(id: task.pid, title: task.title, error: why, number: number))
            return false
        }
    }

    /// Forgets why `task` was not moved, once it was said in the task's own sheet, or the person tries again.
    public func forgetRefusal(of task: PlanTask) {
        guard refusal(of: task) != nil else { return }
        app.moves[ref.pid]?.refusals.removeAll { $0.id == task.pid }
    }

    /// The plan has drawn its refusals, in front of the person.
    public func saidRefusals() { app.saidRefusals[ref.pid] = moveRefusals }

    private var said: Int { app.saidRefusals[ref.pid] ?? 0 }

    /// Forgets the refusals that the plan has said, when the person goes on or leaves. One that has not been drawn is still to
    /// be said, also by another opening of the plan (AG-31).
    public func forgetSaidRefusals() {
        let said = said
        guard refusals.contains(where: { $0.number <= said }) else { return }
        app.moves[ref.pid]?.refusals.removeAll { $0.number <= said }
    }

    /// Why `task` was not moved.
    public func refusal(of task: PlanTask) -> ErrorPresentation? {
        refusals.first { $0.id == task.pid }?.error
    }
}

// MARK: - New plan (MA-1.6)

@MainActor @Observable
public final class NewPlanViewModel {
    public var name = ""
    public var kind: PlanKind?
    public var status: PlanStatus?
    public var code = ""
    public var hasStart = false
    public var start = Date()
    public var hasTarget = false
    public var target = Date()
    /// The `422` problems, in the service's order.
    public private(set) var problems: [Problem] = []
    /// Any other failure (`409`, `403`, unreachable).
    public var failure: ErrorPresentation?
    /// Counts refusals, so the same one twice is brought into view twice.
    public private(set) var refusals = 0
    public private(set) var saving = false
    /// Set while the form is off screen: a save that finishes then opens nothing.
    @ObservationIgnored public var left = false
    /// The `Idempotency-Key` of each body this form has sent (AU-146). The same plan sent again keeps its key, so the service
    /// makes it once; a changed one has another, as the service refuses a key used for two requests. In memory only (MA-8.8),
    /// and gone with the form.
    @ObservationIgnored private var keys: [Data?: String] = [:]
    @ObservationIgnored private let app: AppModel

    public init(app: AppModel) {
        self.app = app
    }

    /// The body the form sends; an empty field is left out.
    public func body(calendar: Calendar = .current) -> NewPlan {
        let trimmedCode = code.trimmingCharacters(in: .whitespacesAndNewlines)
        return NewPlan(
            name: name.trimmingCharacters(in: .whitespacesAndNewlines), kind: kind, status: status,
            code: trimmedCode.isEmpty ? nil : trimmedCode,
            startDate: hasStart ? CalendarDate(pickedDate: start, calendar: calendar) : nil,
            targetDate: hasTarget ? CalendarDate(pickedDate: target, calendar: calendar) : nil)
    }

    /// The problems for one field (its wire name), joined, for the field's error line.
    public func error(for field: String) -> String? {
        let messages = problems.filter { $0.field == field }.map(\.message)
        return messages.isEmpty ? nil : messages.joined(separator: "\n")
    }

    /// `POST /api/plans`. Returns nil if the form was left before the answer. Otherwise the new plan's reference, or nil with `problems` or `failure` set.
    public func submit() async -> PlanRef? {
        guard let client = app.client, !saving else { return nil }
        let session = app.sessionID
        let plan = body()
        let bytes = Endpoints.createBody(plan)
        let key = keys[bytes] ?? UUID().uuidString
        keys[bytes] = key
        saving = true
        problems = []
        failure = nil
        defer { saving = false }
        do {
            let created = try await client.createPlan(plan, idempotencyKey: key)
            return session == app.sessionID && !left ? created : nil
        } catch {
            if session != app.sessionID || app.handle(error) { return nil }
            if case .validation(let found) = error, !found.isEmpty {
                problems = found
            } else {
                failure = ErrorPresentation.of(error, subject: .create) ?? ServerViewModel.unreachable
            }
            refusals += 1
            return nil
        }
    }
}
