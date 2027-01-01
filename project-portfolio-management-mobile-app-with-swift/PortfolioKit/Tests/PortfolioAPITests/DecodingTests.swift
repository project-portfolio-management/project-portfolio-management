// MA-6: decoding each answer, including a `{"Custom": …}` status and a field the app does not know.

import Foundation
import PortfolioAPI
import PortfolioStub
import Testing

@Suite struct DecodingTests {
    func client(_ body: String, status: Int = 200) -> (PortfolioClient, ScriptedTransport) {
        let transport = ScriptedTransport(status: status, json: body)
        return (PortfolioClient(baseURL: base, transport: transport), transport)
    }

    @Test func planRefsIgnoreUnknownFields() async throws {
        let (client, _) = client(#"[{"pid":"a","name":"Harbour","kind":"Program","new":1},{"pid":"b","name":"Quay"}]"#)
        let refs = try await client.listPlans()
        #expect(refs.plans == [PlanRef(pid: "a", name: "Harbour"), PlanRef(pid: "b", name: "Quay")])
    }

    @Test func searchAnswersRefs() async throws {
        let (client, transport) = client(#"[{"pid":"a","name":"Harbour"}]"#)
        #expect(try await client.searchPlans("harb").plans == [PlanRef(pid: "a", name: "Harbour")])
        #expect(transport.requests.first?.path == "/api/plans/search")
    }

    @Test func aPlanWithACustomStatusAndAnUnknownField() async throws {
        let (client, _) = client(
            #"""
            {"name":"Quay wall survey","kind":"Project","status":{"Custom":"Awaiting funding"},
             "code":"Q-1","owner_org_name":"Port","lead_ref":"person:1","parent_ref":"p-0",
             "start_date":"2026-03-02","target_date":null,"goals":[{"title":"g"}],
             "identifiers":[{"scheme":{"Custom":"x"},"value":"1"}],"from_a_newer_service":{"a":[1,2]}}
            """#)
        let plan = try await client.plan("p")
        #expect(plan.name == "Quay wall survey")
        #expect(plan.kind == .project)
        #expect(plan.status == .custom("Awaiting funding"))
        #expect(plan.code == "Q-1")
        #expect(plan.ownerOrgName == "Port")
        #expect(plan.parentRef == "p-0")
        #expect(plan.startDate?.day == CalendarDate(year: 2026, month: 3, day: 2))
        #expect(plan.targetDate == nil)
    }

    @Test func theMinimalPlanIsAName() async throws {
        let (client, _) = client(#"{"name":"Bare"}"#)
        let plan = try await client.plan("p")
        #expect(plan.name == "Bare")
        #expect(plan.status == nil && plan.kind == nil && plan.keywords.isEmpty)
    }

    @Test(arguments: [
        ("\"Proposed\"", PlanStatus.proposed), ("\"Active\"", .active), ("\"OnHold\"", .onHold),
        ("\"Completed\"", .completed), ("\"Cancelled\"", .cancelled), ("{\"Custom\":\"Paused\"}", .custom("Paused")),
        ("\"Archived\"", .other("Archived")),
    ])
    func everyPlanStatus(wire: String, status: PlanStatus) throws {
        let decoded = try JSONDecoder().decode(PlanStatus.self, from: Data(wire.utf8))
        #expect(decoded == status)
        #expect(String(decoding: try JSONEncoder().encode(decoded), as: UTF8.self) == wire)
    }

    @Test func anUnknownKindIsKeptByItsText() throws {
        #expect(try JSONDecoder().decode(PlanKind.self, from: Data("\"Initiative\"".utf8)) == .other("Initiative"))
        #expect(try JSONDecoder().decode(PlanKind.self, from: Data("\"Pathway\"".utf8)) == .pathway)
    }

    @Test func tasksWithAnUnknownFieldAndAWorkflowStatus() async throws {
        let (client, _) = client(
            #"""
            {"tasks":[
              {"pid":"t1","title":"Survey","description":null,"status":"todo","assignee_ref":null,"points":3,
               "due_date":"2026-12-04","blocked_days":null,"sprint_pid":null,"created_at":"2026-01-12T09:00:00Z",
               "status_changed_at":"2026-01-12T09:00:00Z","done_at":null,"flow_type":"feature","whatever":true},
              {"pid":"t2","title":"Wait","description":"d","status":"blocked","assignee_ref":"person:1","points":null,
               "due_date":null,"blocked_days":4},
              {"pid":"t3","title":"QA","status":"qa_signoff"}
            ],"counts":{"todo":1},"total":3,"truncated":false}
            """#)
        let list = try await client.tasks(planPID: "p")
        #expect(list.total == 3)
        #expect(list.truncated == false)
        #expect(list.tasks.map(\.status) == [.todo, .blocked, .other("qa_signoff")])
        #expect(list.tasks[0].points == 3)
        #expect(list.tasks[0].dueDate == CalendarDate(iso: "2026-12-04"))
        #expect(list.tasks[1].blockedDays == 4)
        #expect(list.tasks[1].assigneeRef == "person:1")
    }

    @Test func theMoveAnswersTheTask() async throws {
        let (client, transport) = client(#"{"pid":"t1","title":"Survey","status":"done","done_at":"2026-11-23T10:00:00Z"}"#)
        let task = try await client.moveTask(planPID: "p", taskPID: "t1", to: .done)
        #expect(task.status == .done)
        #expect(transport.requests.first?.method == .patch)
    }

    @Test func theCreateAnswersARef() async throws {
        let (client, transport) = client(#"{"pid":"new","name":"Harbour"}"#, status: 201)
        #expect(try await client.createPlan(NewPlan(name: "Harbour"), idempotencyKey: "k") == PlanRef(pid: "new", name: "Harbour"))
        #expect(transport.requests.first?.method == .post)
    }

    @Test func theReadinessCheckReadsOk() async throws {
        let (ready, _) = client(#"{"ok":true}"#)
        #expect(try await ready.checkReady())
        let (other, _) = client("")
        #expect(try await other.checkReady() == false)
    }

    @Test func aBodyOfTheWrongShapeIsAnInvalidResponse() async {
        let (client, _) = client(#"{"plans":[]}"#)
        await #expect(throws: APIError.unexpected(status: 200, detail: nil)) { try await client.listPlans() }
    }

    /// AU-150: `Link: rel="next"` on a list of plans says that more follow.
    @Test(arguments: [
        (#"<https://p.example.org/api/plans?cursor=c>; rel="next""#, true),
        (#"<https://p.example.org/api/plans>; rel="prev", <https://p.example.org/api/plans?cursor=c>; rel=next"#, true),
        (#"<https://p.example.org/api/plans?rel=next>; rel="prev""#, false),
        (nil, false),
    ] as [(String?, Bool)])
    func aListOfPlansSaysWhenMoreFollow(link: String?, more: Bool) async throws {
        let transport = ScriptedTransport { _ in
            HTTPResponse(status: 200, headers: link.map { ["link": $0] } ?? [:], body: Data("[]".utf8))
        }
        let client = PortfolioClient(baseURL: URL(string: "https://p.example.org")!, transport: transport)
        #expect(try await client.listPlans().more == more)
        #expect(try await client.listPlans(parent: "a").more == more)
        #expect(try await client.searchPlans("a").more == more)
    }

    /// A task's due date is a date to the service, so a malformed one is still refused. A plan's dates are free text
    /// and are not (AU-18, below).
    @Test func aMalformedDateIsAnInvalidResponse() async {
        let (client, _) = client(#"{"tasks":[{"pid":"t","title":"x","status":"todo","due_date":"2026-02-30"}]}"#)
        await #expect(throws: APIError.unexpected(status: 200, detail: nil)) { try await client.tasks(planPID: "p") }
    }

    /// The control for the test above: the same body with a real date is read, so the date is what was refused.
    @Test func theSameTaskWithARealDateIsRead() async throws {
        let (client, _) = client(#"{"tasks":[{"pid":"t","title":"x","status":"todo","due_date":"2026-02-28"}]}"#)
        #expect(try await client.tasks(planPID: "p").tasks.first?.dueDate?.iso == "2026-02-28")
    }
}

@Suite struct CalendarDateTests {
    @Test(arguments: ["2026-01-12", "0001-01-01", "9999-12-31", "2024-02-29"])
    func roundTrips(iso: String) throws {
        #expect(try #require(CalendarDate(iso: iso)).iso == iso)
    }

    @Test(arguments: ["2026-1-12", "2026-02-30", "2025-02-29", "20260112", "2026-01-12T00:00:00Z", "", "２０２６-01-12"])
    func refuses(iso: String) {
        #expect(CalendarDate(iso: iso) == nil)
    }

    @Test func isShownInTheLocaleWithoutMovingTheDay() {
        let date = CalendarDate(iso: "2026-01-01")!
        // The first of January stays the first whatever the device's zone: the date is never an instant.
        #expect(date.formatted(locale: Locale(identifier: "en_US")) == "Jan 1, 2026")
        #expect(date.formatted(locale: Locale(identifier: "en_GB")) == "1 Jan 2026")
        let saved = NSTimeZone.default
        defer { NSTimeZone.default = saved }
        for zone in ["Pacific/Honolulu", "Pacific/Kiritimati", "UTC"] {
            NSTimeZone.default = TimeZone(identifier: zone)!
            #expect(date.formatted(locale: Locale(identifier: "en_US")) == "Jan 1, 2026", "in \(zone)")
        }
    }

    @Test func aPickedDateIsReadInThePickersCalendar() {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = TimeZone(identifier: "Pacific/Kiritimati")!
        let lateEvening = calendar.date(from: DateComponents(year: 2026, month: 3, day: 1, hour: 23, minute: 30))!
        #expect(CalendarDate(pickedDate: lateEvening, calendar: calendar).iso == "2026-03-01")
    }

    /// AU-18: a stored plan date may be partial or unreadable; the plan is still read.
    @Test(arguments: ["2026", "2026-12", "2026-12-03", "next spring", "2026-02-29", ""])
    func aPlanDateOfAnyPrecisionIsRead(text: String) throws {
        let json = #"{"name":"Ferry","start_date":"\#(text)","target_date":"\#(text)"}"#
        let plan = try JSONDecoder().decode(Plan.self, from: Data(json.utf8))
        #expect(plan.name == "Ferry")
        let stored = text.isEmpty ? nil : text
        #expect(plan.startDate?.text == stored)
        #expect(plan.targetDate?.text == stored)
        // Only a full, real date is formatted; anything else is shown as stored.
        let english = Locale(identifier: "en_GB")
        #expect(plan.startDate?.formatted(locale: english) == (text == "2026-12-03" ? "3 Dec 2026" : stored))
    }

    /// AU-17: the wire date is Gregorian whatever calendar the device shows, in that calendar's time zone.
    @Test(arguments: [Calendar.Identifier.gregorian, .buddhist, .japanese, .republicOfChina, .persian, .hebrew])
    func aPickedDateIsSentInTheGregorianCalendar(identifier: Calendar.Identifier) {
        var gregorian = Calendar(identifier: .gregorian)
        gregorian.timeZone = TimeZone(identifier: "Pacific/Kiritimati")!
        var device = Calendar(identifier: identifier)
        device.timeZone = gregorian.timeZone
        for (parts, wire) in [
            (DateComponents(year: 2026, month: 12, day: 3, hour: 12), "2026-12-03"),
            (DateComponents(year: 2026, month: 12, day: 3, hour: 0, minute: 5), "2026-12-03"),
            (DateComponents(year: 2026, month: 12, day: 3, hour: 23, minute: 55), "2026-12-03"),
        ] {
            let picked = gregorian.date(from: parts)!
            #expect(CalendarDate(pickedDate: picked, calendar: device).iso == wire)
        }
    }
}
