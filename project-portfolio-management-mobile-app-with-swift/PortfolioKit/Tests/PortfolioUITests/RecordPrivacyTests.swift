// MA-8.8: record text never reaches the key-value stores or UserDefaults, and sign-out clears in-memory session state.

import Foundation
import PortfolioAPI
import PortfolioAuth
import PortfolioStub
@testable import PortfolioUI
import Testing
import os

/// Wraps `InMemoryStore` and records every key/value ever written so a privacy test sees writes under any key.
private final class RecordingStore: KeyValueStore, @unchecked Sendable {
    private let inner = InMemoryStore()
    private let writes = OSAllocatedUnfairLock<[(key: String, value: Data)]>(initialState: [])

    var recorded: [(key: String, value: Data)] {
        writes.withLock { $0 }
    }

    func read(_ key: String) throws -> Data? { try inner.read(key) }
    func write(_ data: Data, for key: String) throws {
        writes.withLock { $0.append((key: key, value: data)) }
        try inner.write(data, for: key)
    }
    func remove(_ key: String) throws { try inner.remove(key) }
}

@MainActor @Suite struct RecordPrivacyTests {
    @Test func canaryRecordTextNeverReachesStoresOrUserDefaults() async {
        let planCanary = "PPM_MA88_CANARY_PLAN_9F2A"
        let draftCanary = "PPM_MA88_CANARY_DRAFT_3B8D"
        let store = RecordingStore()
        let prefs = RecordingStore()
        let settings = ServerSettings(serviceURL: AppEnvironment.stubURL, oidc: nil, withoutSignIn: true)
        try? StoredValue<ServerSettings>(store: prefs, key: AppModel.settingsKey).save(settings)

        let service = StubService()
        let env = AppEnvironment(transport: StubTransport(service: service), store: store, preferences: prefs, isStub: true)
        let app = AppModel(environment: env)

        // Create a plan with a distinctive canary name, list plans, open it, and type a draft.
        let creator = NewPlanViewModel(app: app)
        creator.name = planCanary
        let created = await creator.submit()
        #expect(created != nil)

        let plans = PlansViewModel(app: app)
        await plans.load()
        if let created {
            let detail = PlanViewModel(ref: created, app: app)
            await detail.load()
        }

        let secondDraft = NewPlanViewModel(app: app)
        secondDraft.name = draftCanary

        // Check every write to either store (under any key) and UserDefaults holds no canary string.
        let allWrites = store.recorded + prefs.recorded
        let defaultsDump = String(describing: UserDefaults.standard.dictionaryRepresentation())
        for candidate in [planCanary, draftCanary] {
            for entry in allWrites {
                #expect(!entry.key.contains(candidate))
                if let text = String(data: entry.value, encoding: .utf8) {
                    #expect(!text.contains(candidate))
                }
            }
            #expect(!defaultsDump.contains(candidate))
        }
    }

    @Test func signOutClearsInMemoryMovesAndRotatesSessionID() async {
        let store = InMemoryStore()
        let settings = ServerSettings(serviceURL: AppEnvironment.stubURL, oidc: nil, withoutSignIn: true)
        try? StoredValue<ServerSettings>(store: store, key: AppModel.settingsKey).save(settings)
        let env = AppEnvironment(transport: StubTransport(), store: store, isStub: true)
        let app = AppModel(environment: env)
        #expect(app.phase == .ready)

        let beforeID = app.sessionID
        app.moves["p1"] = AppModel.PlanMoves(running: ["t1"], refusals: [], refused: 1)
        app.saidRefusals["p1"] = 1

        await app.signOut { _ in }
        #expect(app.phase == .signIn)
        #expect(app.moves.isEmpty)
        #expect(app.saidRefusals.isEmpty)
        #expect(app.sessionID != beforeID)
    }
}
