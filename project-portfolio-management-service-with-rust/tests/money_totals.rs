//! AU-210: money is added up with a check. Two amounts that each fit an `i64` need not fit together: `sum()` and `+=`
//! then panic, and the answer is a `500` that names nothing.
//!
//! The test reads the Rust source as `fixed_limits` does, without comments and tests. In each statement that names an
//! amount (`…_minor`) it refuses `.sum()`, `.reduce(…)`, `+=` and `-=`, unless the statement counts in an `i128` or stands after a call
//! of `amounts_fit` in its function (the two simulations), and a `SUM(…)` of one in SQL. Use `controllers::total_of` or `add_to`, or in the domain crate `checked_add`.
//!
//! What it does not see: an amount under another name, one read in a closure with braces of its own, a `fold`, a product, an
//! `i128` made of the largest `i64` or beside the sum, and one amount added to or taken from another (`a + b`).
//!
//! No database: `cargo test --test main money_totals::`.

use std::path::Path;

use super::fixed_limits::{cuts_of, sources};

/// The statements of `code` that add amounts up without a check.
fn unchecked(code: &str) -> Vec<String> {
    // After this call the engine has looked at the most its amounts can come to.
    let code = code.split("amounts_fit(").next().unwrap_or_default();
    let named = |s: &str| s.contains("_minor");
    // `sum::<i64>()`, `sum::<Option<i64>>()`: an `i128` elsewhere in the statement does not help.
    let in_64_bits = |s: &str| {
        s.split(".sum::<")
            .skip(1)
            .any(|kind| !kind.split('(').next().unwrap_or_default().contains("i128"))
    };
    let added = code
        .split([';', '{', '}'])
        .flat_map(|s| s.split("=>"))
        .filter(|s| {
            let sums = s.contains(".sum()") || s.contains(".reduce(");
            named(s) && (in_64_bits(s) || (sums && !s.contains("i128")))
        });
    // What is added may be a block (`+= if … { a } else { b }`): all of it, to the end of the statement.
    let steps = ["+=", "-="].into_iter().flat_map(|step| {
        code.match_indices(step).filter_map(move |(at, _)| {
            let start = code[..at].rfind([';', '{', '}']).map_or(0, |i| i + 1);
            let start = code[..at].rfind("=>").map_or(start, |i| start.max(i + 2));
            let mut depth = 0_i32;
            let end = code[at..].find(|c| {
                depth += i32::from(matches!(c, '{' | '(' | '['))
                    - i32::from(matches!(c, '}' | ')' | ']'));
                depth < 0 || (depth == 0 && matches!(c, ';' | ','))
            });
            let s = &code[start..end.map_or(code.len(), |n| at + n)];
            (named(s) && !s.contains("i128")).then_some(s)
        })
    });
    // In a statement in quotes, whatever its case, to the bracket that closes it. `.sum(` is Rust.
    let lower = code.to_ascii_lowercase();
    let in_sql: Vec<&str> = lower
        .match_indices("sum(")
        .filter(|(at, _)| {
            !lower[..*at].ends_with(|c: char| c == '.' || c == '_' || c.is_alphanumeric())
        })
        .filter_map(|(at, _)| {
            let mut depth = 0_i32;
            let end = code[at..].find(|c| {
                depth += i32::from(c == '(') - i32::from(c == ')');
                depth == 0 && c == ')'
            });
            let s = &code[at..end.map_or(code.len(), |n| at + n)];
            named(s).then_some(s)
        })
        .collect();
    added
        .chain(steps)
        .chain(in_sql)
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

#[test]
fn no_statement_adds_amounts_up_without_a_check() {
    let service = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&service.join("src"), &mut files);
    sources(&service.join("domain/src"), &mut files);
    let mut wrong = Vec::new();
    let mut read = 0;
    for path in files {
        let source = std::fs::read_to_string(&path).expect("a readable file");
        for (name, code) in cuts_of(&source).1 {
            read += usize::from(code.contains("_minor"));
            wrong.extend(
                unchecked(&code)
                    .into_iter()
                    .map(|s| format!("{} {name}: {s}", path.display())),
            );
        }
    }
    assert!(read > 50, "functions with amounts were read: {read}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_scan_sees_each_way_to_add_and_passes_over_what_is_checked() {
    for bad in [
        "let t: i64 = rows.iter().map(|r| r.planned_minor).sum();",
        "let t = rows\n    .iter()\n    .map(|r| r.planned_minor)\n    .sum::<i64>();",
        "for r in rows { total += r.actual_minor; }",
        "r.spend_minor -= 1;",
        "total += if r.open { r.planned_minor } else { 0 };",
        "total += match r.open { true => r.planned_minor, false => 0 };",
        "let t = i128::from(rows.iter().map(|r| r.planned_minor).sum::<i64>());",
        "let t = rows.iter().map(|r| r.planned_minor).reduce(|a, b| a + b);",
        "\"SELECT SUM(planned_minor) FROM budget_lines\"",
        "total += e.impact_minor; if !amounts_fit(lines) { return None; }",
        "total += i64::max(0, r.planned_minor);",
        "let t = rows.iter().map(|r| r.planned_minor).sum::<Option<i64>>();",
        "\"select sum(planned_minor) from budget_lines\"",
        "\"SELECT SUM(CASE WHEN f(x) THEN planned_minor END) FROM budget_lines\"",
    ] {
        assert_eq!(unchecked(bad).len(), 1, "{bad}");
    }
    for good in [
        "let t: i128 = rows.iter().map(|r| i128::from(r.planned_minor)).sum();",
        "let t = rows.iter().map(|r| i128::from(r.planned_minor)).sum::<i128>();",
        "super::add_to(&mut total, r.actual_minor, \"spent\")?;",
        "let t = total_of(rows.iter().map(|r| r.planned_minor), \"planned\")?;",
        "minutes += r.minutes; let one = r.planned_minor;",
        "match a { Some(a) => t.ac_minor = t.ac_minor.checked_add(a)?, None => t.without += 1 }",
        "if !amounts_fit(lines) { return None; } total += e.impact_minor;",
    ] {
        assert!(unchecked(good).is_empty(), "{good}");
    }
}
