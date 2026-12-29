// The screens' behaviour against the stub service: the list and search, the plan, a move (and a failed one), a create, and
// the server and sign-in rules.

import Foundation
import PortfolioAPI
import PortfolioAuth
import PortfolioStub
@testable import PortfolioUI
import Testing
import os

@MainActor @Suite struct ViewModelTests {
    @Test func theListAndTheSearch() async {
        let model = PlansViewModel(app: readyApp(StubTransport()))
        await model.load()
        #expect(model.state == .loaded([
            PlanRef(pid: StubFixtures.harbourPID, name: "Harbour redevelopment"),
            PlanRef(pid: StubFixtures.libraryPID, name: "Library digitisation"),
        ]))
        model.query = "  quay "
        await model.load()
        #expect(model.state == .loaded([PlanRef(pid: StubFixtures.quayPID, name: "Quay wall survey")]))
        #expect(model.answeredQuery == "quay")
    }

    @Test func aStaleSearchDoesNotOverwriteANewerOne() async {
        let (startedFirst, signalFirst) = AsyncStream<Void>.makeStream()
        let (releaseFirst, resumeFirst) = AsyncStream<Void>.makeStream()
        let transport = ScriptedTransport { request in
            if request.url.query()?.contains("q=slow") == true {
                signalFirst.yield()
                var it = releaseFirst.makeAsyncIterator()
                _ = await it.next()
                return HTTPResponse(status: 200, body: Data(#"[{"pid":"old","name":"Old match"}]"#.utf8))
            }
            return HTTPResponse(status: 200, body: Data(#"[{"pid":"new","name":"New match"}]"#.utf8))
        }
        let model = PlansViewModel(app: readyApp(transport))
        model.query = "slow"
        let first = Task { await model.load() }
        var started = startedFirst.makeAsyncIterator()
        _ = await started.next()
        model.query = "fast"
        await model.load()
        resumeFirst.yield()
        await first.value
        #expect(model.answeredQuery == "fast")
        #expect(model.state == .loaded([PlanRef(pid: "new", name: "New match")]))
    }

    @Test func thePlanItsChildrenAndItsTasks() async throws {
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: readyApp(StubTransport()))
        await model.load()
        guard case .loaded(let content) = model.state else { Issue.record("not loaded"); return }
        #expect(content.plan.code == "HRB-2026")
        #expect(content.children.plans.map(\.name) == ["Quay wall survey"])
        #expect(content.tasks.map(\.status) == [.todo, .inProgress, .inReview, .blocked, .done])
    }

    @Test func aMoveChangesTheStatusTheServiceAnswers() async throws {
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: readyApp(StubTransport()))
        await model.load()
        guard case .loaded(let content) = model.state else { Issue.record("not loaded"); return }
        #expect(await model.move(content.tasks[0], to: .inReview))
        guard case .loaded(let after) = model.state else { Issue.record("not loaded"); return }
        #expect(after.tasks[0].status == .inReview)
        #expect(model.refusals.isEmpty)
    }

    @Test func aStalePlanLoadDoesNotOverwriteACompletedMove() async throws {
        final class Counter: @unchecked Sendable {
            let lock = NSLock()
            var n = 0
            func next() -> Int { lock.withLock { n += 1; return n } }
        }
        let stub = StubTransport()
        let (startedReload, signalReload) = AsyncStream<Void>.makeStream()
        let (releaseReload, resumeReload) = AsyncStream<Void>.makeStream()
        let taskReads = Counter()
        let transport = ScriptedTransport { request in
            if request.method == .get && request.url.path().hasSuffix("/tasks") {
                if taskReads.next() == 2 {
                    // Snapshot pre-move tasks before pausing so the reload returns stale status.
                    let stale = try await stub.send(request)
                    signalReload.yield()
                    var it = releaseReload.makeAsyncIterator()
                    _ = await it.next()
                    return stale
                }
            }
            return try await stub.send(request)
        }
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: readyApp(transport))
        await model.load()
        guard case .loaded(let initial) = model.state else { Issue.record("not loaded"); return }
        let staleReload = Task { await model.load() }
        var it = startedReload.makeAsyncIterator()
        _ = await it.next()
        #expect(await model.move(initial.tasks[0], to: .done))
        resumeReload.yield()
        await staleReload.value
        guard case .loaded(let final) = model.state else { Issue.record("not loaded"); return }
        #expect(final.tasks[0].status == .done)
    }

    @Test(arguments: [
        (422, #"{"detail":"WIP limit reached: `in_review` is capped at 2 for this item"}"#),
        (404, #"{"detail":"Resource was not found"}"#), (503, ""), (403, #"{"detail":"rule 1"}"#),
    ])
    func aFailedMoveLeavesTheTaskAsItWas(status: Int, body: String) async throws {
        let stub = StubTransport()
        let transport = ScriptedTransport { request in
            if request.method == .patch { return HTTPResponse(status: status, body: Data(body.utf8)) }
            return try await stub.send(request)
        }
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: readyApp(transport))
        await model.load()
        guard case .loaded(let before) = model.state else { Issue.record("not loaded"); return }
        #expect(await model.move(before.tasks[0], to: .done) == false)
        #expect(model.state == .loaded(before))
        #expect(model.refusals.count == 1)
        #expect(model.moving.isEmpty)
    }

    /// AG-29: the refusal names its task, so that the sheet of another does not say it, or forget it.
    @Test func aRefusalBelongsToItsTask() async throws {
        let stub = StubTransport(service: StubService(refusesMovesLate: true))
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: readyApp(stub))
        await model.load()
        guard case .loaded(let content) = model.state else { Issue.record("not loaded"); return }
        let move = Task { await model.move(content.tasks[0], to: .done) }
        while await stub.service.holdsAMove == false { await Task.yield() }
        #expect(model.refusals.isEmpty)
        await stub.service.refuseHeldMove()
        #expect(await move.value == false)
        #expect(model.refusals.map(\.id) == [content.tasks[0].pid])
        #expect(model.refusal(of: content.tasks[1]) == nil)
        // The person has gone on to another task, whose move is refused too: neither takes the place of the other.
        let next = Task { await model.move(content.tasks[1], to: .done) }
        while !model.moving.contains(content.tasks[1].pid) { await Task.yield() }
        while await stub.service.holdsAMove == false { await Task.yield() }
        await stub.service.refuseHeldMove()
        #expect(await next.value == false)
        #expect(model.refusals.map(\.id) == [content.tasks[0].pid, content.tasks[1].pid])
        model.forgetRefusal(of: content.tasks[1])
        #expect(model.refusals.map(\.id) == [content.tasks[0].pid])
        await model.load()
        #expect(model.refusals.map(\.id) == [content.tasks[0].pid], "a reload keeps what is still there")
        model.forgetSaidRefusals()
        #expect(model.refusals.count == 1 && model.hasNews, "not said yet")
        model.saidRefusals()
        #expect(model.refusals.count == 1 && !model.hasNews)
        model.forgetSaidRefusals()
        #expect(model.refusals.isEmpty)
    }

    /// AG-31: a move refused after the person left the plan is said when the plan is next opened, by another model, and once.
    @Test func aRefusalAfterThePlanWasLeftWaitsForItsNextOpening() async throws {
        let stub = StubTransport(service: StubService(refusesMovesLate: true))
        let app = readyApp(stub)
        let ref = PlanRef(pid: StubFixtures.harbourPID, name: "Harbour")
        let left = PlanViewModel(ref: ref, app: app)
        await left.load()
        guard case .loaded(let content) = left.state else { Issue.record("not loaded"); return }
        let move = Task { await left.move(content.tasks[0], to: .done) }
        while await stub.service.holdsAMove == false { await Task.yield() }
        left.forgetSaidRefusals()
        let opened = PlanViewModel(ref: ref, app: app)
        await opened.load()
        #expect(opened.moving == [content.tasks[0].pid], "that task alone")
        #expect(await opened.move(content.tasks[0], to: .done) == false, "not twice at once: the answers could cross")
        #expect(opened.refusals.isEmpty)
        await stub.service.refuseHeldMove()
        #expect(await move.value == false)
        #expect(opened.moving.isEmpty)

        #expect(PlanViewModel(ref: PlanRef(pid: StubFixtures.libraryPID, name: "Library"), app: app).refusals.isEmpty)
        #expect(opened.refusals.map(\.id) == [content.tasks[0].pid])
        #expect(opened.moveRefusals == 1)
        opened.forgetSaidRefusals()
        #expect(PlanViewModel(ref: ref, app: app).hasNews, "left before it was drawn")
        opened.saidRefusals()
        opened.forgetSaidRefusals()
        #expect(PlanViewModel(ref: ref, app: app).refusals.isEmpty, "said once")
    }

    /// AG-31: a task that is gone is a reason for a refusal, not for keeping quiet about it.
    @Test func aRefusalOfATaskThatIsGoneIsKeptByALoad() async throws {
        let stub = StubTransport()
        let app = readyApp(ScriptedTransport { request in
            if request.method == .patch { return HTTPResponse(status: 404, body: Data(#"{"status":404}"#.utf8)) }
            if request.method == .get, request.url.path().hasSuffix("/tasks") {
                return HTTPResponse(status: 200, body: Data(#"{"tasks":[],"total":0,"truncated":false}"#.utf8))
            }
            return try await stub.send(request)
        })
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: app)
        await model.load()
        let gone = try JSONDecoder().decode(
            PlanTask.self, from: Data(#"{"pid":"t-gone","title":"Gone","status":"todo"}"#.utf8))
        #expect(await model.move(gone, to: .done) == false)
        await model.load()
        #expect(model.refusals.map(\.id) == [gone.pid])
    }

    /// AG-31: a move that runs keeps only its own task from being moved, as on Android.
    @Test func anotherTaskCanBeMovedWhileAMoveRuns() async {
        let stub = StubTransport()
        let app = readyApp(stub)
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: app)
        await model.load()
        guard case .loaded(let content) = model.state else { Issue.record("not loaded"); return }
        app.moves[model.ref.pid, default: .init()].running = [content.tasks[0].pid]
        #expect(await model.move(content.tasks[0], to: .done) == false)
        #expect(await model.move(content.tasks[1], to: .done))
        #expect(model.moving == [content.tasks[0].pid])
    }

    /// A refresh fails while a move runs. The list from before the refresh must not come back when the move is answered.
    @Test func aMoveAnsweredAfterAFailedLoadLeavesTheFailureToTheNextLoad() async {
        let stub = StubTransport()
        let (sent, signal) = AsyncStream<Void>.makeStream()
        let (release, resume) = AsyncStream<Void>.makeStream()
        let offline = OSAllocatedUnfairLock(initialState: false)
        let app = readyApp(ScriptedTransport { request in
            guard request.method == .patch else {
                if offline.withLock({ $0 }) { throw URLError(.notConnectedToInternet) }
                return try await stub.send(request)
            }
            signal.yield()
            var it = release.makeAsyncIterator()
            _ = await it.next()
            return try await stub.send(request)
        })
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: app)
        await model.load()
        guard case .loaded(let before) = model.state else { Issue.record("not loaded"); return }
        let move = Task { await model.move(before.tasks[0], to: .done) }
        var it = sent.makeAsyncIterator()
        _ = await it.next()
        offline.withLock { $0 = true }
        await model.load()
        offline.withLock { $0 = false }
        resume.yield()
        #expect(await move.value)
        guard case .failed = model.state else { Issue.record("the failure is gone"); return }
        await model.load()
        guard case .loaded(let after) = model.state else { Issue.record("not loaded again"); return }
        #expect(after.tasks[0].status == .done)
    }

    /// MA-8.8: a refusal names a task, so it goes with the session.
    @Test func aRefusalIsGoneWithTheSession() async {
        let stub = StubTransport()
        let app = readyApp(ScriptedTransport { request in
            if request.method == .patch { throw URLError(.notConnectedToInternet) }
            return try await stub.send(request)
        })
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: app)
        await model.load()
        guard case .loaded(let content) = model.state else { Issue.record("not loaded"); return }
        #expect(await model.move(content.tasks[0], to: .done) == false)
        #expect(model.refusals.count == 1)
        model.saidRefusals()
        await app.signOut()
        #expect(app.moves.isEmpty)
        // The next session counts from 1 again, so what this one said must not be taken for said there.
        app.continueWithoutSigningIn()
        #expect(await model.move(content.tasks[0], to: .done) == false)
        #expect(model.hasNews)
        // Of two refusals the plan has said the first alone.
        model.saidRefusals()
        #expect(await model.move(content.tasks[1], to: .done) == false)
        #expect(model.hasNews)
        model.forgetSaidRefusals()
        #expect(model.refusals.map(\.id) == [content.tasks[1].pid])
    }

    @Test func aMoveRefusedAfterASignOutLeavesNothingBehind() async {
        let stub = StubTransport(service: StubService(refusesMovesLate: true))
        let app = readyApp(stub)
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: app)
        await model.load()
        guard case .loaded(let content) = model.state else { Issue.record("not loaded"); return }
        let move = Task { await model.move(content.tasks[0], to: .done) }
        while await stub.service.holdsAMove == false { await Task.yield() }
        await app.signOut()
        app.continueWithoutSigningIn()
        // The next session moves the same task, and the old answer says nothing of it.
        app.moves[model.ref.pid, default: .init()].running = [content.tasks[0].pid]
        await stub.service.refuseHeldMove()
        #expect(await move.value == false)
        #expect(model.refusals.isEmpty)
        #expect(model.moving == [content.tasks[0].pid])
    }

    @Test func aMoveWithNoNetworkLeavesTheTaskAsItWas() async {
        let stub = StubTransport()
        let transport = ScriptedTransport { request in
            if request.method == .patch { throw URLError(.notConnectedToInternet) }
            return try await stub.send(request)
        }
        let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: readyApp(transport))
        await model.load()
        guard case .loaded(let before) = model.state else { Issue.record("not loaded"); return }
        #expect(await model.move(before.tasks[1], to: .done) == false)
        #expect(model.state == .loaded(before))
        #expect(model.refusals.first?.error.canRetry == true)
    }

    /// AU-19: a save that finishes after the form was left opens nothing.
    @Test(arguments: [true, false])
    func aSaveFinishingAfterTheFormIsLeftAnswersNothing(left: Bool) async {
        let (started, signal) = AsyncStream<Void>.makeStream()
        let (release, resume) = AsyncStream<Void>.makeStream()
        let transport = ScriptedTransport { _ in
            signal.yield()
            var it = release.makeAsyncIterator()
            _ = await it.next()
            return HTTPResponse(status: 201, body: Data(#"{"pid":"p-9","name":"Ferry"}"#.utf8))
        }
        let model = NewPlanViewModel(app: readyApp(transport))
        model.name = "Ferry"
        let save = Task { await model.submit() }
        var it = started.makeAsyncIterator()
        _ = await it.next()
        model.left = left
        resume.yield()
        #expect(await save.value == (left ? nil : PlanRef(pid: "p-9", name: "Ferry")))
    }

    /// AU-148: a load is cancelled when the search text changes or the screen goes. That is not a failure to say.
    @Test(arguments: [false, true]) func aCancelledLoadChangesNothing(offline: Bool) async {
        let stub = StubTransport()
        let app = readyApp(ScriptedTransport { request in
            try Task.checkCancellation()
            if offline { throw URLError(.notConnectedToInternet) }
            return try await stub.send(request)
        })
        func cancelled(_ load: @escaping @MainActor () async -> Void) async {
            let task = Task { await load() }
            task.cancel()
            await task.value
        }
        let plans = PlansViewModel(app: app)
        await cancelled(plans.load)
        #expect(plans.state == .loading)
        await plans.load()
        let list = plans.state
        #expect(list != .loading)
        await cancelled(plans.load)
        #expect(plans.state == list)

        let plan = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour redevelopment"), app: app)
        await cancelled(plan.load)
        #expect(plan.state == .loading)
        await plan.load()
        let content = plan.state
        #expect(content != .loading)
        await cancelled(plan.load)
        #expect(plan.state == content)
    }

    /// AU-148: `URLSession` can say "cancelled" to a load that nobody gave up. Nothing follows that one, so it must offer a way
    /// out, not a spinner without end.
    @Test func aRequestCancelledUnderALoadOffersToTryAgain() async {
        let app = readyApp(ScriptedTransport { _ in throw URLError(.cancelled) })
        let plans = PlansViewModel(app: app)
        await plans.load()
        guard case .failed(let list) = plans.state else { Issue.record("\(plans.state)"); return }
        #expect(list.canRetry)
        let plan = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour redevelopment"), app: app)
        await plan.load()
        guard case .failed(let one) = plan.state else { Issue.record("\(plan.state)"); return }
        #expect(one.canRetry)
        let server = ServerViewModel(app: app)
        server.serviceURL = "https://portfolio.example.org"
        await server.checkAddress()
        guard case .failed = server.check else { Issue.record("\(server.check)"); return }
    }

    private enum Turn {
        @TaskLocal static var isSecond = false
    }

    private final class Flag: @unchecked Sendable {
        private let lock = NSLock()
        private var isUp = false
        func raise() { lock.withLock { isUp = true } }
        func wait() async { while !lock.withLock({ isUp }) { try? await Task.sleep(for: .milliseconds(1)) } }
    }

    /// AU-148: the first load still runs when a second starts (a pull to refresh) and is given up. The first one's answer is
    /// then the one to show, whether it comes after the second has gone or came before.
    @Test(arguments: [false, true]) func aLoadGivenUpLeavesItsPlaceToTheEarlierOne(firstAnswersFirst: Bool) async {
        func firstLands(_ make: (AppModel) -> (load: @MainActor () async -> Void, isLoading: @MainActor () -> Bool)) async -> Bool {
            let (firstAsked, secondAsked, answer) = (Flag(), Flag(), Flag())
            let stub = StubTransport()
            let (load, isLoading) = make(readyApp(ScriptedTransport { request in
                if Turn.isSecond {
                    secondAsked.raise()
                    try await Task.sleep(for: .seconds(60))
                }
                firstAsked.raise()
                await answer.wait()
                return try await stub.send(request)
            }))
            let first = Task { await load() }
            await firstAsked.wait()
            let second = Task { await Turn.$isSecond.withValue(true) { await load() } }
            await secondAsked.wait()
            if firstAnswersFirst {
                answer.raise()
                await first.value
                #expect(isLoading(), "a newer load runs")
            }
            second.cancel()
            await second.value
            answer.raise()
            await first.value
            return !isLoading()
        }
        #expect(await firstLands { app in
            let model = PlansViewModel(app: app)
            return (model.load, { model.state == .loading })
        })
        #expect(await firstLands { app in
            let model = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour redevelopment"), app: app)
            return (model.load, { model.state == .loading })
        })
    }

    /// AU-150: a list that is not the whole one says so, for the rows it shows.
    @Test func aCutListIsKnownToTheScreen() async {
        let stub = StubTransport()
        let app = readyApp(ScriptedTransport { request in
            var answer = try await stub.send(request)
            if request.query["q"] == nil { answer.headers["link"] = #"<x>; rel="next""# }
            return answer
        })
        let plans = PlansViewModel(app: app)
        await plans.load()
        #expect(plans.more)
        plans.query = "quay"
        await plans.load()
        #expect(!plans.more)
        let plan = PlanViewModel(ref: PlanRef(pid: StubFixtures.harbourPID, name: "Harbour"), app: app)
        await plan.load()
        guard case .loaded(let content) = plan.state else { Issue.record("not loaded"); return }
        #expect(content.children.more)
    }

    /// AU-146: the first try may have made the plan, so a second must be known for the same one. A changed plan is another
    /// request, for which the service refuses the first one's key; so is the same plan typed in a new form.
    @Test func aCreateTriedAgainSendsTheSameKeyAndAnotherPlanAnother() async throws {
        let transport = ScriptedTransport { _ in throw URLError(.timedOut) }
        let app = readyApp(transport)
        func keys() -> [String?] { transport.requests.map { $0.headers["Idempotency-Key"] } }
        let model = NewPlanViewModel(app: app)
        model.name = "Ferry"
        _ = await model.submit()
        _ = await model.submit()
        let first = try #require(keys()[0])
        #expect((1...255).contains(first.utf8.count) && first.utf8.allSatisfy { (0x21...0x7e).contains($0) })
        #expect(keys()[1] == first, "the same plan, tried again")
        model.code = "F-1"
        _ = await model.submit()
        #expect(keys()[2] != first, "a changed plan")
        model.code = ""
        _ = await model.submit()
        #expect(keys()[3] == first, "the first plan again")
        let another = NewPlanViewModel(app: app)
        another.name = "Ferry"
        _ = await another.submit()
        #expect(Set(keys()).count == 3, "a key for each form and body")
    }

    /// AU-146: Swift finds the two ways to write "é" equal, but their bytes differ, and the service compares bytes: one key for
    /// both would be refused.
    @Test func twoSpellingsThatLookAlikeHaveAKeyEach() async throws {
        let transport = ScriptedTransport { _ in throw URLError(.timedOut) }
        let model = NewPlanViewModel(app: readyApp(transport))
        for name in ["Caf\u{e9}", "Cafe\u{301}", "Caf\u{e9}"] {
            model.name = name
            _ = await model.submit()
        }
        let sent = transport.requests
        #expect(sent[0].body != sent[1].body)
        #expect(sent[0].headers["Idempotency-Key"] != sent[1].headers["Idempotency-Key"])
        #expect(sent[0].body == sent[2].body)
        #expect(sent[0].headers["Idempotency-Key"] == sent[2].headers["Idempotency-Key"])
    }

    /// AU-146: the service answers 409 to a key whose first request still runs, or whose answer was not kept: not a duplicate
    /// plan. While it runs, the safe thing is the same form again: another form would make a second plan.
    @Test(arguments: [
        ("idempotency_in_progress", "press Create plan again in this form"),
        ("idempotency_answer_not_kept", "may have created it"),
    ])
    func aCreateWhoseFirstTryIsNotKnownToHaveEndedSaysSo(code: String, words: String) async {
        let transport = ScriptedTransport(status: 409, json: #"{"status":409,"code":"\#(code)","detail":"x"}"#)
        let model = NewPlanViewModel(app: readyApp(transport))
        model.name = "Ferry"
        #expect(await model.submit() == nil)
        #expect(model.failure?.message.contains(words) == true)
    }

    @Test func aCreateSendsTheFormAndAnswersTheRef() async throws {
        let transport = ScriptedTransport(status: 201, json: #"{"pid":"p-9","name":"Ferry"}"#)
        let model = NewPlanViewModel(app: readyApp(transport))
        model.name = "  Ferry "
        model.kind = .project
        model.status = .proposed
        model.code = " "
        model.hasTarget = true
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = TimeZone(identifier: "Europe/London")!
        model.target = calendar.date(from: DateComponents(year: 2027, month: 6, day: 30, hour: 12))!
        #expect(model.body(calendar: calendar) == NewPlan(
            name: "Ferry", kind: .project, status: .proposed, targetDate: CalendarDate(iso: "2027-06-30")))
        #expect(await model.submit() == PlanRef(pid: "p-9", name: "Ferry"))
        let sent = try #require(transport.requests.first?.body)
        let body = try #require(JSONSerialization.jsonObject(with: sent) as? [String: Any])
        #expect(Set(body.keys) == ["name", "kind", "status", "target_date"])
    }

    @Test func theServerRules() {
        let app = AppModel(environment: AppEnvironment(transport: StubTransport(), store: InMemoryStore()))
        #expect(!app.canCancelServer)
        app.cancelServer()
        #expect(app.phase == .server)
        let model = ServerViewModel(app: app)
        model.serviceURL = "http://portfolio.example.org"
        #expect(model.validated() == nil)
        #expect(model.errors["serviceURL"] == Copy.serverErrorNeedsHTTPS.text)
        #expect(model.errors["issuer"] == nil)

        model.serviceURL = "https://portfolio.example.org"
        #expect(model.validated() == nil)
        #expect(model.errors["issuer"] == Copy.serverErrorIssuerRequired.text)

        model.issuer = "https://id.example.org/realms/ppm"
        #expect(model.validated() == nil)
        #expect(model.errors["clientID"] == Copy.serverErrorClientID.text)

        model.clientID = "ppm-mobile"
        #expect(model.save())
        #expect(app.phase == .signIn)
        #expect(app.offersWithoutSignIn == false)
        #expect(app.settings?.oidc?.redirectURI == OIDCSettings.defaultRedirectURI)
    }

    @Test func cancellingServerEditsReturnsToSignInAndDiscardsTheDraft() {
        let app = AppModel(environment: .stub(start: .signIn))
        app.changeServer()
        #expect(app.canCancelServer)
        let model = ServerViewModel(app: app)
        model.serviceURL = "not an address"
        app.cancelServer()
        #expect(app.phase == .signIn)
        #expect(!app.canCancelServer)
        app.changeServer()
        let reopened = ServerViewModel(app: app)
        #expect(reopened.serviceURL == AppEnvironment.stubURL.absoluteString)
        #expect(reopened.save())
        #expect(app.phase == .signIn)
    }

    @Test func unchangedServerKeepsDevelopmentModeButCannotRestoreAnEndedSession() {
        let app = AppModel(environment: .stub(start: .plans))
        let session = app.sessionID
        app.changeServer()
        #expect(ServerViewModel(app: app).save())
        #expect(app.phase == .ready)
        #expect(app.sessionID == session)
        #expect(app.settings?.withoutSignIn == true)
        app.changeServer()
        app.handle(.unauthorized)
        app.cancelServer()
        #expect(app.phase == .signIn)
        #expect(!app.canCancelServer)
        #expect(app.client == nil)
    }

    @Test func continueWithoutSigningInIsOnlyForThisDevice() {
        let app = AppModel(environment: AppEnvironment(transport: StubTransport(), store: InMemoryStore()))
        app.save(ServerSettings(serviceURL: URL(string: "https://portfolio.example.org")!, oidc: nil))
        #expect(!app.offersWithoutSignIn)
        app.continueWithoutSigningIn()
        #expect(app.phase == .signIn)

        app.save(ServerSettings(serviceURL: URL(string: "http://127.0.0.1:5150")!, oidc: nil))
        #expect(app.offersWithoutSignIn)
        app.continueWithoutSigningIn()
        #expect(app.phase == .ready)
        #expect(app.client != nil)
    }

    @Test func theReadinessCheck() async {
        let app = AppModel(environment: AppEnvironment(transport: StubTransport(), store: InMemoryStore()))
        let model = ServerViewModel(app: app)
        model.serviceURL = "http://127.0.0.1:5150"
        await model.checkAddress()
        #expect(model.check == .ready)

        let down = ServerViewModel(
            app: AppModel(environment: AppEnvironment(transport: ScriptedTransport(status: 503, json: ""), store: InMemoryStore())))
        down.serviceURL = "https://portfolio.example.org"
        await down.checkAddress()
        #expect(down.check == .failed(ServerViewModel.unreachable))
    }

    @Test func aReadinessAnswerForAnAddressEditedSinceIsDropped() async {
        let (startedFirst, signalFirst) = AsyncStream<Void>.makeStream()
        let (releaseFirst, resumeFirst) = AsyncStream<Void>.makeStream()
        let transport = ScriptedTransport { _ in
            signalFirst.yield()
            var it = releaseFirst.makeAsyncIterator()
            _ = await it.next()
            return HTTPResponse(status: 200, body: Data("{}".utf8))
        }
        let model = ServerViewModel(app: AppModel(environment: AppEnvironment(transport: transport, store: InMemoryStore())))
        model.serviceURL = "https://portfolio.example.org"
        let first = Task { await model.checkAddress() }
        var started = startedFirst.makeAsyncIterator()
        _ = await started.next()
        #expect(model.check == .checking)
        model.serviceURL = "https://other.example.org"
        #expect(model.check == .idle)
        resumeFirst.yield()
        await first.value
        #expect(model.check == .idle)

        // An answer still shown is taken away by an edit.
        let up = ServerViewModel(app: AppModel(environment: AppEnvironment(transport: StubTransport(), store: InMemoryStore())))
        up.serviceURL = "http://127.0.0.1:5150"
        await up.checkAddress()
        #expect(up.check == .ready)
        up.serviceURL = "http://127.0.0.1:5151"
        #expect(up.check == .idle)
    }

    @Test func settingsThatCannotBeStoredChangeNothingAndSaySo() {
        let preferences = RefusingStore()
        let app = AppModel(environment: AppEnvironment(
            transport: StubTransport(), store: InMemoryStore(), preferences: preferences))
        let model = ServerViewModel(app: app)
        model.serviceURL = "http://127.0.0.1:5150"
        preferences.refuses = true
        #expect(!model.save())
        #expect(model.saveFailed)
        #expect(model.errors.isEmpty)
        #expect(app.phase == .server)
        #expect(app.settings == nil)

        preferences.refuses = false
        #expect(model.save())
        #expect(!model.saveFailed)
        #expect(app.phase == .signIn)

        preferences.refuses = true
        app.continueWithoutSigningIn()
        #expect(app.phase == .signIn)
        #expect(app.settings?.withoutSignIn == false)
        #expect(app.signInError == Copy.serverSaveFailed.text)
        #expect(app.signInRefusals == 1)

        // Returning with unchanged settings needs no write, even when storage is still unavailable.
        app.changeServer()
        let editing = ServerViewModel(app: app)
        editing.serviceURL = "http://127.0.0.1:5151"
        #expect(!editing.save())
        #expect(app.canCancelServer)
        editing.serviceURL = "http://127.0.0.1:5150"
        #expect(editing.save())
        #expect(app.phase == .signIn)
        #expect(!editing.saveFailed)
    }

    @Test func signingInThroughTheBrowser() async throws {
        let provider = ScriptedTransport { request in
            if request.url.path().hasSuffix("openid-configuration") {
                return HTTPResponse(status: 200, body: Data(#"""
                    {"issuer":"https://id.example.org","authorization_endpoint":"https://id.example.org/auth",
                     "token_endpoint":"https://id.example.org/token"}
                    """#.utf8))
            }
            if request.url.path() == "/token" {
                return HTTPResponse(status: 200, body: Data(#"{"access_token":"tok","expires_in":300}"#.utf8))
            }
            return HTTPResponse(status: 200, body: Data("[]".utf8))
        }
        let app = AppModel(environment: AppEnvironment(transport: provider, store: InMemoryStore()))
        app.save(ServerSettings(
            serviceURL: URL(string: "https://p.example.org")!,
            oidc: OIDCSettings(issuer: "https://id.example.org", clientID: "c")))
        await app.signIn { url, scheme in
            #expect(scheme == "io.github.projectportfoliomanagement.mobile")
            let state = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems?.first { $0.name == "state" }?.value
            return URL(string: "io.github.projectportfoliomanagement.mobile:/oauth2redirect?code=c&state=\(state ?? "")")!
        }
        #expect(app.signInError == nil)
        #expect(app.phase == .ready)
        _ = try await app.client?.listPlans()
        #expect(provider.requests.last?.headers["Authorization"] == "Bearer tok")

        await app.signOut()
        #expect(app.phase == .signIn)
        #expect(app.signInNotice == Copy.signInSignedOut.text)
    }

    @Test func aCancelledSignInSaysSo() async {
        let provider = ScriptedTransport { _ in
            HTTPResponse(status: 200, body: Data(#"""
                {"issuer":"https://id.example.org","authorization_endpoint":"https://id.example.org/auth",
                 "token_endpoint":"https://id.example.org/token"}
                """#.utf8))
        }
        struct Closed: Error {}
        let app = AppModel(environment: AppEnvironment(transport: provider, store: InMemoryStore()))
        app.save(ServerSettings(
            serviceURL: URL(string: "https://p.example.org")!, oidc: OIDCSettings(issuer: "https://id.example.org", clientID: "c")))
        await app.signIn { _, _ in throw Closed() }
        #expect(app.phase == .signIn)
        #expect(app.signInError == Copy.signInErrorCancelled.text)
        #expect(app.signInRefusals == 1)
    }

    /// AU-148: signing out hides the plans at once; the provider is asked, and its page opened, after that.
    @Test func signingOutHidesThePlansBeforeTheNetworkAnswers() async throws {
        let (asked, signal) = AsyncStream<Void>.makeStream()
        let (answers, reply) = AsyncStream<Void>.makeStream()
        let provider = ScriptedTransport { _ in
            signal.yield()
            _ = await answers.first { _ in true }
            return HTTPResponse(status: 200, body: Data(#"""
                {"issuer":"https://id.example.org","authorization_endpoint":"https://id.example.org/auth",
                 "token_endpoint":"https://id.example.org/token","end_session_endpoint":"https://id.example.org/logout"}
                """#.utf8))
        }
        let store = InMemoryStore()
        try StoredValue<ServerSettings>(store: store, key: AppModel.settingsKey).save(ServerSettings(
            serviceURL: URL(string: "https://p.example.org")!, oidc: OIDCSettings(issuer: "https://id.example.org", clientID: "c")))
        try StoredValue<TokenSet>(store: store, key: AuthSession.tokensKey)
            .save(TokenSet(accessToken: "a", idToken: "i", expiresAt: .distantFuture))
        let app = AppModel(environment: AppEnvironment(transport: provider, store: store))
        #expect(app.phase == .ready)
        var opened: [URL] = []
        let signingOut = Task { await app.signOut { opened.append($0) } }
        var askedIterator = asked.makeAsyncIterator()
        _ = await askedIterator.next()
        #expect(app.phase == .signIn, "while the provider has not answered")
        #expect(app.signInNotice == Copy.signInSignedOut.text)
        #expect(try store.read(AuthSession.tokensKey) == nil)
        #expect(opened.isEmpty)
        reply.yield()
        await signingOut.value
        #expect(opened.map(\.host) == ["id.example.org"])
        #expect(opened.first?.query()?.contains("id_token_hint=i") == true)
        #expect(app.phase == .signIn)
    }

    enum RefreshInterruption: CaseIterable {
        case signOut, changeServer, signInAgain
    }

    @Test(arguments: RefreshInterruption.allCases)
    func aSupersededRefreshCannotChangeTheAccount(_ interruption: RefreshInterruption) async throws {
        let (started, signal) = AsyncStream<Void>.makeStream()
        let (responses, reply) = AsyncStream<HTTPResponse>.makeStream()
        let provider = ScriptedTransport { request in
            if request.url.path().hasSuffix("openid-configuration") {
                return HTTPResponse(status: 200, body: Data(#"""
                    {"issuer":"https://id.example.org","authorization_endpoint":"https://id.example.org/auth",
                     "token_endpoint":"https://id.example.org/token"}
                    """#.utf8))
            }
            if String(decoding: request.body ?? Data(), as: UTF8.self).contains("grant_type=refresh_token") {
                signal.yield()
                guard let response = await responses.first(where: { _ in true }) else { throw CancellationError() }
                return response
            }
            return HTTPResponse(status: 200, body: Data(#"{"access_token":"replacement","expires_in":300}"#.utf8))
        }
        let store = InMemoryStore()
        let environment = AppEnvironment(transport: provider, store: store)
        var server = ServerSettings(serviceURL: URL(string: "https://old.example.org")!,
                                    oidc: OIDCSettings(issuer: "https://id.example.org", clientID: "mobile"))
        try StoredValue<ServerSettings>(store: store, key: AppModel.settingsKey).save(server)
        let tokens = StoredValue<TokenSet>(store: store, key: AuthSession.tokensKey)
        try tokens.save(TokenSet(accessToken: "expired", refreshToken: "refresh", expiresAt: .distantPast))
        let app = AppModel(environment: environment)
        let load = Task { await PlansViewModel(app: app).load() }
        var startedIterator = started.makeAsyncIterator()
        _ = await startedIterator.next()
        switch interruption {
        case .signOut:
            await app.signOut()
        case .changeServer:
            server.serviceURL = URL(string: "https://new.example.org")!
            app.save(server)
        case .signInAgain:
            await app.signIn { url, _ in
                try Self.redirect(for: url)
            }
        }
        reply.yield(HTTPResponse(status: interruption == .signInAgain ? 400 : 200,
                                 body: Data(#"{"access_token":"obsolete","expires_in":300}"#.utf8)))
        await load.value
        #expect(tokens.load()?.accessToken == (interruption == .signInAgain ? "replacement" : nil))
        #expect(app.phase == (interruption == .signInAgain ? .ready : .signIn))
        #expect(AppModel(environment: environment).phase == app.phase)
        #expect(!provider.requests.contains { $0.url.host() == "old.example.org" })
    }

    private static func redirect(for url: URL) throws -> URL {
        let items = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems
        let state = try #require(items?.first { $0.name == "state" }?.value)
        return try #require(URL(string: "\(OIDCSettings.defaultRedirectURI)?code=new&state=\(state)"))
    }

    enum SignInPause: CaseIterable { case browser, exchange }

    @Test(arguments: SignInPause.allCases, [false, true])
    func changingServerDiscardsTheEarlierSignIn(_ pause: SignInPause, cancelEdits: Bool) async {
        let (started, signal) = AsyncStream<Void>.makeStream()
        let (release, resume) = AsyncStream<Void>.makeStream()
        let provider = ScriptedTransport { request in
            if request.url.path().hasSuffix("openid-configuration") {
                return HTTPResponse(status: 200, body: Data(#"""
                    {"issuer":"https://id.example.org","authorization_endpoint":"https://id.example.org/auth",
                     "token_endpoint":"https://id.example.org/token"}
                    """#.utf8))
            }
            if pause == .exchange {
                signal.yield()
                var iterator = release.makeAsyncIterator()
                _ = await iterator.next()
            }
            return HTTPResponse(status: 200, body: Data(#"{"access_token":"obsolete"}"#.utf8))
        }
        let environment = AppEnvironment(transport: provider, store: InMemoryStore())
        let app = AppModel(environment: environment)
        let oidc = OIDCSettings(issuer: "https://id.example.org", clientID: "mobile")
        app.save(ServerSettings(serviceURL: URL(string: "https://old.example.org")!, oidc: oidc))
        let signIn = Task {
            await app.signIn { url, _ in
                if pause == .browser {
                    signal.yield()
                    var iterator = release.makeAsyncIterator()
                    _ = await iterator.next()
                }
                return try Self.redirect(for: url)
            }
        }
        var iterator = started.makeAsyncIterator()
        _ = await iterator.next()
        if cancelEdits {
            app.changeServer()
            app.cancelServer()
        } else {
            app.save(ServerSettings(serviceURL: URL(string: "https://new.example.org")!, oidc: oidc))
        }
        resume.yield()
        await signIn.value
        #expect(app.phase == .signIn)
        #expect(!app.signingIn)
        #expect(app.signInError == nil)
        #expect(AppModel(environment: environment).phase == .signIn)
        #expect(provider.requests.filter { $0.url.path() == "/token" }.count == (pause == .exchange ? 1 : 0))
    }
}

/// A store that can be told to refuse every write, as a full or locked device does.
private final class RefusingStore: KeyValueStore, @unchecked Sendable {
    struct Refused: Error {}
    private let inner = InMemoryStore()
    private let lock = NSLock()
    private var refusing = false
    var refuses: Bool {
        get { lock.withLock { refusing } }
        set { lock.withLock { refusing = newValue } }
    }

    func read(_ key: String) throws -> Data? { try inner.read(key) }
    func write(_ data: Data, for key: String) throws {
        if refuses { throw Refused() }
        try inner.write(data, for: key)
    }
    func remove(_ key: String) throws { try inner.remove(key) }
}

/// MD-3, MA-8.4: the running app keeps the tokens and the server settings in the Keychain and nowhere a backup reads.
@Suite struct LiveStorageTests {
    @Test func theRunningAppKeepsTokensAndSettingsInTheKeychain() {
        let live = AppEnvironment.live()
        #expect(live.store is KeychainStore)
        #expect(live.preferences is KeychainStore)
        #expect(!live.isStub)
    }
}

/// MA-8.3, MD-2: a server setting a device-management service supplies wins and cannot be edited; one it does not
/// supply stays the person's. Nothing here talks to a management service.
@MainActor @Suite struct ManagedSettingsTests {
    private let stored = ServerSettings(
        serviceURL: URL(string: "https://ppm.example.org")!,
        oidc: OIDCSettings(issuer: "https://id.example.org", clientID: "ppm-mobile"))

    /// An app whose stores already hold `stored` and a token, started with `managed`.
    private func app(_ managed: ManagedSettings, saved: Bool = true) throws -> (AppModel, InMemoryStore) {
        let store = InMemoryStore()
        if saved {
            try StoredValue<ServerSettings>(store: store, key: AppModel.settingsKey).save(stored)
            try store.write(Data("tokens".utf8), for: AuthSession.tokensKey)
        }
        let environment = AppEnvironment(transport: StubTransport(), store: store, managed: managed)
        return (AppModel(environment: environment), store)
    }

    @Test func onlyAChangedServerFormSignsOut() throws {
        let (app, store) = try app(ManagedSettings(issuer: stored.oidc?.issuer))
        let session = app.sessionID
        let original = try #require(try store.read(AuthSession.tokensKey))
        app.changeServer()
        app.cancelServer()
        #expect(app.phase == .ready)
        app.changeServer()
        #expect(ServerViewModel(app: app).save())
        #expect(app.phase == .ready)
        #expect(app.sessionID == session)
        #expect(try store.read(AuthSession.tokensKey) == original)
        app.changeServer()
        let changed = ServerViewModel(app: app)
        changed.clientID = "other-client"
        #expect(changed.save())
        app.cancelServer()
        #expect(app.phase == .signIn)
        #expect(app.sessionID != session)
        #expect(try store.read(AuthSession.tokensKey) == nil)
    }

    @Test func aSuppliedValueWinsAndAnAbsentOneStaysThePersons() {
        let managed = ManagedSettings(configuration: [
            "service_url": " https://managed.example.org ", "issuer": "   ", "client_id": 7,
        ])
        #expect(managed == ManagedSettings(serviceURL: "https://managed.example.org"))
        #expect(managed.locks("serviceURL"))
        #expect(!managed.locks("issuer") && !managed.locks("clientID") && !managed.locks("redirectURI"))
        var expected = stored
        expected.serviceURL = URL(string: "https://managed.example.org")!
        #expect(managed.over(stored) == expected)
        // Nothing supplied: nothing changes, and nothing is locked.
        #expect(ManagedSettings(configuration: nil).isEmpty)
        #expect(ManagedSettings().over(stored) == stored)
        #expect(ManagedSettings().over(nil) == nil)
    }

    @Test func theValuesComeFromTheManagedConfigurationInUserDefaults() throws {
        let name = "portfolio-managed-\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: name))
        defer { defaults.removePersistentDomain(forName: name) }
        #expect(ManagedSettings.ofDevice(defaults: defaults).isEmpty)
        defaults.set(
            ["service_url": "https://managed.example.org", "client_id": "managed-client"],
            forKey: "com.apple.configuration.managed")
        #expect(
            ManagedSettings.ofDevice(defaults: defaults)
                == ManagedSettings(serviceURL: "https://managed.example.org", clientID: "managed-client"))
    }

    @Test func aFullConfigurationNeedsNoServerScreen() throws {
        let managed = ManagedSettings(
            serviceURL: "https://managed.example.org", issuer: "https://login.example.org", clientID: "managed-client")
        let (app, store) = try app(managed, saved: false)
        #expect(app.phase == .signIn)
        #expect(app.settings?.serviceURL.absoluteString == "https://managed.example.org")
        #expect(app.settings?.oidc?.issuer == "https://login.example.org")
        // Kept, so the next launch starts from it.
        #expect(StoredValue<ServerSettings>(store: store, key: AppModel.settingsKey).load() == app.settings)
    }

    @Test func aChangeOfServiceAtLaunchForgetsTheOldServicesTokens() throws {
        let (app, store) = try app(ManagedSettings(serviceURL: "https://managed.example.org"))
        #expect(app.settings?.serviceURL.absoluteString == "https://managed.example.org")
        #expect(app.settings?.oidc == stored.oidc)
        #expect(app.phase == .signIn)
        #expect(try store.read(AuthSession.tokensKey) == nil)
    }

    @Test func theSameValuesAtLaunchKeepTheSession() throws {
        let (app, store) = try app(ManagedSettings(serviceURL: "https://ppm.example.org", clientID: "ppm-mobile"))
        #expect(app.settings == stored)
        #expect(app.phase == .ready)
        #expect(try store.read(AuthSession.tokensKey) != nil)
    }

    @Test func aSuppliedAddressTheAppWouldRefuseIsNotUsed() throws {
        let (app, store) = try app(ManagedSettings(serviceURL: "http://ppm.example.org"))
        #expect(app.settings == nil)
        #expect(app.phase == .server)
        #expect(try store.read(AuthSession.tokensKey) == nil)
        let model = ServerViewModel(app: app)
        #expect(model.serviceURL == "http://ppm.example.org")
        // Said on arrival, not only after Save: the person cannot change it.
        #expect(model.errors == ["serviceURL": Copy.serverErrorNeedsHTTPS.text])
        #expect(!model.save())
        #expect(model.errors["serviceURL"] == Copy.serverErrorNeedsHTTPS.text)
    }

    @Test func aNewRedirectURIAloneKeepsTheSession() throws {
        let (app, store) = try app(ManagedSettings(redirectURI: "io.github.projectportfoliomanagement.mobile:/other"))
        #expect(app.settings?.oidc?.redirectURI == "io.github.projectportfoliomanagement.mobile:/other")
        #expect(app.phase == .ready)
        #expect(try store.read(AuthSession.tokensKey) != nil)
    }

    @Test func aLockedFieldCannotBeEditedAndIsSavedAsSupplied() throws {
        let (app, _) = try app(
            ManagedSettings(serviceURL: "https://ppm.example.org", issuer: "https://id.example.org"))
        let model = ServerViewModel(app: app)
        model.serviceURL = "https://elsewhere.example.org"
        #expect(model.serviceURL == "https://ppm.example.org")
        // The issuer field is plain state; whatever reaches it, the supplied value is what is saved.
        model.issuer = "https://evil.example.org"
        model.clientID = "another-client"
        #expect(model.save())
        #expect(app.settings?.serviceURL.absoluteString == "https://ppm.example.org")
        #expect(app.settings?.oidc?.issuer == "https://id.example.org")
        #expect(app.settings?.oidc?.clientID == "another-client")
    }
}

/// MA-3: the same refusal twice is counted twice, or the screen would not bring the second one into view.
@MainActor @Test func everySignInRefusalIsCounted() async {
    let app = AppModel(environment: .stub(start: .signIn))
    for count in 1...2 {
        await app.signIn { url, _ in url }
        #expect(app.signInError == Copy.signInNoIssuer.text)
        #expect(app.signInRefusals == count)
    }
}
