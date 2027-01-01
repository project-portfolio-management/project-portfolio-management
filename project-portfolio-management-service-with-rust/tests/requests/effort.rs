//! Request tests for **recorded effort** (FR-28) and **utilization**
//! (FR-35), including per person.
//!
//! The load-bearing test here is
//! [`someone_on_leave_reports_null_not_zero_percent`]: leave leaves the
//! denominator rather than sitting in it, so a person absent for the
//! whole window is *unavailable*, not *idle*. Reporting 0% there would
//! be the most defamatory number this service could publish, and it is
//! the obligation most easily lost in a refactor.
//!
//! There is deliberately **no test asserting a per-person cycle time**,
//! because no endpoint serves one: the 2026-08-25 decision narrowed the
//! family refusal to utilization alone.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

macro_rules! create_plan {
    ($request:expr, $name:expr) => {{
        let created: Value = $request
            .post("/api/plans")
            .json(&json!({ "name": $name }))
            .await
            .json();
        created["pid"].as_str().expect("plan pid").to_string()
    }};
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Effort rolls up per plan, task and assignee, and every roll-up is
// labelled **asserted** — it is typed by a person, unlike a transition
// timestamp. Uncategorized effort stays visible rather than being
// folded into `opex`, which would flatter the capitalizable share.
async fn effort_rolls_up_and_is_labelled_asserted() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = create_plan!(request, "Effort plan");
        for (actor, minutes, category) in [
            (
                "person:aaaaaaaa-0000-0000-0000-000000000001",
                120,
                Some("capex"),
            ),
            (
                "person:aaaaaaaa-0000-0000-0000-000000000001",
                60,
                Some("opex"),
            ),
            ("person:aaaaaaaa-0000-0000-0000-000000000002", 30, None),
        ] {
            let body = category.map_or_else(
                || json!({ "actor_ref": actor, "spent_on": "2026-08-20", "minutes": minutes }),
                |c| {
                    json!({ "actor_ref": actor, "spent_on": "2026-08-20",
                            "minutes": minutes, "category": c, "billable": true })
                },
            );
            let created = request
                .post(&format!("/api/plans/{plan}/time-entries"))
                .json(&body)
                .await;
            assert_eq!(created.status_code(), 200);
        }

        let rollup: Value = request
            .get(&format!("/api/plans/{plan}/effort"))
            .await
            .json();
        assert_eq!(rollup["plan"]["minutes"], 210);
        assert_eq!(rollup["plan"]["capex_minutes"], 120);
        assert_eq!(rollup["plan"]["opex_minutes"], 60);
        assert_eq!(
            rollup["plan"]["unclassified_minutes"], 30,
            "uncategorized effort must stay visible"
        );
        assert_eq!(rollup["plan"]["asserted"], true);
        assert_eq!(
            rollup["by_assignee"].as_array().expect("by_assignee").len(),
            2
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// A day cannot hold more than 1440 minutes, and an actor must be a real
// EntityRef. Both are refused at write rather than producing a roll-up
// nobody can reconcile.
async fn an_impossible_entry_is_refused() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = create_plan!(request, "Refusal plan");
        let too_long = request
            .post(&format!("/api/plans/{plan}/time-entries"))
            .json(&json!({
                "actor_ref": "person:aaaaaaaa-0000-0000-0000-000000000001",
                "spent_on": "2026-08-20", "minutes": 2_000
            }))
            .await;
        assert_eq!(too_long.status_code(), 422);

        let bad_actor = request
            .post(&format!("/api/plans/{plan}/time-entries"))
            .json(&json!({
                "actor_ref": "someone", "spent_on": "2026-08-20", "minutes": 60
            }))
            .await;
        assert_eq!(bad_actor.status_code(), 422);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// **The obligation-2 test.** Somebody on leave for the whole window
// reports `null` with a reason, **never 0%** — leave is absence of
// capacity, not failure to use it. And the figure always ships its own
// denominator, so nobody has to assume it was 100%.
async fn someone_on_leave_reports_null_not_zero_percent() {
    super::isolate_search_index();
    // Relative to "now", not a fixed calendar date: the read side is
    // `window_days=28` from the moment of the request, so a hardcoded
    // `spent_on` ages out of the window and the test starts failing on
    // whatever date is more than 28 calendar days past it — found 2026-09-18,
    // when a `spent_on` written for an August run finally aged out.
    let today = project_portfolio_management::datetime::Timestamp::now().date_naive();
    let spent_on = (today
        .checked_sub_signed(project_portfolio_management::datetime::Duration::days(5))
        .unwrap())
    .to_string();
    let leave_starts_on = (today
        .checked_sub_signed(project_portfolio_management::datetime::Duration::days(90))
        .unwrap())
    .to_string();
    let leave_ends_on = (today
        .checked_add_signed(project_portfolio_management::datetime::Duration::days(90))
        .unwrap())
    .to_string();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = create_plan!(request, "Utilization plan");
        let worker = "person:bbbbbbbb-0000-0000-0000-000000000001";
        let absent = "person:bbbbbbbb-0000-0000-0000-000000000002";

        // A generous declared capacity, so the suppression floor is
        // cleared and the *reason* under test is leave, not smallness.
        let declared = request
            .post("/api/working-time")
            .json(&json!({ "minutes_per_day": 480, "working_days_per_week": 5 }))
            .await;
        assert_eq!(declared.status_code(), 200);

        request
            .post(&format!("/api/plans/{plan}/time-entries"))
            .json(&json!({
                "actor_ref": worker, "spent_on": spent_on, "minutes": 480
            }))
            .await;

        // The absent person has no effort rows at all.
        let leave = request
            .post("/api/non-working")
            .json(&json!({
                "person_ref": absent, "starts_on": leave_starts_on,
                "ends_on": leave_ends_on, "kind": "leave"
            }))
            .await;
        assert_eq!(leave.status_code(), 200);

        let view: Value = request
            .get("/api/capacity/utilization?by=person&window_days=28")
            .await
            .json();
        let rows = view["utilization"].as_array().expect("utilization rows");

        let absentee = rows
            .iter()
            .find(|r| r["actor_ref"] == absent)
            .expect("a person on leave must still be reported, not silently absent");
        assert!(
            absentee["basis_points"].is_null(),
            "leave must never read as 0% utilization"
        );
        assert_eq!(absentee["unavailable"], "all_non_working");
        assert_eq!(
            absentee["available_minutes"], 0,
            "leave left the denominator"
        );
        assert!(absentee["declared_minutes"].as_i64().unwrap_or(0) > 0);

        let present = rows
            .iter()
            .find(|r| r["actor_ref"] == worker)
            .expect("the working person is reported");
        // The figure always ships its own working.
        assert_eq!(present["effort_minutes"], 480);
        assert!(present["available_minutes"].as_i64().unwrap_or(0) > 0);
        assert_eq!(present["asserted"], true);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// With no declared capacity at all the denominator is **unknown**, which
// is a different answer from zero and from being on leave — so it has
// its own reason.
async fn no_declared_capacity_is_not_zero_utilization() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let view: Value = request
            .get("/api/capacity/utilization?by=team&window_days=28")
            .await
            .json();
        let utilization = &view["utilization"];
        assert!(utilization["basis_points"].is_null());
        assert!(
            utilization["unavailable"] == "no_declared_capacity"
                || utilization["unavailable"] == "all_non_working"
                || utilization["unavailable"] == "small_group",
            "an unknown denominator is never reported as 0%"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// **Small-cell suppression.** A team figure over fewer than five people is
// withheld whole (no figure, and no numerator or denominator to make one
// from); the fifth person makes it reportable. The per-person view is the
// owner's carve-out and is not suppressed at any size.
async fn a_team_under_five_is_withheld_and_a_team_of_five_is_reported() {
    super::isolate_search_index();
    let today = project_portfolio_management::datetime::Timestamp::now().date_naive();
    let spent_on = (today
        .checked_sub_signed(project_portfolio_management::datetime::Duration::days(5))
        .unwrap())
    .to_string();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = create_plan!(request, "Small cell plan");
        // Declared capacity large enough that the minutes floor is cleared,
        // so the reason under test is the size of the group.
        let declared = request
            .post("/api/working-time")
            .json(&json!({ "minutes_per_day": 480, "working_days_per_week": 5 }))
            .await;
        assert_eq!(declared.status_code(), 200);

        let person = |n: u32| format!("person:cccccccc-0000-0000-0000-00000000000{n}");
        let team = || async {
            let view: Value = request
                .get("/api/capacity/utilization?by=team&window_days=28")
                .await
                .json();
            view
        };
        for n in 1..=4 {
            let entry = request
                .post(&format!("/api/plans/{plan}/time-entries"))
                .json(&json!({
                    "actor_ref": person(n), "spent_on": spent_on, "minutes": 480
                }))
                .await;
            assert_eq!(entry.status_code(), 200);
        }

        let four = team().await;
        assert_eq!(four["people_counted"], 4);
        let u = &four["utilization"];
        assert!(u["basis_points"].is_null(), "four people: no figure");
        assert_eq!(u["unavailable"], "small_group");
        assert_eq!(u["effort_minutes"], 0, "the numerator is withheld too");
        assert_eq!(u["available_minutes"], 0, "and the denominator");
        // WW-1.6: the answer names the thresholds it used (the deployment's, here the stated defaults).
        assert_eq!(four["suppression"]["min_group_people"], 5);
        assert_eq!(four["suppression"]["floor_minutes"], 2_400);

        // The per-person view is unchanged at this size.
        let people: Value = request
            .get("/api/capacity/utilization?by=person&window_days=28")
            .await
            .json();
        assert_eq!(people["utilization"].as_array().expect("rows").len(), 4);

        let fifth = request
            .post(&format!("/api/plans/{plan}/time-entries"))
            .json(&json!({
                "actor_ref": person(5), "spent_on": spent_on, "minutes": 480
            }))
            .await;
        assert_eq!(fifth.status_code(), 200);

        let five = team().await;
        assert_eq!(five["people_counted"], 5);
        let u = &five["utilization"];
        assert!(u["unavailable"].is_null(), "five people: reportable");
        assert!(u["basis_points"].as_i64().is_some_and(|b| b > 0));
        assert_eq!(u["effort_minutes"], 5 * 480);
        assert!(u["available_minutes"].as_i64().unwrap_or(0) > 0);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-169: only the working days of an absence that fall in the window come off the denominator, each once.
async fn an_absence_counts_only_its_working_days_in_the_window() {
    super::isolate_search_index();
    let today = project_portfolio_management::tz::deployment_today();
    let day = |offset: i64| today.plus_days(offset).unwrap().to_string();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = create_plan!(request, "Utilization plan");
        let person = |n: u32| format!("person:dddddddd-0000-0000-0000-00000000000{n}");
        request
            .post("/api/working-time")
            .json(&json!({ "minutes_per_day": 480, "working_days_per_week": 5 }))
            .await
            .assert_status_ok();
        for n in 1..=2 {
            request
                .post(&format!("/api/plans/{plan}/time-entries"))
                .json(&json!({ "actor_ref": person(n), "spent_on": day(-3), "minutes": 480 }))
                .await
                .assert_status_ok();
        }
        // The first is away for sixty days from tomorrow. The second was away for seven days, recorded twice over.
        // The third, with no time recorded, is away only next month.
        for (n, from, to) in [(1, 1, 60), (2, -10, -4), (2, -8, -4), (3, 30, 40)] {
            request
                .post("/api/non-working")
                .json(&json!({
                    "person_ref": person(n), "starts_on": day(from), "ends_on": day(to), "kind": "leave"
                }))
                .await
                .assert_status_ok();
        }
        let view: Value = request
            .get("/api/capacity/utilization?by=person&window_days=28")
            .await
            .json();
        let rows = view["utilization"].as_array().unwrap();
        let of = |n: u32| rows.iter().find(|r| r["actor_ref"] == person(n));
        let (first, second) = (of(1).unwrap(), of(2).unwrap());
        assert_eq!(first["non_working_minutes"], 0, "{first}");
        assert_eq!(first["available_minutes"], 20 * 480, "{first}");
        assert_eq!(first["basis_points"], 500, "one day of twenty: {first}");
        assert_eq!(
            second["non_working_minutes"],
            5 * 480,
            "any seven days hold five working ones, counted once: {second}"
        );
        assert!(of(3).is_none(), "nothing in the window is said of them: {view}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-169: a corrected working day replaces the one before it, and a plan's own is read before the organization's.
async fn a_corrected_working_day_replaces_the_last_and_a_plans_own_is_read() {
    super::isolate_search_index();
    let today = project_portfolio_management::tz::deployment_today();
    request::<App, _, _>(|request, ctx| async move {
        let plan = create_plan!(request, "Own day");
        let other = create_plan!(request, "Default day");
        let person = "person:eeeeeeee-0000-0000-0000-000000000001";
        for p in [&plan, &other] {
            request
                .post(&format!("/api/plans/{p}/time-entries"))
                .json(&json!({ "actor_ref": person, "spent_on": today.to_string(), "minutes": 60 }))
                .await
                .assert_status_ok();
            request
                .post(&format!("/api/plans/{p}/allocations"))
                .json(&json!({ "person_ref": person, "percent": 50 }))
                .await
                .assert_status_ok();
        }
        let set = |scope: Option<String>, minutes: i64| {
            let request = &request;
            async move {
                let mut body = json!({ "minutes_per_day": minutes, "working_days_per_week": 5 });
                if let Some(s) = scope {
                    body["scope_ref"] = json!(s);
                }
                request.post("/api/working-time").json(&body).await.status_code()
            }
        };
        // Each plan's planned minutes in a week of five days at half time, and its declared minutes in 28 days.
        let read = |p: &str| {
            let (request, p) = (&request, p.to_string());
            async move {
                let hours: Value = request
                    .get("/api/resource-plan/hours?from=2026-10-05&to=2026-10-11")
                    .await
                    .json();
                let planned = hours["plans"].as_array().unwrap().iter()
                    .find(|x| x["plan_pid"] == p.as_str()).unwrap()["planned_minutes"].clone();
                let used: Value = request
                    .get(&format!("/api/capacity/utilization?by=person&window_days=28&plan_pid={p}"))
                    .await
                    .json();
                (planned, used["utilization"][0]["declared_minutes"].clone())
            }
        };
        let day = |minutes: i64| (json!(5 * minutes / 2), json!(20 * minutes));

        assert_eq!(set(None, 480).await, 200);
        assert_eq!(read(&other).await, day(480));
        assert_eq!(set(None, 450).await, 200, "a correction");
        assert_eq!(read(&other).await, day(450), "the correction is the one read");
        // The plan's own, and then its correction.
        assert_eq!(set(Some(format!("plan:{plan}")), 300).await, 200);
        assert_eq!(read(&plan).await, day(300));
        assert_eq!(set(Some(format!("plan:{plan}")), 360).await, 200);
        assert_eq!(read(&plan).await, day(360));
        assert_eq!(read(&other).await, day(450), "another plan keeps the default");
        let live = || async {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM working_time_configs WHERE deleted_at IS NULL",
            )
            .fetch_one(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap()
        };
        assert_eq!(live().await, 2, "one for the organization, one for the plan");

        // Two left by an earlier version: the later is read, and the next correction retires both.
        sqlx::query(
            "INSERT INTO working_time_configs (pid, scope_ref, minutes_per_day, working_days_per_week)
             VALUES (gen_random_uuid(), NULL, 420, 5)",
        )
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(read(&other).await, day(420));
        assert_eq!(set(None, 400).await, 200);
        assert_eq!(live().await, 2);

        // A scope nothing would read is refused, and a plan that does not exist is not found.
        for scope in ["team:a", "plan:", "plan:x", ""] {
            assert_eq!(set(Some(scope.to_string()), 480).await, 422, "{scope:?}");
        }
        let none = format!("plan:{}", uuid::Uuid::new_v4());
        assert_eq!(set(Some(none), 480).await, 404);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-169: somebody away is listed for their days away, so with no working time declared they do not vanish.
async fn somebody_away_is_listed_when_no_working_time_is_declared() {
    super::isolate_search_index();
    let today = project_portfolio_management::tz::deployment_today();
    let day = |offset: i64| today.plus_days(offset).unwrap().to_string();
    request::<App, _, _>(|request, _ctx| async move {
        let person = |n: u32| format!("person:ffffffff-0000-0000-0000-00000000000{n}");
        // The first is away for the whole window; the second only next month.
        for (n, from, to) in [(1, -60, 60), (2, 30, 40)] {
            request
                .post("/api/non-working")
                .json(&json!({
                    "person_ref": person(n), "starts_on": day(from), "ends_on": day(to), "kind": "leave"
                }))
                .await
                .assert_status_ok();
        }
        let view: Value = request
            .get("/api/capacity/utilization?by=person&window_days=28")
            .await
            .json();
        let rows = view["utilization"].as_array().unwrap();
        assert_eq!(rows.len(), 1, "{view}");
        assert_eq!(rows[0]["actor_ref"], person(1));
        assert_eq!(rows[0]["unavailable"], "no_declared_capacity", "{view}");
        assert!(rows[0]["basis_points"].is_null(), "{view}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// `by=plan` answers a figure for each plan (AU-270), not the team's under another name. Each is over the people who
// recorded effort on that plan, on that plan's working time, and is withheld for a small group as a team's is.
async fn utilization_by_plan_is_one_figure_per_plan() {
    super::isolate_search_index();
    let today = project_portfolio_management::datetime::Timestamp::now().date_naive();
    let day = |ago: i32| {
        today
            .checked_sub_signed(project_portfolio_management::datetime::Duration::days(ago))
            .unwrap()
            .to_string()
    };
    let (spent_on, long_ago) = (day(5), day(90));
    request::<App, _, _>(|request, _ctx| async move {
        let big = create_plan!(request, "Five people");
        let small = create_plan!(request, "One person");
        for body in [
            json!({ "minutes_per_day": 480, "working_days_per_week": 5 }),
            json!({ "minutes_per_day": 240, "working_days_per_week": 5, "scope_ref": format!("plan:{big}") }),
        ] {
            request.post("/api/working-time").json(&body).await.assert_status_ok();
        }
        let person = |n: u32| format!("person:dddddddd-0000-0000-0000-00000000000{n}");
        for (plan, n) in [(&big, 1), (&big, 2), (&big, 3), (&big, 4), (&big, 5), (&small, 1)] {
            request
                .post(&format!("/api/plans/{plan}/time-entries"))
                .json(&json!({ "actor_ref": person(n), "spent_on": spent_on, "minutes": 480 }))
                .await
                .assert_status_ok();
        }
        // One of the five is away for the whole window; a sixth person, who worked on neither plan, is too.
        for n in [1, 6] {
            request
                .post("/api/non-working")
                .json(&json!({ "person_ref": person(n), "starts_on": long_ago, "ends_on": day(0), "kind": "leave" }))
                .await
                .assert_status_ok();
        }

        let view: Value = request.get("/api/capacity/utilization?by=plan").await.json();
        let rows = view["utilization"].as_array().unwrap_or_else(|| panic!("one row per plan: {view}"));
        assert_eq!(rows.len(), 2, "{view}");
        assert_eq!(view["people_counted"], 5, "{view}");
        let row = |plan: &str| rows.iter().find(|r| r["plan_pid"] == plan).expect("the plan's row");
        // Four people of 28 days at five days of 240 minutes a week; the fifth is away.
        let five = row(&big);
        assert_eq!(
            (&five["people_counted"], &five["effort_minutes"], &five["available_minutes"], &five["basis_points"]),
            (&json!(5), &json!(2400), &json!(19_200), &json!(1250)),
            "{view}"
        );
        let one = row(&small);
        assert_eq!(
            (&one["people_counted"], &one["unavailable"], &one["effort_minutes"]),
            (&json!(1), &json!("small_group"), &json!(0)),
            "{view}"
        );

        let only: Value = request
            .get(&format!("/api/capacity/utilization?by=plan&plan_pid={small}"))
            .await
            .json();
        let only = only["utilization"].as_array().expect("rows");
        assert_eq!(only.len(), 1);
        assert_eq!(only[0]["plan_pid"], small.as_str());
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// A window the service does not read is refused, not answered as another one (AU-270).
async fn a_utilization_window_outside_1_to_366_days_is_refused() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let mut seen = Vec::new();
        for days in [0, -1, 367, 1, 366] {
            let response = request
                .get(&format!("/api/capacity/utilization?window_days={days}"))
                .await;
            seen.push((days, response.status_code().as_u16()));
        }
        assert_eq!(
            seen,
            [(0, 422), (-1, 422), (367, 422), (1, 200), (366, 200)]
        );
    })
    .await;
}
