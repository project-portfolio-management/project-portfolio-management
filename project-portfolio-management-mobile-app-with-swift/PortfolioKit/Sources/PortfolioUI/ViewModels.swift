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
            check = error == .cancelled ? .idle : .failed(ErrorPresentation.of(error, subject: .list) ?? Self.unreachable)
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
    @ObservationIgnored private var loadSeq = 0
    /// What the last load that ended showed. A cancelled one goes back to it (AU-148).
    @ObservationIgnored private var settled: Loadable<[PlanRef]> = .loading

    public init(app: AppModel) {
        self.app = app
    }

    /// The active plans, or the search's matches when the box is not empty.
    public func load() async {
        guard let client = app.client else { return }
        let session = app.sessionID
        loadSeq += 1
        let seq = loadSeq
        let q = query.trimmingCharacters(in: .whitespacesAndNewlines)
        if case .loaded = state {} else { state = .loading }
        do {
            let page = q.isEmpty ? try await client.listPlans() : try await client.searchPlans(q)
            guard session == app.sessionID, seq == loadSeq else { return }
            answeredQuery = q
            more = page.more
            state = .loaded(page.plans)
        } catch {
            if session != app.sessionID || seq != loadSeq || app.handle(error) { return }
            if error == .cancelled || Task.isCancelled {
                state = settled
                return
            }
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
        public var truncated: Bool
    }

    /// A task that was not moved, and why.
    public struct Refusal: Sendable, Equatable, Identifiable {
        public var task: PlanTask
        public var error: ErrorPresentation
        public var id: String { task.pid }
    }

    public let ref: PlanRef
    public private(set) var state: Loadable<Content> = .loading
    /// The task being moved, while its move runs.
    public private(set) var moving: String?
    /// The moves that failed, at most one for each task, until each is forgotten; the task kept its status. A task's sheet
    /// may have been closed by then, or another's opened.
    public private(set) var refusals: [Refusal] = []
    /// Counts refused moves, so the same refusal twice is brought into view twice.
    public private(set) var moveRefusals = 0
    @ObservationIgnored private let app: AppModel
    @ObservationIgnored private var loadSeq = 0
    /// What the last load or move that ended showed. A cancelled load goes back to it (AU-148).
    @ObservationIgnored private var settled: Loadable<Content> = .loading

    public init(ref: PlanRef, app: AppModel) {
        self.ref = ref
        self.app = app
    }

    public func load() async {
        guard let client = app.client else { return }
        let session = app.sessionID
        loadSeq += 1
        let seq = loadSeq
        if case .loaded = state {} else { state = .loading }
        do {
            async let plan = client.plan(ref.pid)
            async let children = client.listPlans(parent: ref.pid)
            async let tasks = client.tasks(planPID: ref.pid)
            let list = try await tasks
            let content = Content(plan: try await plan, children: try await children, tasks: list.tasks, truncated: list.truncated)
            guard session == app.sessionID, seq == loadSeq else { return }
            state = .loaded(content)
            refusals.removeAll { refusal in !content.tasks.contains { $0.pid == refusal.task.pid } }
        } catch let error as APIError {
            if session != app.sessionID || seq != loadSeq || app.handle(error) { return }
            if error == .cancelled || Task.isCancelled {
                state = settled
                return
            }
            state = .failed(ErrorPresentation.of(error, subject: .plan) ?? ServerViewModel.unreachable)
        } catch {
            guard session == app.sessionID, seq == loadSeq else { return }
            state = .failed(ServerViewModel.unreachable)
        }
        settled = state
    }

    /// Moves a task (MA-1.5). The task changes status only when the service says it moved; a failed move leaves it as it
    /// was (MA-3). Returns whether it moved.
    @discardableResult
    public func move(_ task: PlanTask, to status: TaskStatus) async -> Bool {
        guard let client = app.client, case .loaded(var content) = state, moving == nil else { return false }
        let session = app.sessionID
        if task.status == status { return true }
        moving = task.pid
        forgetRefusal(of: task)
        defer { moving = nil }
        do {
            let moved = try await client.moveTask(planPID: ref.pid, taskPID: task.pid, to: status)
            guard session == app.sessionID else { return false }
            // Supersede any earlier in-flight load() so stale pre-move task data cannot overwrite this move.
            loadSeq += 1
            if case .loaded(let latest) = state { content = latest }
            if let index = content.tasks.firstIndex(where: { $0.pid == moved.pid }) { content.tasks[index] = moved }
            state = .loaded(content)
            settled = state
            return true
        } catch {
            if session != app.sessionID || app.handle(error) { return false }
            let why = ErrorPresentation.of(error, subject: .task) ?? ServerViewModel.unreachable
            refusals.append(Refusal(task: task, error: why))
            moveRefusals += 1
            return false
        }
    }

    /// Forgets why `task` was not moved, once it was said in the task's own sheet, or the person tries again.
    public func forgetRefusal(of task: PlanTask) {
        refusals.removeAll { $0.task.pid == task.pid }
    }

    /// Forgets every refusal, once the plan has said them and the person goes on.
    public func forgetRefusals() { refusals = [] }

    /// Why `task` was not moved.
    public func refusal(of task: PlanTask) -> ErrorPresentation? {
        refusals.first { $0.task.pid == task.pid }?.error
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
    /// The `Idempotency-Key` of each plan this form has sent (AU-146). The same plan sent again keeps its key, so the service
    /// makes it once; a changed one has another, as the service refuses a key used for two requests. In memory only (MA-8.8),
    /// and gone with the form.
    @ObservationIgnored private var keys: [NewPlan: String] = [:]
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
        let key = keys[plan] ?? UUID().uuidString
        keys[plan] = key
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
