// The stub the UI tests run against answers in the service's shapes, through the real client.

import Foundation
import PortfolioAPI
import PortfolioStub
import Testing

@Suite struct StubServiceTests {
    let client = PortfolioClient(baseURL: URL(string: "http://127.0.0.1:5150")!, transport: StubTransport())

    @Test func listsTopLevelPlansAndChildren() async throws {
        #expect(try await client.listPlans().plans.map(\.name) == ["Harbour redevelopment", "Library digitisation"])
        #expect(try await client.listPlans(parent: StubFixtures.harbourPID).plans.map(\.name) == ["Quay wall survey"])
    }

    @Test func searches() async throws {
        #expect(try await client.searchPlans("quay").plans.map(\.pid) == [StubFixtures.quayPID])
    }

    /// AU-277: the service's search has no prefix query, so the stub has none either.
    @Test(arguments: [("harb", false), ("arbour", false), ("HARBOUR", true), ("harb redevelopment", true)])
    func aSearchFindsWholeWordsOnly(query: String, found: Bool) async throws {
        let pids = try await client.searchPlans(query).plans.map(\.pid)
        #expect(pids.contains(StubFixtures.harbourPID) == found)
    }

    @Test func movesATask() async throws {
        let moved = try await client.moveTask(planPID: StubFixtures.harbourPID, taskPID: StubFixtures.surveyTaskPID, to: .done)
        #expect(moved.status == .done)
        let list = try await client.tasks(planPID: StubFixtures.harbourPID)
        #expect(list.tasks.first { $0.pid == StubFixtures.surveyTaskPID }?.status == .done)
    }

    @Test func createsAndRefuses() async throws {
        let ref = try await client.createPlan(NewPlan(name: "Ferry timetable"), idempotencyKey: "k-1")
        #expect(try await client.plan(ref.pid).name == "Ferry timetable")
        await #expect(throws: APIError.conflict(detail: "a plan with this name already exists")) {
            try await client.createPlan(NewPlan(name: "ferry timetable"), idempotencyKey: "k-2")
        }
        await #expect(throws: APIError.validation([Problem(field: "name", message: "name is required")])) {
            try await client.createPlan(NewPlan(name: "  "), idempotencyKey: "k-3")
        }
        await #expect(throws: APIError.notFound) { try await client.plan("nope") }
    }
}
