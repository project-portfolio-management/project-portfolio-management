// MD-1 / MA-8.1: tablet split-view navigation state preserves selection and child-plan drill-down across size-class changes.

import PortfolioAPI
@testable import PortfolioUI
import Testing

@Suite struct TabletLayoutTests {
    private let alpha = PlanRef(pid: "p1", name: "Alpha")
    private let beta = PlanRef(pid: "p2", name: "Beta")
    private let child = PlanRef(pid: "c1", name: "Alpha child")

    @Test func regularSelectionSwapsDetailAndClearsChildPath() {
        var nav = PlansNavigationState()
        nav.selectPlan(alpha, isRegular: true)
        nav.path.append(.plan(child))
        #expect(nav.selected == alpha)
        #expect(nav.path == [.plan(child)])

        nav.selectPlan(beta, isRegular: true)
        #expect(nav.selected == beta)
        #expect(nav.path.isEmpty)
    }

    @Test func compactToRegularAndBackPreservesSelectionAndChildStack() {
        var nav = PlansNavigationState()
        nav.selectPlan(alpha, isRegular: false)
        nav.path.append(.plan(child))
        #expect(nav.selected == nil)
        #expect(nav.path == [.plan(alpha), .plan(child)])

        // Expanding to regular width (e.g. leaving iPad Slide Over) promotes top-level plan to selected.
        nav.adapt(toRegular: true)
        #expect(nav.selected == alpha)
        #expect(nav.path == [.plan(child)])

        // Shrinking back to compact width puts selected back at the root of the NavigationStack path.
        nav.adapt(toRegular: false)
        #expect(nav.selected == nil)
        #expect(nav.path == [.plan(alpha), .plan(child)])
    }

    @Test func openCreatedUsesSelectedInRegularAndPathInCompact() {
        var regular = PlansNavigationState()
        regular.openCreated(beta, isRegular: true)
        #expect(regular.selected == beta)
        #expect(regular.path.isEmpty)

        var compact = PlansNavigationState()
        compact.openCreated(beta, isRegular: false)
        #expect(compact.selected == nil)
        #expect(compact.path == [.plan(beta)])
    }
}
