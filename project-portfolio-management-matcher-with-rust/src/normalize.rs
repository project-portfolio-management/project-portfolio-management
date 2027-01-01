//! Normalization helpers — case-fold + trim + Unicode-NFKC, plus the
//! owner-scoped code form, URL form, set folding, and ISO-date parsing
//! used by the timeframe component. Pure library code.

use unicode_normalization::UnicodeNormalization;

/// Lowercase + trim + NFKC-normalize a string. Empty input returns an
/// empty string (never `None`).
///
/// The canonical text normalizer used before every fuzzy or exact text
/// comparison in the crate, so that case, leading/trailing whitespace,
/// and Unicode compatibility variants (e.g. the `ﬁ` ligature → `fi`) do
/// not produce spurious mismatches. Diacritics are *preserved* (NFKC,
/// not a stripping normalizer) because they carry meaning in names.
///
/// `s` is the raw input. Returns the normalized owned `String`.
#[must_use]
pub fn fold(s: &str) -> String {
    s.trim().nfkc().collect::<String>().to_lowercase()
}

/// Normalize an owner-scoped `code`: NFKC, then keep only alphanumerics in
/// **any script**, uppercased where the script has case. Drops whitespace,
/// hyphens, and other punctuation so `"PROJ-2026"` and `"proj 2026"` compare
/// equal, and `"项目-2026"` is `"项目2026"`, not empty (WW-1.10: before
/// 2026-10-31 only ASCII letters and digits were kept, so a code in another
/// script collapsed to empty and could not match deterministically). NFKC
/// makes full-width `"ＰＲＯＪ１"` the same as `"PROJ1"`.
///
/// Codes are formatted inconsistently across tools (spaces vs hyphens vs
/// none), so a stricter, punctuation-free canonical form is used for the
/// `R-1` short-circuit and the code component — more aggressive than
/// [`fold`], which keeps separators.
///
/// Upper-casing is Unicode's default, not a locale's: a Turkish dotless `ı`
/// becomes `I` like any `i` (a stated limit; see the spec §8).
///
/// `s` is the raw code. Returns the uppercased alphanumeric-only form
/// (empty when `s` has no alphanumeric characters).
#[must_use]
pub fn code(s: &str) -> String {
    s.nfkc()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_uppercase()
}

/// Normalize a `Uri` identifier or `same_as` URL for comparison: trim +
/// NFKC, lowercase the **scheme and host only**, then drop a trailing slash
/// so trivial formatting differences do not defeat the comparison.
///
/// Only the scheme and the host are case-insensitive (RFC 3986 §6.2.2.1);
/// userinfo, path, query and fragment keep their case, so
/// `https://example.com/P/AbC` and `https://example.com/p/abc`, which
/// may name two different things, are not one identity (AU-97; before, the
/// whole string was lowercased).
///
/// `s` is the raw URL string. The split is textual, not a URL parser: with
/// `://` after text shaped like a scheme, the scheme is what precedes it and the authority runs to the next
/// `/`, `?` or `#`, its host being what follows the last `@`. Without
/// `://`, a leading `scheme:` (as in `urn:` or `mailto:`) is lowercased
/// and the rest kept; a string with neither is kept as written. Returns the
/// result with at most one trailing slash removed; a lone `"/"` is left
/// intact.
#[must_use]
pub fn url(s: &str) -> String {
    let text: String = s.trim().nfkc().collect();
    let folded = if let Some((scheme, rest)) = text.split_once("://")
        && is_scheme(scheme)
    {
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (authority, tail) = rest.split_at(end);
        let (userinfo, host) = authority
            .rsplit_once('@')
            .map_or((String::new(), authority), |(user, host)| {
                (format!("{user}@"), host)
            });
        format!(
            "{}://{userinfo}{}{tail}",
            scheme.to_lowercase(),
            host.to_lowercase()
        )
    } else if let Some((scheme, rest)) = text.split_once(':')
        && is_scheme(scheme)
    {
        format!("{}:{rest}", scheme.to_lowercase())
    } else {
        text
    };
    match folded.strip_suffix('/') {
        Some(trimmed) if !trimmed.is_empty() => trimmed.to_string(),
        _ => folded,
    }
}

