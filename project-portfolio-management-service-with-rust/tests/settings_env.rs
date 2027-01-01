//! The domain settings read from the environment, each by its own name (OA-7). The domain crate's unit tests check
//! how each value is parsed and what an unset setting gives; only a test in its own process may set one, so this
//! module checks the names. DB-free.

use project_portfolio_management::{
    cutover, deescalation, deployment_moves, effort, financial_year, modules, phase_entry,
    register_completeness, start_control, working_time,
};

#[test]
fn each_domain_setting_is_read_from_its_own_variable() {
    axa_test::own_process!();
    let one_module = modules::all_keys().into_iter().next().unwrap();
    // SAFETY: `own_process!` runs this test alone in a fresh process, so no other thread reads the environment.
    unsafe {
        for (name, value) in [
            (
                "PROJECT_PORTFOLIO_MANAGEMENT_FINANCIAL_YEAR_START_MONTH",
                "4",
            ),
            (
                "PROJECT_PORTFOLIO_MANAGEMENT_SUPPRESSION_FLOOR_MINUTES",
                "960",
            ),
            ("PROJECT_PORTFOLIO_MANAGEMENT_MIN_GROUP_PEOPLE", "7"),
            ("PROJECT_PORTFOLIO_MANAGEMENT_DEESCALATION_QUARTERS", "3"),
            ("PROJECT_PORTFOLIO_MANAGEMENT_CUTOVER_COSIGNERS", "dpo"),
            (
                "PROJECT_PORTFOLIO_MANAGEMENT_PHASE_ENTRY_COSIGNERS",
                "qa_lead",
            ),
            ("PROJECT_PORTFOLIO_MANAGEMENT_REGISTER_REQUIRED", "yes"),
            ("PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT", "12"),
            ("PROJECT_PORTFOLIO_MANAGEMENT_MINUTES_PER_DAY", "450"),
            (
                "PROJECT_PORTFOLIO_MANAGEMENT_DEFAULT_WORKING_WEEK",
                "0111110",
            ),
            (
                "PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_APPROVER",
                "role:cso",
            ),
        ] {
            std::env::set_var(name, value);
        }
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_DEFAULT_MODULES", &one_module);
    }
    assert_eq!(financial_year::start_month(), 4);
    assert_eq!(effort::floor_minutes(), 960);
    assert_eq!(effort::min_group_people(), 7);
    assert_eq!(deescalation::required_quarters(), (3, false));
    assert_eq!(cutover::required_roles(), ["dpo"]);
    assert_eq!(phase_entry::required_roles(), ["qa_lead"]);
    assert!(register_completeness::enforced());
    assert_eq!(start_control::limit(), (Some(12), false));
    assert_eq!(working_time::minutes_per_day(), 450);
    assert_eq!(working_time::working_week(), "0111110");
    assert_eq!(
        deployment_moves::default_approver().as_deref(),
        Some("role:cso")
    );
    assert_eq!(
        modules::deployment_default()
            .into_iter()
            .collect::<Vec<_>>(),
        [one_module]
    );
}
