//! Targeted DB-free tests covering uncovered branches across the `domain` crate and pure
//! service helpers (`deployment_id`, `cpm`, `buffers`, `drum`, `evm`, `sandbox`, `leveling`,
//! `custom_fields`, `change_requests`, `public_roadmap`, `portfolio_resources`, `mspdi`,
//! `mspdi_batch`, `schedule_risk`, `tracker_import`, `visibility`, `fever`).

#![expect(
    clippy::too_many_lines,
    clippy::similar_names,
    reason = "grouped domain unit-coverage sweeps exercising edge branches"
)]

use project_portfolio_management::{
    buffers, change_requests, cpm, critical_chain, custom_fields, datetime::Date, deployment_id,
    drum, evm, fever, mspdi, mspdi_batch, portfolio_resources, public_roadmap, sandbox,
    schedule_risk, tracker_import, visibility,
};
use serde_json::json;
use std::collections::HashMap;
use uuid::Uuid;

fn d(y: i32, m: u32, day: u32) -> Date {
    Date::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn domain_buffers_change_requests_custom_fields_evm_and_fever_edges() {
    assert_eq!(buffers::SizeRule::RootSumSquares.name(), "root_sum_squares");
    let _ = buffers::configured_rule();

    // change_requests over-length title, description, reason, impact_summary.
    let big_title = "t".repeat(change_requests::TITLE_MAX + 1);
    let big_text = "x".repeat(change_requests::TEXT_MAX + 1);
    let probs = change_requests::problems(&change_requests::Draft {
        title: &big_title,
        kind: "scope",
        description: &big_text,
        reason: &big_text,
        impact_summary: Some(&big_text),
        impact_schedule_days: None,
        impact_cost_minor: None,
        cost_currency: None,
    });
    assert!(probs.len() >= 4, "{probs:?}");

    // custom_fields: too many options, over-length text, unknown type, bool false/invalid.
    let too_many: Vec<String> = (0..=custom_fields::MAX_OPTIONS)
        .map(|i| format!("opt{i}"))
        .collect();
    let def_probs = custom_fields::def_problems("k_one", "Label", "list", "plan", &[], &too_many);
    assert!(
        def_probs.iter().any(|p| p.contains("options")),
        "{def_probs:?}"
    );

    let txt_def = custom_fields::Def {
        key: "t".into(),
        field_type: "text".into(),
        options: vec![],
    };
    assert!(
        custom_fields::validate_value(&txt_def, &json!("a".repeat(custom_fields::MAX_TEXT + 1)))
            .is_err()
    );
    let odd_def = custom_fields::Def {
        key: "x".into(),
        field_type: "bogus".into(),
        options: vec![],
    };
    assert!(custom_fields::validate_value(&odd_def, &json!("v")).is_err());
    let bool_def = custom_fields::Def {
        key: "b".into(),
        field_type: "bool".into(),
        options: vec![],
    };
    assert!(custom_fields::matches(&bool_def, &json!(false), "false"));
    assert!(!custom_fields::matches(&bool_def, &json!(false), "maybe"));

    // evm: EAC with no actual cost (ac = None).
    let eacs = evm::eac_variants(
        100_000,
        50_000,
        None,
        Some(10_000),
        Some(10_000),
        Some(10_000),
    );
    assert!(eacs.iter().all(|e| e.eac.minor.is_none()));

    // fever: parse_lines valid + invalid, and zero-duration critical chain.
    assert!(
        fever::parse_lines(
            r#"{"green_amber":{"at_start":20,"at_end":80},"amber_red":{"at_start":40,"at_end":100}}"#
        )
        .is_some()
    );
    assert!(fever::parse_lines("not-lines").is_none());
    let _ = fever::configured_lines();
    assert!(fever::point(0, 0, 5, 10, &fever::DEFAULT_LINES).is_err());
}

#[test]
fn domain_cpm_critical_chain_drum_and_sandbox_edges() {
    assert_eq!(cpm::Kind::parse("sf"), Some(cpm::Kind::Sf));
    assert_eq!(
        cpm::ConstraintKind::parse("snlt"),
        Some(cpm::ConstraintKind::Snlt)
    );
    assert_eq!(
        cpm::ConstraintKind::parse("fnet"),
        Some(cpm::ConstraintKind::Fnet)
    );

    // CPM with SF edge, ignored edge, MFO/SNLT/FNET constraints, and start-only move.
    let (a, b, c) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
    let n1 = cpm::Node {
        pid: a,
        planned_start: Some(d(2026, 11, 2)),
        duration: Some(3),
        constraint: Some(cpm::Constraint {
            kind: cpm::ConstraintKind::Snlt,
            date: d(2026, 11, 10),
        }),
        deadline: None,
        own_calendar: None,
    };
    let n2 = cpm::Node {
        pid: b,
        planned_start: None,
        duration: Some(2),
        constraint: Some(cpm::Constraint {
            kind: cpm::ConstraintKind::Mfo,
            date: d(2026, 11, 12),
        }),
        deadline: None,
        own_calendar: None,
    };
    let n3 = cpm::Node {
        pid: c,
        planned_start: Some(d(2026, 11, 2)),
        duration: Some(2),
        constraint: Some(cpm::Constraint {
            kind: cpm::ConstraintKind::Fnet,
            date: d(2026, 11, 6),
        }),
        deadline: None,
        own_calendar: None,
    };
    let edges = vec![
        cpm::Edge {
            pid: Uuid::from_u128(10),
            pred: a,
            succ: b,
            kind: cpm::Kind::Sf,
            lag: 0,
        },
        cpm::Edge {
            pid: Uuid::from_u128(11),
            pred: a,
            succ: Uuid::from_u128(999),
            kind: cpm::Kind::Fs,
            lag: 0,
        },
    ];
    let cal = cpm::WorkCalendar::mon_fri();
    let res = cpm::analyze_with(&[n1, n2, n3], &edges, &cal, &[], cpm::Options::default()).unwrap();
    assert_eq!(res.ignored_edges, vec![Uuid::from_u128(11)]);

    // Sandbox fields_of covers every constraint kind and unscheduled-after delta.
    for ck in [
        cpm::ConstraintKind::Snlt,
        cpm::ConstraintKind::Fnet,
        cpm::ConstraintKind::Fnlt,
        cpm::ConstraintKind::Mso,
        cpm::ConstraintKind::Mfo,
    ] {
        let mut n = n1;
        n.constraint = Some(cpm::Constraint {
            kind: ck,
            date: d(2026, 11, 5),
        });
        assert!(sandbox::fields_of(&n).constraint_kind.is_some());
    }
    let after = cpm::analyze_with(
        std::slice::from_ref(&n1),
        &[],
        &cal,
        &[],
        cpm::Options::default(),
    )
    .unwrap();
    let deltas = sandbox::deltas(&res, &after);
    assert!(
        deltas
            .iter()
            .any(|dl| dl.before.is_some() && dl.after.is_none())
    );

    // critical_chain with no scheduled tasks.
    let empty_res = cpm::analyze_with(&[], &[], &cal, &[], cpm::Options::default()).unwrap();
    assert!(matches!(
        critical_chain::find(&[], &[], &empty_res, &HashMap::new(), &cal, &[]),
        critical_chain::Outcome::NoCriticalChain { .. }
    ));

    // drum: NoSlot when existing project saturates the drum across > MAX_DELAY_DAYS.
    let blocker = drum::Project {
        plan: Uuid::from_u128(1),
        name: "Blocker".into(),
        segments: vec![drum::Segment {
            start: d(2026, 1, 1),
            end: d(2031, 12, 31),
            milli_fte: 1000,
        }],
    };
    let blocked = drum::Project {
        plan: Uuid::from_u128(2),
        name: "Blocked".into(),
        segments: vec![drum::Segment {
            start: d(2026, 1, 5),
            end: d(2026, 1, 20),
            milli_fte: 1000,
        }],
    };
    let placed = drum::stagger(&[blocker, blocked], 1000, 0);
    assert!(placed.iter().any(|p| p.outcome == drum::Outcome::NoSlot));
}

#[test]
fn domain_mspdi_portfolio_roadmap_schedule_risk_tracker_visibility_and_deployment_id() {
    // mspdi_batch candidates bool false + ambiguous cross-project file name.
    assert_eq!(
        mspdi_batch::candidates("no"),
        vec![json!("no"), json!(false)]
    );
    let p_a = mspdi::parse(
        "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>Dup</Name><Tasks>\
         <Task><UID>1</UID><Name>T</Name><OutlineLevel>1</OutlineLevel></Task>\
         <Task><UID>2</UID><Name>Ext</Name><ExternalTask>1</ExternalTask><SubprojectName>Dup.mpp</SubprojectName></Task>\
         </Tasks></Project>",
    )
    .unwrap();
    let (_, _unresolved) =
        mspdi_batch::resolve_cross_links(&[("Dup".to_string(), &p_a), ("Dup".to_string(), &p_a)]);

    // portfolio_resources: Grain::parse("month") + unknown.
    assert_eq!(
        portfolio_resources::Grain::parse("month"),
        Some(portfolio_resources::Grain::Month)
    );
    assert_eq!(portfolio_resources::Grain::parse("century"), None);

    // public_roadmap: > TAGS_MAX, > DETAILS_MAX.
    let mut probs = Vec::new();
    let tags: Vec<String> = (0..=public_roadmap::TAGS_MAX)
        .map(|i| format!("t{i}"))
        .collect();
    public_roadmap::tag_problems(&tags, &mut probs);
    let details: Vec<public_roadmap::Detail> = (0..=public_roadmap::DETAILS_MAX)
        .map(|i| public_roadmap::Detail {
            text: format!("Detail {i}"),
            level: 0,
        })
        .collect();
    public_roadmap::detail_problems(&details, &mut probs);
    assert!(probs.len() >= 2, "{probs:?}");

    // schedule_risk: NothingScheduled + Cycle.
    let cal = cpm::WorkCalendar::mon_fri();
    let params = schedule_risk::Params::default();
    assert!(matches!(
        schedule_risk::simulate(&[], &[], &cal, &[], &HashMap::new(), &[], params),
        Err(schedule_risk::RunError::NothingScheduled)
    ));
    let (u1, u2) = (Uuid::from_u128(1), Uuid::from_u128(2));
    let cyc_nodes = vec![
        cpm::Node {
            pid: u1,
            planned_start: Some(d(2026, 11, 2)),
            duration: Some(2),
            constraint: None,
            deadline: None,
            own_calendar: None,
        },
        cpm::Node {
            pid: u2,
            planned_start: None,
            duration: Some(2),
            constraint: None,
            deadline: None,
            own_calendar: None,
        },
    ];
    let cyc_edges = vec![
        cpm::Edge {
            pid: Uuid::from_u128(3),
            pred: u1,
            succ: u2,
            kind: cpm::Kind::Fs,
            lag: 0,
        },
        cpm::Edge {
            pid: Uuid::from_u128(4),
            pred: u2,
            succ: u1,
            kind: cpm::Kind::Fs,
            lag: 0,
        },
    ];
    assert!(matches!(
        schedule_risk::simulate(
            &cyc_nodes,
            &cyc_edges,
            &cal,
            &[],
            &HashMap::new(),
            &[],
            params
        ),
        Err(schedule_risk::RunError::Cycle(_))
    ));

    // tracker_import: TooManyRows (> MAX_ROWS).
    let mut csv = String::from("Issue key,Summary,Status\n");
    for i in 0..=tracker_import::MAX_ROWS {
        use std::fmt::Write;
        writeln!(csv, "K-{i},Task {i},Open").unwrap();
    }
    assert!(matches!(
        tracker_import::parse(tracker_import::Source::Jira, &csv),
        Err(tracker_import::ParseError::TooManyRows)
    ));

    // visibility: negative lag_days violation check + invalid flex date.
    assert_eq!(visibility::parse_flex_date("not-a-date", false), None);
    let items = vec![
        visibility::ScheduleItem {
            pid: u1,
            start: Some(d(2026, 11, 1)),
            end: Some(d(2026, 11, 10)),
        },
        visibility::ScheduleItem {
            pid: u2,
            start: Some(d(2026, 11, 1)),
            end: Some(d(2026, 11, 15)),
        },
    ];
    let vs = visibility::violations(
        &items,
        &[visibility::ScheduleEdge {
            pid: Uuid::from_u128(5),
            predecessor: u1,
            successor: u2,
            kind: cpm::Kind::Fs,
            lag_days: -2,
        }],
    );
    assert_eq!(vs.len(), 1);

    // deployment_id safe_db_label edge forms.
    assert_eq!(
        deployment_id::safe_db_label("postgres://host:5432/"),
        "host:5432"
    );
    assert_eq!(
        deployment_id::safe_db_label("postgres:///mydb"),
        "(local)/mydb"
    );
    assert_eq!(
        deployment_id::safe_db_label("postgres:///"),
        "(unknown database)"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn domain_wave7_remaining_edge_cases() {
    use project_portfolio_management_domain::{
        artifacts, controls, critical_chain, distribution, earned_value, fever, issues, ledger,
        mspdi, mspdi_batch, openapi_more, planner, public_roadmap, tracker_import, viability,
    };

    // artifacts::Store::root
    let dir = tempfile::tempdir().unwrap();
    let store = artifacts::Store::at(dir.path().to_path_buf());
    assert_eq!(store.root(), dir.path());

    // distribution FlowType::parse & parse_intent edges
    assert_eq!(
        distribution::FlowType::parse(Some("risk")),
        distribution::FlowType::Risk
    );
    assert_eq!(
        distribution::FlowType::parse(Some("debt")),
        distribution::FlowType::Debt
    );
    assert!(distribution::parse_intent(Some("defect=2000,risk=1000")).is_some());

    // earned_value Method & DefaultMethod parsing
    assert_eq!(
        earned_value::Method::parse("zero_hundred"),
        Some(earned_value::Method::ZeroHundred)
    );
    assert_eq!(
        earned_value::DefaultMethod::parse("fifty_fifty"),
        Some(earned_value::DefaultMethod::FiftyFifty)
    );

    // fever: baseline with zero critical duration
    assert!(!fever::Absent::NoChain.reason().is_empty());

    // issues validation: blank title, overlong title, overlong text, too many label translations
    let now = project_portfolio_management_datetime::Timestamp::now();
    let long_desc = "x".repeat(issues::TEXT_MAX + 1);
    let long_title = "t".repeat(issues::TITLE_MAX + 1);
    let bad_issue = issues::Draft {
        title: "   ",
        description: Some(&long_desc),
        resolution: None,
        severity: "high",
        owner_ref: None,
        needs_resolution: false,
        raised_on: d(2026, 11, 2),
        due_date: None,
        occurred_at: None,
        detected_at: None,
        now,
    };
    assert!(issues::problems(&bad_issue).len() >= 2);
    let long_issue = issues::Draft {
        title: &long_title,
        ..bad_issue
    };
    assert!(!issues::problems(&long_issue).is_empty());
    let mut too_many_labels = std::collections::BTreeMap::new();
    for i in 0..=issues::LABELS_MAX {
        too_many_labels.insert(format!("l{i}"), "Val".to_string());
    }
    assert!(!issues::label_problems(&too_many_labels).is_empty());

    // ledger CSV escaped quotes + > MAX_ROWS
    let rows = ledger::parse("cost_code,amount_minor,currency\n\"CC\"\"1\",100,GBP\n").unwrap();
    assert_eq!(rows[0].cost_code, "CC\"1");
    let mut big_ledger = String::from("cost_code,amount_minor,currency\n");
    for i in 0..=ledger::MAX_ROWS {
        use std::fmt::Write;
        writeln!(big_ledger, "C{i},10,GBP").unwrap();
    }
    assert!(ledger::parse(&big_ledger).is_err());

    // mspdi: TooManyTasks
    let mut big_xml =
        String::from("<Project xmlns=\"http://schemas.microsoft.com/project\"><Tasks>");
    for i in 1..=(mspdi::MAX_TASKS + 1) {
        use std::fmt::Write;
        write!(
            big_xml,
            "<Task><UID>{i}</UID><Name>T{i}</Name><OutlineLevel>1</OutlineLevel></Task>"
        )
        .unwrap();
    }
    big_xml.push_str("</Tasks></Project>");
    assert!(matches!(
        mspdi::parse(&big_xml),
        Err(mspdi::ParseError::TooManyTasks)
    ));

    // openapi_more: merge into non-object + merge new method into existing path
    let mut non_obj = json!(42);
    openapi_more::merge(&mut non_obj, json!({}));
    let mut doc = json!({ "/api/ping": { "get": { "summary": "existing" } } });
    openapi_more::merge(
        &mut doc,
        json!({ "/api/ping": { "post": { "summary": "added" } } }),
    );
    assert!(doc["/api/ping"]["post"].is_object());

    // planner::day_window DST spring-forward midnight gap & fall-back midnight fold
    let sp: project_portfolio_management_datetime::Tz = "America/Sao_Paulo".parse().unwrap();
    let _gap = planner::day_window(d(2018, 11, 4), sp);
    let _fold = planner::day_window(d(2019, 2, 17), sp);

    // public_roadmap::shown_translations with non-object stored values
    let sources = std::collections::BTreeMap::from([("title", json!("Hi"))]);
    assert_eq!(
        public_roadmap::shown_translations(&json!("not-an-obj"), &sources),
        json!({})
    );
    assert_eq!(
        public_roadmap::shown_translations(&json!({ "cy": "not-an-obj" }), &sources),
        json!({})
    );

    // tracker_import: TooManyRows on final line without trailing newline (L215)
    let mut no_nl = String::from("Issue key,Summary,Status");
    for i in 0..=tracker_import::MAX_ROWS {
        use std::fmt::Write;
        write!(no_nl, "\nK-{i},Task {i},Open").unwrap();
    }
    assert!(matches!(
        tracker_import::parse(tracker_import::Source::Jira, &no_nl),
        Err(tracker_import::ParseError::TooManyRows)
    ));

    // viability: negative discounted flow (L95), i64 overflow (L173), no payback with max_payback (L185)
    let neg_disc = viability::assess(
        &[
            viability::Flow {
                period: 0,
                amount_minor: -1000,
            },
            viability::Flow {
                period: 1,
                amount_minor: -500,
            },
            viability::Flow {
                period: 2,
                amount_minor: 5000,
            },
        ],
        1000,
        Some(5),
    );
    assert_eq!(neg_disc.verdict, viability::Verdict::Viable);
    let overflow = viability::assess(
        &[
            viability::Flow {
                period: 0,
                amount_minor: -1,
            },
            viability::Flow {
                period: 0,
                amount_minor: i64::MAX,
            },
            viability::Flow {
                period: 0,
                amount_minor: i64::MAX,
            },
        ],
        0,
        None,
    );
    assert_eq!(overflow.absent, Some(viability::Absent::OutOfRange));
    let late_out = viability::assess(
        &[
            viability::Flow {
                period: 1,
                amount_minor: 5000,
            },
            viability::Flow {
                period: 2,
                amount_minor: -1000,
            },
        ],
        0,
        Some(3),
    );
    assert_eq!(late_out.verdict, viability::Verdict::TooSlow);

    // controls: AtMost Fail (L184), Equals Fail (L192), Within without tolerance Unmeasured (L202)
    assert_eq!(
        controls::compare(
            &controls::Standard {
                metric: "m".into(),
                comparator: controls::Comparator::AtMost,
                target_value: 50,
                tolerance: None,
            },
            Some(80),
        )
        .0,
        controls::Verdict::Fail
    );
    assert_eq!(
        controls::compare(
            &controls::Standard {
                metric: "m".into(),
                comparator: controls::Comparator::Equals,
                target_value: 50,
                tolerance: None,
            },
            Some(49),
        )
        .0,
        controls::Verdict::Fail
    );
    assert_eq!(
        controls::compare(
            &controls::Standard {
                metric: "m".into(),
                comparator: controls::Comparator::Within,
                target_value: 50,
                tolerance: None,
            },
            Some(50),
        )
        .0,
        controls::Verdict::Unmeasured
    );

    // critical_chain: empty / no scheduled tasks (L101-102)
    let cal = cpm::WorkCalendar::mon_fri();
    let empty_cpm = cpm::analyze(&[], &[], &cal, cpm::Options::default()).unwrap();
    let people = HashMap::from([(Uuid::from_u128(1), "person:a".to_string())]);
    assert!(matches!(
        critical_chain::find(&[], &[], &empty_cpm, &people, &cal, &[]),
        critical_chain::Outcome::NoCriticalChain { .. }
    ));

    // mspdi_batch: ambiguous cross-project file name (L235-237)
    let p_dup = mspdi::parse(
        "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>Dup</Name><Tasks>\
         <Task><UID>1</UID><Name>T1</Name><OutlineLevel>1</OutlineLevel></Task>\
         <Task><UID>2</UID><Name>T2</Name><OutlineLevel>1</OutlineLevel>\
           <PredecessorLink><PredecessorUID>1</PredecessorUID><Type>1</Type><CrossProject>1</CrossProject><CrossProjectName>Dup.mpp</CrossProjectName></PredecessorLink></Task>\
         </Tasks></Project>",
    )
    .unwrap();
    let (_, unresolved) = mspdi_batch::resolve_cross_links(&[
        ("Other".to_string(), &p_dup),
        ("Dup".to_string(), &p_dup),
        ("Dup".to_string(), &p_dup),
    ]);
    assert!(!unresolved.is_empty());
}

#[test]
fn domain_wave8_leveling_cpm_mspdi_extract_and_more() {
    use project_portfolio_management_domain::{
        buffer_management, cost_risk, cpm, critical_chain, fever, leveling, mspdi, public_roadmap,
    };

    let cal = cpm::WorkCalendar::mon_fri();
    let t1 = Uuid::from_u128(0x101);
    let t2 = Uuid::from_u128(0x102);

    // 1. leveling: hard_constraint (L402-404, L527) and MFO backward pass (cpm L511).
    let nodes = vec![
        cpm::Node {
            pid: t1,
            duration: Some(3),
            planned_start: Some(d(2026, 6, 1)),
            constraint: Some(cpm::Constraint {
                kind: cpm::ConstraintKind::Mso,
                date: d(2026, 6, 1),
            }),
            deadline: None,
            own_calendar: None,
        },
        cpm::Node {
            pid: t2,
            duration: Some(3),
            planned_start: Some(d(2026, 6, 1)),
            constraint: Some(cpm::Constraint {
                kind: cpm::ConstraintKind::Mfo,
                date: d(2026, 6, 5),
            }),
            deadline: None,
            own_calendar: None,
        },
    ];
    let demands = vec![
        leveling::Demand {
            pid: t1,
            person: "person:a".into(),
            percent: 100,
            movable: true,
        },
        leveling::Demand {
            pid: t2,
            person: "person:a".into(),
            percent: 100,
            movable: true,
        },
    ];
    let resources = HashMap::new();
    let prop = leveling::propose(
        &leveling::Input {
            nodes: &nodes,
            edges: &[],
            calendar: &cal,
            own: &[],
            demands: &demands,
            resources: &resources,
        },
        leveling::Params {
            allow_critical: true,
        },
    )
    .unwrap();
    assert!(
        prop.unresolved
            .iter()
            .any(|u| u.reason == Some("hard_constraint")),
        "{prop:?}"
    );

    // 2. cpm::diff with only start moving (L852).
    let before = cpm::analyze(
        &[cpm::Node {
            pid: t1,
            duration: Some(4),
            planned_start: Some(d(2026, 6, 1)),
            constraint: None,
            deadline: None,
            own_calendar: None,
        }],
        &[],
        &cal,
        cpm::Options::default(),
    )
    .unwrap();
    let after = cpm::analyze(
        &[cpm::Node {
            pid: t1,
            duration: Some(3),
            planned_start: Some(d(2026, 6, 2)),
            constraint: None,
            deadline: None,
            own_calendar: None,
        }],
        &[],
        &cal,
        cpm::Options::default(),
    )
    .unwrap();
    let diff = cpm::diff(&before, &after);
    assert!(diff.iter().any(|m| m.moved == "start"), "{diff:?}");

    // 3. critical_chain: non-empty nodes with no scheduled tasks -> no_scheduled_tasks (L172-174).
    let unsched_nodes = vec![cpm::Node {
        pid: t1,
        duration: None,
        planned_start: None,
        constraint: None,
        deadline: None,
        own_calendar: None,
    }];
    let unsched_cpm = cpm::analyze(&unsched_nodes, &[], &cal, cpm::Options::default()).unwrap();
    let people = HashMap::from([(t1, "person:a".to_string())]);
    assert!(matches!(
        critical_chain::find(&unsched_nodes, &[], &unsched_cpm, &people, &cal, &[]),
        critical_chain::Outcome::NoCriticalChain {
            reason: "no_scheduled_tasks"
        }
    ));

    // 4. mspdi::parse TooManyTasks (L666).
    let mut xml = String::from("<Project xmlns=\"http://schemas.microsoft.com/project\"><Tasks>");
    for i in 1..=(mspdi::MAX_TASKS + 2) {
        use std::fmt::Write as _;
        let _ = write!(xml, "<Task><UID>{i}</UID><Name>T{i}</Name></Task>");
    }
    xml.push_str("</Tasks></Project>");
    assert!(matches!(
        mspdi::parse(&xml),
        Err(mspdi::ParseError::TooManyTasks)
    ));

    // 5. public_roadmap::shown_translations with non-string inner & non-object outer (L339-346).
    let sources = std::collections::BTreeMap::from([("title", serde_json::json!("Title"))]);
    let shown = public_roadmap::shown_translations(
        &serde_json::json!({
            "cy": { "title": "Teitl", "count": 42 },
            "fr": "not-an-object"
        }),
        &sources,
    );
    assert!(shown.is_object());

    // 6. buffer_management::read with zero project buffer -> no_point: Some(_) (L102-105).
    let reading = buffer_management::read(
        &buffer_management::Spec {
            key: "project".into(),
            days: Some(0),
            tasks: vec![(t1, 10)],
            planned_finish: d(2026, 6, 15),
        },
        &std::collections::HashSet::new(),
        Some(d(2026, 6, 15)),
        &cal,
        &fever::DEFAULT_LINES,
    );
    assert!(reading.no_point.is_some());

    // 7. cost_risk::simulate TooMuchWork (L260-262).
    let lines: Vec<cost_risk::Line> = (0..1000)
        .map(|i| cost_risk::Line {
            pid: Uuid::from_u128(i + 1),
            plan: t1,
            currency: "GBP".into(),
            actual: 0,
            likely: 1_000,
            low: Some(900),
            high: Some(1_200),
        })
        .collect();
    assert!(matches!(
        cost_risk::simulate(
            &lines,
            &[],
            cost_risk::Params {
                iterations: 50_000,
                ..cost_risk::Params::default()
            },
        ),
        Err(cost_risk::RunError::TooMuchWork(_))
    ));
}