/// R-0 and R-2 both skip empty identities. A bare root is no evidence either (SEC-M2).
pub(crate) fn identity_url(s: &str) -> String {
    let normalized = url(s);
    if normalized == "/" {
        String::new()
    } else {
        normalized
    }
}

/// Whether `s` has the shape of a URI scheme: a letter, then letters, digits, `+`, `-` or `.`.
fn is_scheme(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Lower-case + trim + dedupe a `Vec<String>`, dropping empty entries.
///
/// Turns a raw list (`keywords` / `tags` / folded goal titles) into the
/// canonical set the Jaccard components compare: folding normalizes each
/// element, empties are discarded, and sort-then-dedupe yields a stable,
/// duplicate-free set so ordering and repeats do not affect the
/// similarity.
///
/// `items` is the raw slice. Returns the sorted, deduplicated, folded set
/// (empty when every element folds away).
#[must_use]
pub fn fold_set(items: &[String]) -> Vec<String> {
    let mut out: Vec<String> = items
        .iter()
        .map(|s| fold(s))
        .filter(|s| !s.is_empty())
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Parse an ISO-8601 calendar date (`YYYY`, `YYYY-MM`, or `YYYY-MM-DD`)
/// to a signed calendar-day count relative to the Unix epoch (1970-01-01 = 0).
///
/// The timeframe component compares `start_date` / `target_date` by calendar-day
/// gap, so each date is reduced to a single ordinal. A bare `YYYY`
/// defaults to January 1st and `YYYY-MM` to the 1st of the month. Non-numeric
/// parts, a month or day the calendar does not have, and trailing junk all
/// yield `None` (the component then treats the date as absent). Digit widths
/// are not enforced: `25-4-1` is read as 1 April of year 25.
/// Pure arithmetic — no `chrono`/`time` dependency.
///
/// `s` is the raw date string. Returns `Some(days_since_epoch)` for a
/// well-formed date, else `None`.
#[must_use]
pub fn iso_date_to_days(s: &str) -> Option<i64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let mut parts = t.split('-');
    // Bound the year to the ISO-8601 4-digit range. An unbounded `i64` year
    // would overflow the `era * 146_097` term in `days_from_civil` (panic in
    // debug, wrap in release) on a crafted value like `"99999999999999-01-01"`
    // (SEC-M4). Project timeframes never need years outside `0..=9999`.
    let year: i64 = parts
        .next()?
        .parse()
        .ok()
        .filter(|v| (0..=9999).contains(v))?;
    // Month / day default to 1 when omitted; reject out-of-range values.
    let month: i64 = match parts.next() {
        Some(m) => m.parse().ok().filter(|v| (1..=12).contains(v))?,
        None => 1,
    };
    let day: i64 = match parts.next() {
        Some(d) => d
            .parse()
            .ok()
            .filter(|v| (1..=days_in_month(year, month)).contains(v))?,
        None => 1,
    };
    // Any extra `-`-separated part is malformed input.
    if parts.next().is_some() {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

/// The number of days in `month` (`1..=12`) of the proleptic-Gregorian year `y`.
fn days_in_month(y: i64, month: i64) -> i64 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

/// Calendar days from the Unix epoch for a proleptic-Gregorian `(y, m, d)`, via
/// Howard Hinnant's `days_from_civil` algorithm (exact integer math,
/// valid for the full `i64` year range). `m` is `1..=12`, `d` is
/// `1..=31`; callers validate ranges. Returns the signed calendar-day count
/// (1970-01-01 → 0).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    // Shift so the year starts in March: leap day lands at the year's end.
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // [0, 399]
    let mp = if m > 2 { m - 3 } else { m + 9 }; // Mar=0 … Feb=11
    let doy = (153 * mp + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {

    // Kills mutants in the era step for years before 1 and in the month shift (2026-11-17): year 0 is a leap
    // year, and 400 years are exactly 146,097 calendar days.
    #[test]
    fn days_from_civil_is_exact_before_year_one() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(0, 3, 1) - days_from_civil(-1, 3, 1), 366);
        assert_eq!(
            days_from_civil(0, 3, 1) - days_from_civil(-400, 3, 1),
            146_097
        );
        assert_eq!(days_from_civil(-1, 12, 31) + 1, days_from_civil(0, 1, 1));
        // February counts from the shifted year's end (kills `m > 2` to `m >= 2`).
        assert_eq!(days_from_civil(2024, 2, 29), 19_782);
        assert_eq!(days_from_civil(2024, 3, 1), 19_783);
        assert_eq!(days_from_civil(2023, 2, 1), 19_389);
    }

    use super::*;

    #[test]
    fn fold_lowercases_and_trims() {
        assert_eq!(fold("  Hello WORLD  "), "hello world");
    }

    #[test]
    fn code_strips_whitespace_and_uppercases() {
        assert_eq!(code(" proj 26 "), "PROJ26");
    }

    // WW-1.10: a code in another script keeps its letters and digits.
    #[test]
    fn code_keeps_every_script() {
        assert_eq!(code("项目-2026"), "项目2026");
        assert_eq!(code("Проект 7"), "ПРОЕКТ7");
        assert_eq!(code("परियोजना-१"), code("परियोजना १"));
        assert!(!code("परियोजना-१").is_empty());
        assert_eq!(code("مشروع ٣"), "مشروع٣");
        assert_eq!(code("ＰＲＯＪ－１"), "PROJ1");
        assert_eq!(code("café-1"), "CAFÉ1");
        assert_eq!(code("- / ·"), "");
    }

    #[test]
    fn code_drops_hyphens() {
        assert_eq!(code("PROJ-2026-001"), "PROJ2026001");
        assert_eq!(code("proj 2026 001"), "PROJ2026001");
    }

    #[test]
    fn url_trims_and_drops_trailing_slash() {
        assert_eq!(
            url("  https://pm.example.com/p/1/  "),
            "https://pm.example.com/p/1"
        );
        assert_eq!(url("/"), "/");
    }

    #[test]
    fn url_folds_the_scheme_and_host_and_nothing_else() {
        assert_eq!(
            url("HTTPS://User@PM.Example.COM:8443/P/AbC?Q=Z#Frag"),
            "https://User@pm.example.com:8443/P/AbC?Q=Z#Frag"
        );
        assert_eq!(url("HTTP://Example.com"), url("http://example.COM/"));
        assert_ne!(
            url("https://example.com/p/ABC"),
            url("https://example.com/p/abc"),
            "a path is case-sensitive"
        );
        assert_ne!(
            url("https://example.com/?id=A"),
            url("https://example.com/?id=a")
        );
        // A host with no path, before a query.
        assert_eq!(url("https://EXAMPLE.com?A=B"), "https://example.com?A=B");
        // A `://` later in the text, as in a query, is not the scheme's.
        assert_eq!(
            url("/Go?u=http://Foo/Bar"),
            "/Go?u=http://Foo/Bar",
            "kept as written"
        );
        // No authority: the scheme alone is folded.
        assert_eq!(url("URN:ISBN:0-306-40615-X"), "urn:ISBN:0-306-40615-X");
        assert_eq!(
            url("MailTo:Someone@Example.org"),
            "mailto:Someone@Example.org"
        );
        // Neither: kept as written.
        assert_eq!(url("Example.com/Path/"), "Example.com/Path");
        assert_eq!(url("not a url: at all"), "not a url: at all");
        // Userinfo keeps its case, up to and including its last letter.
        assert_eq!(
            url("HTTPS://USER@PM.Example.COM/x"),
            "https://USER@pm.example.com/x"
        );
        // Text before `://` that starts with a letter but has a space is no scheme.
        assert_eq!(url("not a url://Host/X"), "not a url://Host/X");
    }

    #[test]
    fn fold_set_dedupes_and_sorts() {
        let v = vec!["B".into(), "a".into(), " A ".into(), String::new()];
        assert_eq!(fold_set(&v), vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn fold_empty_and_whitespace_only_is_empty() {
        assert_eq!(fold(""), "");
        assert_eq!(fold("   "), "");
    }

    #[test]
    fn fold_preserves_diacritics() {
        assert_eq!(fold("  CAFÉ Über  "), "café über");
    }

    #[test]
    fn fold_nfkc_normalizes_compatibility_forms() {
        assert_eq!(fold("ﬁle"), "file");
    }

    #[test]
    fn fold_set_empty_input_is_empty() {
        assert!(fold_set(&[]).is_empty());
        let blanks = vec![String::new(), "   ".to_string()];
        assert!(fold_set(&blanks).is_empty());
    }

    // The epoch itself is day 0; a known later date matches the civil
    // formula; ordering is preserved.
    #[test]
    fn iso_date_epoch_and_known_values() {
        assert_eq!(iso_date_to_days("1970-01-01"), Some(0));
        assert_eq!(iso_date_to_days("1970-01-02"), Some(1));
        assert_eq!(iso_date_to_days("1969-12-31"), Some(-1));
        // 2000-01-01 is 10957 calendar days after the epoch.
        assert_eq!(iso_date_to_days("2000-01-01"), Some(10_957));
    }

    // A bare year and a year-month default to the 1st.
    #[test]
    fn iso_date_partial_precision_defaults_to_first() {
        assert_eq!(iso_date_to_days("2000"), iso_date_to_days("2000-01-01"));
        assert_eq!(iso_date_to_days("2000-03"), iso_date_to_days("2000-03-01"));
    }

    // The calendar-day gap between two dates is exact (leap year included).
    #[test]
    fn iso_date_gap_is_exact() {
        let a = iso_date_to_days("2024-01-01").unwrap();
        let b = iso_date_to_days("2024-03-01").unwrap();
        // Jan (31) + Feb (29, leap) = 60 calendar days.
        assert_eq!(b - a, 60);
    }

    /// AU-16: a day its month does not have is not a date.
    #[test]
    fn iso_date_rejects_days_the_month_does_not_have() {
        for good in [
            "2024-02-29",
            "2000-02-29",
            "0000-02-29",
            "2025-02-28",
            "2025-04-30",
            "2025-12-31",
            "2025-02",
            "2025",
        ] {
            assert!(iso_date_to_days(good).is_some(), "{good}");
        }
        for bad in [
            "2025-02-29",
            "1900-02-29",
            "2100-02-29",
            "2024-02-30",
            "2025-04-31",
            "2025-06-31",
            "2025-09-31",
            "2025-11-31",
        ] {
            assert_eq!(iso_date_to_days(bad), None, "{bad}");
        }
        for month in [1, 3, 5, 7, 8, 10, 12] {
            let last = format!("2025-{month:02}-31");
            assert!(iso_date_to_days(&last).is_some(), "{last}");
        }
    }

    // Malformed input yields None.
    #[test]
    fn iso_date_rejects_malformed() {
        assert_eq!(iso_date_to_days(""), None);
        assert_eq!(iso_date_to_days("not-a-date"), None);
        assert_eq!(iso_date_to_days("2024-13-01"), None);
        assert_eq!(iso_date_to_days("2024-00-01"), None);
        assert_eq!(iso_date_to_days("2024-01-32"), None);
        assert_eq!(iso_date_to_days("2024-01-01-01"), None);
    }

    // SEC-M4: an out-of-range year must be rejected, not overflow the
    // `era * 146_097` term in `days_from_civil` (panic in debug / wrap in
    // release). The 4-digit ISO boundary is honoured; anything past it is
    // `None`, and a pathological value never panics.
    #[test]
    fn iso_date_year_is_bounded_and_never_overflows() {
        assert!(iso_date_to_days("9999-12-31").is_some()); // upper ISO bound ok
        assert_eq!(iso_date_to_days("10000-01-01"), None); // just past the bound
        assert_eq!(iso_date_to_days("99999999999999-01-01"), None); // would overflow
        assert_eq!(iso_date_to_days("9223372036854775807-01-01"), None); // i64::MAX
    }
}
