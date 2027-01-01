//! `MatchingEngine` — the public entry point.
//!
//! Two phases (the former kind gate is gone — the four kinds were unified
//! into one recursive plan tree, so any two plans may match
//! regardless of their now-optional, descriptive `kind`):
//!
//! 1. **Deterministic short-circuit.** If both records share a value on a
//!    deterministic identifier scheme (the tool/registry ids plus URI /
//!    UUID) OR share `owner_org_id` + normalized `code` OR overlap on a
//!    `same_as` URL, return score `1.0`.
//! 2. **Probabilistic scoring.** Per-component scores, then a weighted
//!    average over the *present* components.

use strsim::jaro_winkler;

use crate::config::MatchConfig;
use crate::normalize;
use crate::phonetic;
use crate::plan::{Plan, PlanRelationship, RelationKind};
use crate::scoring::{Confidence, MatchBreakdown, MatchResult, weighted_average};

/// Additive Soundex bonus applied to the name component when the two
/// names share a phonetic code but the raw Jaro-Winkler score is still
/// below [`PHONETIC_CEILING`]. Small (`0.05`) by design: a phonetic
/// agreement is a weak corroborating signal, not a decisive one.
const PHONETIC_BONUS: f64 = 0.05;

/// Upper bound the phonetic bonus may lift the name score to, and the
/// gate below which the bonus is considered at all. Capping at `0.95`
/// keeps the phonetic-only path strictly below a "certain" name match.
const PHONETIC_CEILING: f64 = 0.95;

/// The plan matcher: holds a [`MatchConfig`] and scores pairs.
///
/// Construct once with [`MatchingEngine::new`] (or
/// [`MatchingEngine::default_config`]) and reuse across many
/// [`MatchingEngine::match_plans`] calls — the engine is immutable
/// and holds no per-call state.
pub struct MatchingEngine {
    /// The weights + threshold governing the probabilistic strategy.
    config: MatchConfig,
}

impl MatchingEngine {
    /// Build a matcher with the given configuration.
    ///
    /// `config` supplies the per-component weights, timeframe σ, and the
    /// probable-match threshold. Returns the constructed engine.
    #[must_use]
    pub fn new(config: MatchConfig) -> Self {
        Self { config }
    }

    /// Build with [`MatchConfig::default`].
    #[must_use]
    pub fn default_config() -> Self {
        Self::new(MatchConfig::default())
    }

    /// Borrow the engine's configuration.
    #[must_use]
    pub fn config(&self) -> &MatchConfig {
        &self.config
    }

    /// Score two plans. Always returns a result (never errs).
    ///
    /// Runs the two-phase pipeline: the deterministic short-circuit
    /// (`R-0`/`R-1`/`R-2` → pinned `1.0`/[`Confidence::High`],
    /// `deterministic_match`), then the probabilistic strategy —
    /// per-component scores fed through [`weighted_average`], compared
    /// against the configured threshold. There is no kind gate.
    ///
    /// `a` and `b` are the two records to compare; argument order does
    /// not affect the score. Returns the populated [`MatchResult`].
    /// Infallible by contract.
    ///
    /// **The caller must bound `goals`/`keywords`/`relationships`/`tags`
    /// array sizes.** This crate has no length cap of its own; each is
    /// scored by Jaccard over every element, an unbounded O(n·m)
    /// operation. See the crate-root docs ("The caller must bound array
    /// sizes") for the reference cap
    /// (`project-portfolio-management-service`'s `MAX_ARRAY_LEN` /
    /// `MAX_ITEM_LEN`) a standalone integrator should copy.
    ///
    /// # Examples
    ///
    /// ```
    /// use project_portfolio_management_matcher::{Plan, MatchingEngine};
    ///
    /// let engine = MatchingEngine::default_config();
    /// let a = Plan::new("Apollo platform migration");
    /// let b = Plan::new("Apollo platform migration");
    /// let r = engine.match_plans(&a, &b);
    /// assert!((0.0..=1.0).contains(&r.score));
    /// ```
    #[must_use]
    pub fn match_plans(&self, a: &Plan, b: &Plan) -> MatchResult {
        // The four kinds were unified into one recursive plan tree,
        // so there is no longer a kind gate: any two plans may match
        // regardless of their (now optional, descriptive) `kind`.
        // Phase 1: deterministic short-circuit. A globally-unique
        // identifier match, a same-owner code match, or a `same_as` URL
        // overlap is conclusive — pin the result to a certain match.
        if deterministic_match(a, b) {
            return MatchResult {
                score: 1.0,
                is_match: true,
                confidence: Confidence::High,
                breakdown: MatchBreakdown {
                    deterministic_match: true,
                    ..Default::default()
                },
            };
        }

        // Phase 2: probabilistic scoring. `name` is always present (name
        // is required); every other component returns `None` when one or
        // both records lack the data, so it drops out of the renormalized
        // average rather than scoring 0.
        let name_score = Some(name_score(a, b));
        let goals_score = set_jaccard(&goal_titles(a), &goal_titles(b));
        let code_score = code_score(a, b);
        let owner_org_score = owner_org_score(a, b);
        let parent_score = parent_score(a, b);
        let timeframe_score = timeframe_score(a, b, self.config.timeframe_sigma_days);
        let keywords_score = set_jaccard(&a.keywords, &b.keywords);
        let relationships_score = set_jaccard_strict(
            &relationship_tokens(&a.relationships),
            &relationship_tokens(&b.relationships),
        );
        let tags_score = set_jaccard_strict(&a.tags, &b.tags);

        let score = weighted_average(&[
            (name_score, self.config.name_weight),
            (goals_score, self.config.goals_weight),
            (code_score, self.config.code_weight),
            (owner_org_score, self.config.owner_org_weight),
            (parent_score, self.config.parent_weight),
            (timeframe_score, self.config.timeframe_weight),
            (keywords_score, self.config.keywords_weight),
            (relationships_score, self.config.relationships_weight),
            (tags_score, self.config.tags_weight),
        ]);

        let is_match = score >= self.config.threshold;
        MatchResult {
            score,
            is_match,
            confidence: Confidence::classify(score),
            breakdown: MatchBreakdown {
                name_score,
                goals_score,
                code_score,
                owner_org_score,
                parent_score,
                timeframe_score,
                keywords_score,
                relationships_score,
                tags_score,
                deterministic_match: false,
                kind_gate_blocked: false,
            },
        }
    }

    /// One-to-many: results in input order.
    ///
    /// Scores `query` against every entry of `candidates`, preserving
    /// order so result `i` corresponds to `candidates[i]`.
    #[must_use]
    pub fn match_one_to_many(&self, query: &Plan, candidates: &[Plan]) -> Vec<MatchResult> {
        candidates
            .iter()
            .map(|c| self.match_plans(query, c))
            .collect()
    }

    /// One-to-many: `(index, result)` sorted by descending score. Each
    /// pair's `usize` is the candidate's original index.
    #[must_use]
    pub fn rank(&self, query: &Plan, candidates: &[Plan]) -> Vec<(usize, MatchResult)> {
        let mut ranked: Vec<(usize, MatchResult)> = candidates
            .iter()
            .enumerate()
            .map(|(i, c)| (i, self.match_plans(query, c)))
            .collect();
        // Descending by score; `partial_cmp` defensively treats any
        // incomparable pair as Equal rather than panicking.
        ranked.sort_by(|a, b| {
            b.1.score
                .partial_cmp(&a.1.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        ranked
    }

    /// Rank then drop everything below [`MatchConfig`]'s threshold.
    #[must_use]
    pub fn find_matches(&self, query: &Plan, candidates: &[Plan]) -> Vec<(usize, MatchResult)> {
        self.rank(query, candidates)
            .into_iter()
            .filter(|(_, r)| r.is_match)
            .collect()
    }
}

// ─── Deterministic rules ─────────────────────────────────────────

/// The owner key both records must share for the owner-scoped rules:
/// the opaque `owner_org_id`. `owner_org_name` is deliberately NOT a
/// fallback — the owner scope keys solely on the id, never on a fuzzy
/// organization-name comparison.
///
/// `w` is the record to key. Returns the borrowed key, or `None` when
/// `owner_org_id` is unset or names nothing (blank, punctuation only, or a placeholder, AU-251).
fn owner_key(w: &Plan) -> Option<&str> {
    w.owner_org_id.as_deref().filter(|s| !names_nothing(s))
}

/// Whether `s` shows nothing: empty, or only white space and zero-width characters (which Unicode does not count
/// as white space).
fn is_blank(s: &str) -> bool {
    s.chars().all(|c| {
        c.is_whitespace() || matches!(c, '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{feff}')
    })
}

/// What tools write where they have no value (spec §15).
const PLACEHOLDERS: [&str; 9] = [
    "n/a", "n.a.", "na", "tbd", "tbc", "none", "unknown", "null", "nil",
];

/// Whether an identifier value, `code`, `owner_org_id` or `same_as` URL names nothing: no letter or digit, a URL that
/// is a scheme and no more, the all-zero UUID, or one of [`PLACEHOLDERS`], the spaces in it and a `#` before it aside.
fn names_nothing(value: &str) -> bool {
    let mut value = normalize::fold(value);
    value.retain(|c| !c.is_whitespace());
    let word = value.trim_start_matches('#');
    let digits = word
        .trim_start_matches("urn:uuid:")
        .trim_matches(['{', '}'])
        .replace('-', "");
    !value.chars().any(char::is_alphanumeric)
        || value.ends_with("://")
        || PLACEHOLDERS.contains(&word)
        || (digits.len() == 32 && digits.bytes().all(|b| b == b'0'))
}

/// Decide whether the deterministic short-circuit fires for `a` vs `b`
/// (already known to be the same kind). Any single rule is conclusive:
///
/// - `R-0` — a shared value on the same globally-unique identifier scheme.
/// - `R-1` — the same `owner_org_id` and the same normalized `code`.
/// - `R-2` — an overlapping `same_as` identity URL.
fn deterministic_match(a: &Plan, b: &Plan) -> bool {
    // R-0 — any pair of deterministic identifiers shares a value. Owner-
    // scoped / custom schemes are excluded via `is_deterministic`.
    for ai in &a.identifiers {
        if !ai.scheme.is_deterministic() {
            continue;
        }
        if names_nothing(&ai.value) {
            continue;
        }
        let av = normalize::fold(&ai.value);
        for bi in &b.identifiers {
            if ai.scheme == bi.scheme && av == normalize::fold(&bi.value) {
                return true;
            }
        }
    }

    // R-1 — same owner + same normalized code. Requires all four of
    // {owner key, code} on both sides; a code that names nothing (blank,
    // punctuation only, or a placeholder, AU-251) on either side is none.
    if let (Some(ak), Some(bk), Some(ac), Some(bc)) = (
        owner_key(a),
        owner_key(b),
        a.code.as_deref(),
        b.code.as_deref(),
    ) && ak == bk
        && !names_nothing(ac)
        && !names_nothing(bc)
        && normalize::code(ac) == normalize::code(bc)
    {
        return true;
    }

    // R-2 — any same_as URL overlaps (folded + trailing-slash-trimmed).
    for au in &a.same_as {
        // SEC-M2 / AU-251: a URL that names nothing (empty, a bare root `"/"`,
        // `"#"`, a scheme alone) is no identity, so two different plans that
        // share only it do not short-circuit to a certain match. Both sides are
        // asked, as `"https://"` and `"https:/"` normalize alike.
        if names_nothing(au) {
            continue;
        }
        let an = normalize::url(au);
        for bu in b.same_as.iter().filter(|bu| !names_nothing(bu)) {
            if an == normalize::url(bu) {
                return true;
            }
        }
    }

    false
}

// ─── Probabilistic components ────────────────────────────────────

/// How many alternate names of each record are compared with the other's alternate names. Pairing is the one
/// quadratic part of the name score, and the lists can be long.
const MAX_PAIRED_ALIASES: usize = 16;

/// Score the name component for `a` vs `b` in `[0.0, 1.0]`.
///
/// Best Jaro-Winkler (case-insensitive after folding) between the primary
/// names, each primary name and all of the other's alternate names, and the
/// first [`MAX_PAIRED_ALIASES`] alternate names of one with those of the other.
/// Blank alternate names are skipped. Plus a Soundex
/// +[`PHONETIC_BONUS`] (clamped to [`PHONETIC_CEILING`]) on the primary
/// names when they agree phonetically but the literal score is below the
/// ceiling. Name is required, so this component is always present.
fn name_score(a: &Plan, b: &Plan) -> f64 {
    let an = normalize::fold(&a.name);
    let bn = normalize::fold(&b.name);
    let mut best = jaro_winkler(&an, &bn);
    let aliases = |names: &[String]| -> Vec<String> {
        names
            .iter()
            .map(|n| normalize::fold(n))
            .filter(|n| !is_blank(n))
            .collect()
    };
    let (a_alt, b_alt) = (aliases(&a.alternate_names), aliases(&b.alternate_names));
    for alt in &a_alt {
        best = best.max(jaro_winkler(alt, &bn));
    }
    for alt in &b_alt {
        best = best.max(jaro_winkler(&an, alt));
    }
    for x in a_alt.iter().take(MAX_PAIRED_ALIASES) {
        for y in b_alt.iter().take(MAX_PAIRED_ALIASES) {
            best = best.max(jaro_winkler(x, y));
        }
    }
    if best < PHONETIC_CEILING && phonetic::same(&an, &bn) {
        best = (best + PHONETIC_BONUS).min(PHONETIC_CEILING);
    }
    best
}

/// The folded set input for the goals component: each goal's title.
/// Empty titles are dropped by the downstream `fold_set`.
fn goal_titles(w: &Plan) -> Vec<String> {
    w.goals.iter().map(|g| g.title.clone()).collect()
}

/// Score the owner-scoped code component for `a` vs `b`.
///
/// A code only identifies a plan *within* its owning organization,
/// so this is a binary, owner-gated comparison. Both records must carry a
/// code that normalizes to something AND share an `owner_org_id`; otherwise the component is
/// skipped (`None`) so a local code cannot match across owners. Returns
/// `Some(1.0)` for equal normalized codes under the same owner,
/// `Some(0.0)` for differing codes under the same owner, else `None`.
fn code_score(a: &Plan, b: &Plan) -> Option<f64> {
    let (Some(ac), Some(bc)) = (a.code.as_deref(), b.code.as_deref()) else {
        return None;
    };
    // A code with no letter or digit in it, or a placeholder, is missing, not a code that differs or agrees.
    if names_nothing(ac) || names_nothing(bc) {
        return None;
    }
    let (ac, bc) = (normalize::code(ac), normalize::code(bc));
    match (owner_key(a), owner_key(b)) {
        (Some(ak), Some(bk)) if ak == bk => {
            if ac == bc {
                Some(1.0)
            } else {
                Some(0.0)
            }
        }
        _ => None,
    }
}

/// Score the owner-org component for `a` vs `b`.
///
/// Exact match on the opaque `owner_org_id` (case-folded): `Some(1.0)`
/// when both are present and equal, `Some(0.0)` when both present but
/// differ, `None` when either is unset. Keys solely on the id, never on
/// `owner_org_name`.
fn owner_org_score(a: &Plan, b: &Plan) -> Option<f64> {
    match (owner_key(a), owner_key(b)) {
        (Some(x), Some(y)) => Some(if normalize::fold(x) == normalize::fold(y) {
            1.0
        } else {
            0.0
        }),
        _ => None,
    }
}

/// Score the parent plan component for `a` vs `b`.
///
/// Applies to any plan (there is no kind restriction). Both records
/// must carry a non-blank `parent_ref`: `Some(1.0)` when they name the
/// same parent, `Some(0.0)` when they differ, `None` otherwise. Two
/// children of the same parent are mildly more likely to be the same
/// initiative — a supporting signal, never decisive.
fn parent_score(a: &Plan, b: &Plan) -> Option<f64> {
    match (
        a.parent_ref.as_deref().filter(|s| !is_blank(s)),
        b.parent_ref.as_deref().filter(|s| !is_blank(s)),
    ) {
        (Some(x), Some(y)) => Some(if normalize::fold(x) == normalize::fold(y) {
            1.0
        } else {
            0.0
        }),
        _ => None,
    }
}

/// Score the timeframe component for `a` vs `b` by date proximity.
///
/// Compares the records' `start_date` ↔ `start_date` and `target_date` ↔
/// `target_date` where both sides carry a parseable date, applying a
/// Gaussian decay `exp(-(Δdays / σ)² / 2)` to each available pair and
/// averaging. A zero calendar-day gap scores 1.0; the score degrades smoothly with
/// distance (near-misses are not snapped to 0). Returns `None` when no
/// date pair is comparable on both sides. `sigma` is the decay width in
/// calendar days (guarded to a positive value).
fn timeframe_score(a: &Plan, b: &Plan, sigma: f64) -> Option<f64> {
    // Guard against a non-positive σ: fall back to a 1-calendar-day width.
    let sigma_eff = if sigma > 0.0 { sigma } else { 1.0 };
    let pairs = [
        (a.start_date.as_deref(), b.start_date.as_deref()),
        (a.target_date.as_deref(), b.target_date.as_deref()),
    ];
    let mut sum = 0.0_f64;
    let mut count = 0_u32;
    for (left, right) in pairs {
        if let (Some(left), Some(right)) = (left, right)
            && let (Some(left_day), Some(right_day)) = (
                normalize::iso_date_to_days(left),
                normalize::iso_date_to_days(right),
            )
        {
            // The calendar-day gap fits losslessly in `i32` for any realistic date pair;
            // saturate the absurd case, and `f64::from(i32)` is exact (no
            // precision-loss cast).
            let delta = i32::try_from((left_day - right_day).abs()).unwrap_or(i32::MAX);
            let ratio = f64::from(delta) / sigma_eff;
            sum += (-(ratio * ratio) / 2.0).exp();
            count += 1;
        }
    }
    if count == 0 {
        None
    } else {
        Some(sum / f64::from(count))
    }
}

/// Render a record's relationships to a folded token set for the
/// typed-set Jaccard: each link becomes `"<relation>\u{1f}<plan_id>"`
/// so a `DependsOn` link only agrees with a `DependsOn` link to the
/// **same** id. The relation kind is rendered verbatim (no inversion or
/// transitive closure). Empty ids are dropped by the downstream folding.
fn relationship_tokens(rels: &[PlanRelationship]) -> Vec<String> {
    rels.iter()
        .filter(|r| !r.plan_id.trim().is_empty())
        // The id is trimmed: the set folding trims only the ends of the whole token, so a space before the id
        // made the same link two different tokens (AU-98).
        .map(|r| format!("{}\u{1f}{}", relation_label(&r.relation), r.plan_id.trim()))
        .collect()
}

/// A stable label for a [`RelationKind`], used as the typed key in the
/// relationships token set.
fn relation_label(r: &RelationKind) -> String {
    match r {
        RelationKind::ParentOf => "ParentOf".to_string(),
        RelationKind::ChildOf => "ChildOf".to_string(),
        RelationKind::DependsOn => "DependsOn".to_string(),
        RelationKind::BlockedBy => "BlockedBy".to_string(),
        RelationKind::Supersedes => "Supersedes".to_string(),
        RelationKind::SupersededBy => "SupersededBy".to_string(),
        RelationKind::SimilarTo => "SimilarTo".to_string(),
        RelationKind::RelatedTo => "RelatedTo".to_string(),
        RelationKind::Custom(s) => format!("Custom:{}", s.trim()),
    }
}

/// Jaccard similarity over two string sets, **lenient** on emptiness:
/// `None` only when *both* sides are empty, `Some(0.0)` when exactly one
/// side is populated. Used for `goals` and `keywords`.
fn set_jaccard(a: &[String], b: &[String]) -> Option<f64> {
    if a.is_empty() && b.is_empty() {
        return None;
    }
    let a_set = normalize::fold_set(a);
    let b_set = normalize::fold_set(b);
    if a_set.is_empty() && b_set.is_empty() {
        return None;
    }
    if a_set.is_empty() || b_set.is_empty() {
        return Some(0.0);
    }
    Some(jaccard(&a_set, &b_set))
}

/// Jaccard similarity over two string sets, **strict** on emptiness:
/// `None` when *either* side is empty (the component does not
/// participate). Used for `relationships` and `tags` — a supporting
/// signal that only speaks when both records carry the data.
fn set_jaccard_strict(a: &[String], b: &[String]) -> Option<f64> {
    let a_set = normalize::fold_set(a);
    let b_set = normalize::fold_set(b);
    if a_set.is_empty() || b_set.is_empty() {
        return None;
    }
    Some(jaccard(&a_set, &b_set))
}

/// `|A ∩ B| / |A ∪ B|` over two non-empty, deduplicated sets.
fn jaccard(a_set: &[String], b_set: &[String]) -> f64 {
    let inter: usize = a_set.iter().filter(|x| b_set.contains(x)).count();
    let union: usize = a_set.len() + b_set.len() - inter;
    if union == 0 {
        0.0
    } else {
        f64::from(u32::try_from(inter).unwrap_or(u32::MAX))
            / f64::from(u32::try_from(union).unwrap_or(u32::MAX))
    }
}

// ─── Tests ───────────────────────────────────────────────────────

#[cfg(test)]
mod tests {

    // ---- Tests added to kill mutants cargo-mutants found surviving (2026-11-17) ----

    #[test]
    fn the_engine_lends_out_the_configuration_it_was_built_with() {
        let engine = MatchingEngine::new(MatchConfig {
            threshold: 0.42,
            ..MatchConfig::default()
        });
        assert!((engine.config().threshold - 0.42).abs() < 1e-12);
    }

    #[test]
    fn one_to_many_keeps_input_order_rank_sorts_and_find_matches_filters() {
        let engine = MatchingEngine::default_config();
        let query = project("Apollo launch");
        let candidates = [
            project("Zebra farm"),
            project("Apollo launch"),
            project("Apollo lunch"),
        ];
        let all = engine.match_one_to_many(&query, &candidates);
        assert_eq!(all.len(), 3);
        assert!(all[1].score > all[0].score, "result i is candidate i");
        let ranked = engine.rank(&query, &candidates);
        assert_eq!(ranked.iter().map(|(i, _)| *i).collect::<Vec<_>>()[0], 1);
        assert_eq!(ranked.len(), 3);
        assert!(ranked.windows(2).all(|w| w[0].1.score >= w[1].1.score));
        let found = engine.find_matches(&query, &candidates);
        assert!(!found.is_empty());
        assert!(found.iter().all(|(_, r)| r.is_match));
        assert!(
            found.iter().all(|(i, _)| *i != 0),
            "the unrelated candidate is dropped"
        );
    }

    #[test]
    fn a_shared_value_under_two_different_schemes_is_not_deterministic() {
        let mut a = project("A");
        let mut b = project("B");
        a.identifiers = vec![ident(IdentifierScheme::JiraProjectKey, "ABC")];
        b.identifiers = vec![ident(IdentifierScheme::AsanaGid, "ABC")];
        assert!(!deterministic_match(&a, &b));
        b.identifiers = vec![ident(IdentifierScheme::JiraProjectKey, "abc")];
        assert!(deterministic_match(&a, &b));
    }

    #[test]
    fn a_phonetic_agreement_adds_exactly_the_bonus_below_the_ceiling() {
        let (a, b) = (project("Robert"), project("Rupert"));
        let literal = jaro_winkler(&normalize::fold("Robert"), &normalize::fold("Rupert"));
        assert!(
            literal + PHONETIC_BONUS < PHONETIC_CEILING,
            "the pair must sit below the ceiling"
        );
        assert!((name_score(&a, &b) - (literal + PHONETIC_BONUS)).abs() < 1e-12);
    }

    #[test]
    fn the_code_component_needs_two_codes_and_one_owner() {
        let with = |code: Option<&str>, owner: Option<&str>| {
            let mut p = project("P");
            p.code = code.map(Into::into);
            p.owner_org_id = owner.map(Into::into);
            p
        };
        let same = with(Some("X-1"), Some("o1"));
        assert_eq!(code_score(&same, &with(Some("x 1"), Some("o1"))), Some(1.0));
        assert_eq!(code_score(&same, &with(Some("Y-2"), Some("o1"))), Some(0.0));
        assert_eq!(code_score(&same, &with(Some("X-1"), Some("o2"))), None);
        assert_eq!(code_score(&same, &with(Some(""), Some("o1"))), None);
        assert_eq!(code_score(&with(Some(""), Some("o1")), &same), None);
        assert_eq!(code_score(&same, &with(None, Some("o1"))), None);
    }

    #[test]
    fn a_zero_sigma_falls_back_to_one_day_and_pairs_are_averaged() {
        let dated = |start: &str, target: &str| {
            let mut p = project("P");
            p.start_date = Some(start.into());
            p.target_date = Some(target.into());
            p
        };
        let a = dated("2026-01-01", "2026-06-01");
        let b = dated("2026-01-02", "2026-06-01");
        // One day apart at sigma 1: exp(-1/2); the target pair scores 1.0; the mean of the two.
        let expected = f64::midpoint(f64::exp(-0.5), 1.0);
        assert!((timeframe_score(&a, &b, 0.0).unwrap() - expected).abs() < 1e-12);
        assert!((timeframe_score(&a, &b, 1.0).unwrap() - expected).abs() < 1e-12);
    }

    use super::*;
    use crate::plan::{
        Goal, IdentifierScheme, PlanIdentifier, PlanKind, PlanPhase, PlanRelationship, PlanStatus,
    };

    fn ident(scheme: IdentifierScheme, value: &str) -> PlanIdentifier {
        PlanIdentifier {
            scheme,
            value: value.into(),
        }
    }

    fn project(name: &str) -> Plan {
        Plan::new(name)
    }

    // Pins the unified model: there is no kind gate. Two plans with
    // different (optional) kinds but an identical name score as a normal
    // probabilistic match; `kind_gate_blocked` is always false.
    #[test]
    fn different_kinds_still_match() {
        let engine = MatchingEngine::default_config();
        let mut a = Plan::new("Apollo");
        a.kind = Some(PlanKind::Portfolio);
        let mut b = Plan::new("Apollo");
        b.kind = Some(PlanKind::Project);
        let r = engine.match_plans(&a, &b);
        assert!(r.score >= 0.99, "got {}", r.score);
        assert!(r.is_match);
        assert!(!r.breakdown.kind_gate_blocked);
        assert!(r.breakdown.name_score.is_some());
    }

    // Pins that a shared deterministic id pins to 1.0 regardless of kind:
    // the gate no longer suppresses a cross-kind deterministic match.
    #[test]
    fn shared_id_matches_across_kinds() {
        let engine = MatchingEngine::default_config();
        let mut a = Plan::new("A");
        a.kind = Some(PlanKind::Product);
        let mut b = Plan::new("B");
        b.kind = Some(PlanKind::Program);
        a.identifiers.push(ident(IdentifierScheme::Uuid, "shared"));
        b.identifiers.push(ident(IdentifierScheme::Uuid, "shared"));
        let r = engine.match_plans(&a, &b);
        assert!(!r.breakdown.kind_gate_blocked);
        assert!(r.breakdown.deterministic_match);
        assert!((r.score - 1.0).abs() < 1e-9);
    }

    // Pins: identical same-kind names drive the probabilistic score ~1.0.
    #[test]
    fn identical_plans_score_high() {
        let engine = MatchingEngine::default_config();
        let a = project("Apollo platform migration");
        let b = project("Apollo platform migration");
        let r = engine.match_plans(&a, &b);
        assert!(r.score >= 0.99, "got {}", r.score);
        assert!(r.is_match);
    }

    // Pins R-0: a shared deterministic id pins to 1.0 / deterministic.
    #[test]
    fn deterministic_id_short_circuits() {
        let engine = MatchingEngine::default_config();
        let mut a = project("A");
        let mut b = project("Totally Different");
        a.identifiers
            .push(ident(IdentifierScheme::JiraProjectKey, "APOLLO"));
        b.identifiers
            .push(ident(IdentifierScheme::JiraProjectKey, "apollo"));
        let r = engine.match_plans(&a, &b);
        assert!((r.score - 1.0).abs() < 1e-9);
        assert!(r.breakdown.deterministic_match);
    }

    // Pins the owner gate on code: no owner → no short-circuit; different
    // owners → component skipped; same owner → conclusive.
    #[test]
    fn owner_scoped_code_does_not_cross_owners() {
        let mut a = project("A");
        let mut b = project("B");
        a.code = Some("PROJ-2026".into());
        b.code = Some("PROJ-2026".into());
        assert!(!deterministic_match(&a, &b));
        a.owner_org_id = Some("organization:1".into());
        b.owner_org_id = Some("organization:2".into());
        assert_eq!(code_score(&a, &b), None);
        b.owner_org_id = Some("organization:1".into());
        assert!(deterministic_match(&a, &b));
    }

    /// AU-14: an owner of spaces, or a code with nothing in it, is missing, not shared.
    #[test]
    fn blank_owners_and_empty_codes_are_missing_not_matching() {
        let engine = MatchingEngine::default_config();
        let with = |name: &str, owner: &str, code: &str| {
            let mut p = project(name);
            p.owner_org_id = Some(owner.into());
            p.code = Some(code.into());
            p
        };
        for blank in ["", "   ", "\t\u{a0}\u{3000}", "\u{200b}\u{2060}\u{feff}"] {
            let (a, b) = (
                with("Warehouse", blank, "001"),
                with("Orchid", blank, "001"),
            );
            let r = engine.match_plans(&a, &b);
            assert!(!r.breakdown.deterministic_match, "{blank:?}");
            assert_eq!(
                (r.breakdown.code_score, r.breakdown.owner_org_score),
                (None, None),
                "{blank:?}"
            );
        }
        // Codes of punctuation only normalize to nothing, under a real owner.
        let r = engine.match_plans(
            &with("Warehouse", "org:1", "--"),
            &with("Orchid", "org:1", " . "),
        );
        assert!(!r.breakdown.deterministic_match);
        assert_eq!(r.breakdown.code_score, None);
        // A real shared owner and code are still conclusive.
        let r = engine.match_plans(
            &with("Warehouse", "org:1", "001"),
            &with("Orchid", "org:1", "0-01"),
        );
        assert!(r.breakdown.deterministic_match);
    }

    /// AU-15: alternate names are compared with each other, blank ones are not evidence, and the pairing is capped.
    #[test]
    fn alternate_names_are_compared_with_each_other() {
        let engine = MatchingEngine::default_config();
        let with = |name: &str, aliases: &[&str]| {
            let mut p = project(name);
            p.alternate_names = aliases.iter().map(|s| (*s).to_string()).collect();
            p
        };
        let score = |a: &Plan, b: &Plan| engine.match_plans(a, b).breakdown.name_score;
        let (a, b) = (
            with("Warehouse", &["Bluebird"]),
            with("Orchid", &[" BLUEBIRD "]),
        );
        assert_eq!((score(&a, &b), score(&b, &a)), (Some(1.0), Some(1.0)));
        assert!(engine.match_plans(&a, &b).is_match);
        // Two blank aliases are not a shared name.
        let (a, b) = (
            with("Warehouse", &["  ", "\u{200b}"]),
            with("Orchid", &["", "\u{200b}"]),
        );
        let plain = score(&project("Warehouse"), &project("Orchid"));
        assert_eq!(score(&a, &b), plain);
        // The first sixteen non-blank aliases of each side are paired; one beyond them is not.
        let many = |shared_at: usize| {
            let mut names: Vec<String> = (0..20).map(|n| format!("zq{n}")).collect();
            names.insert(0, " ".into());
            names[shared_at + 1] = "Bluebird".into();
            let mut p = project("Warehouse");
            p.alternate_names = names;
            p
        };
        let other = with("Orchid", &["Bluebird"]);
        assert_eq!(score(&many(15), &other), Some(1.0));
        assert!(score(&many(16), &other) < Some(1.0));
        assert!(score(&other, &many(16)) < Some(1.0));
    }

    // Pins R-2: an overlapping same_as URL short-circuits (whitespace ok).
    #[test]
    fn same_as_overlap_short_circuits() {
        let engine = MatchingEngine::default_config();
        let mut a = project("Alpha");
        let mut b = project("Omega");
        a.same_as = vec!["https://pm.example.com/p/APOLLO".into()];
        b.same_as = vec!["  https://pm.example.com/p/APOLLO/  ".into()];
        let r = engine.match_plans(&a, &b);
        assert!((r.score - 1.0).abs() < 1e-9);
    }

    // SEC-M2: a bare root `same_as` URL (`"/"`, which `normalize::url`
    // deliberately keeps non-empty) is not identity evidence — two
    // DIFFERENT plans sharing only `"/"` must NOT short-circuit,
    // while a real shared URL still does.
    #[test]
    fn trivial_root_same_as_does_not_short_circuit() {
        let engine = MatchingEngine::default_config();
        let mut root_a = project("Alpha");
        let mut root_b = project("Omega");
        root_a.same_as = vec!["/".into()];
        root_b.same_as = vec!["/".into()];
        assert!(!deterministic_match(&root_a, &root_b));
        let r = engine.match_plans(&root_a, &root_b);
        assert!(!r.breakdown.deterministic_match);
        assert!(!r.is_match, "got {}", r.score);

        // Positive control: a real shared identity URL still short-circuits.
        let mut url_a = project("Alpha");
        let mut url_b = project("Omega");
        url_a.same_as = vec!["https://pm.example.com/p/APOLLO".into()];
        url_b.same_as = vec!["https://pm.example.com/p/APOLLO".into()];
        assert!(deterministic_match(&url_a, &url_b));
    }

    // AU-251: what a tool writes where it has no identifier is not identity evidence, under R-0 or R-2.
    #[test]
    fn a_placeholder_identifier_or_url_does_not_short_circuit() {
        let engine = MatchingEngine::default_config();
        let with = |name: &str, value: &str| {
            let mut p = project(name);
            p.identifiers = vec![PlanIdentifier {
                scheme: IdentifierScheme::JiraProjectKey,
                value: value.into(),
            }];
            p.same_as = vec![value.into()];
            p
        };
        for nothing in [
            "-",
            "#",
            " -- ",
            "N/A",
            "n/a",
            "na",
            "TBD",
            "None",
            " unknown ",
            "https://",
            "Ｎ／Ａ",
            "#N/A",
            "N.A.",
            "N / A",
            "TBC",
            "null",
            "Nil",
            "00000000-0000-0000-0000-000000000000",
            "{00000000-0000-0000-0000-000000000000}",
            "urn:uuid:00000000-0000-0000-0000-000000000000",
            "00000000000000000000000000000000",
            "{00000000000000000000000000000000}",
            "urn:uuid:00000000000000000000000000000000",
        ] {
            let (a, b) = (with("Roof repair", nothing), with("Payroll audit", nothing));
            assert!(!deterministic_match(&a, &b), "{nothing:?}");
            assert!(!engine.match_plans(&a, &b).is_match, "{nothing:?}");
        }
        // Each rule alone, so that neither hides the other.
        for value in ["N/A", "#"] {
            let (mut a, mut b) = (with("Roof repair", value), with("Payroll audit", value));
            a.same_as.clear();
            b.same_as.clear();
            assert!(!deterministic_match(&a, &b), "R-0 {value:?}");
            let (mut a, mut b) = (with("Roof repair", value), with("Payroll audit", value));
            a.identifiers.clear();
            b.identifiers.clear();
            assert!(!deterministic_match(&a, &b), "R-2 {value:?}");
        }
        // The same value in either order, and a value that only holds a placeholder's letters is a real one.
        let mut bare = project("Roof repair");
        bare.same_as = vec!["https:/".into()];
        let mut scheme_only = project("Payroll audit");
        scheme_only.same_as = vec!["https://".into()];
        assert!(!deterministic_match(&bare, &scheme_only));
        assert!(!deterministic_match(&scheme_only, &bare));
        for real in [
            "NAB",
            "N-A-1",
            "none-such",
            "0",
            "#1",
            "00000000-0000-0000-0000-000000000001",
            "123e4567e89b12d3a456426614174000",
        ] {
            let (a, b) = (with("Roof repair", real), with("Payroll audit", real));
            assert!(deterministic_match(&a, &b), "{real:?}");
        }
    }

    // AU-251: a placeholder in place of a code is no code, under R-1 and in the code component.
    #[test]
    fn a_placeholder_code_proves_nothing() {
        let engine = MatchingEngine::default_config();
        let with = |name: &str, code: &str| {
            let mut p = project(name);
            p.owner_org_id = Some("org:1".into());
            p.code = Some(code.into());
            p
        };
        for nothing in ["TBD", "N/A", "NA", "none", "unknown", "null", "#N/A"] {
            let r = engine.match_plans(
                &with("Roof repair", nothing),
                &with("Payroll audit", nothing),
            );
            assert!(!r.breakdown.deterministic_match, "{nothing:?}");
            assert_eq!(r.breakdown.code_score, None, "{nothing:?}");
            assert!(!r.is_match, "{nothing:?} got {}", r.score);
        }
        // One placeholder is enough, whichever side holds it.
        let (a, b) = (with("Roof repair", "N-A"), with("Payroll audit", "N/A"));
        for (a, b) in [(&a, &b), (&b, &a)] {
            let r = engine.match_plans(a, b);
            assert!(!r.breakdown.deterministic_match);
            assert_eq!(r.breakdown.code_score, None);
        }
        // A code that only holds a placeholder's letters is a real one.
        let r = engine.match_plans(&with("Roof repair", "NAB"), &with("Payroll audit", "NAB"));
        assert!(r.breakdown.deterministic_match);
        // The component still scores two real codes that differ.
        let r = engine.match_plans(&with("Roof repair", "NAB"), &with("Payroll audit", "NBA"));
        assert_eq!(r.breakdown.code_score, Some(0.0));
    }

    // AU-251: a placeholder in place of an owner is no owner: no R-1, no code or owner component.
    #[test]
    fn a_placeholder_owner_proves_nothing() {
        let engine = MatchingEngine::default_config();
        let with = |name: &str, owner: &str| {
            let mut p = project(name);
            p.owner_org_id = Some(owner.into());
            p.code = Some("001".into());
            p
        };
        for nothing in ["N/A", "TBD", "-", "#", "unknown", "null"] {
            let r = engine.match_plans(
                &with("Roof repair", nothing),
                &with("Payroll audit", nothing),
            );
            assert!(!r.breakdown.deterministic_match, "{nothing:?}");
            assert_eq!(r.breakdown.code_score, None, "{nothing:?}");
            assert_eq!(r.breakdown.owner_org_score, None, "{nothing:?}");
            assert!(!r.is_match, "{nothing:?} got {}", r.score);
        }
        // One placeholder is enough, whichever side holds it: nothing to compare, not a mismatch.
        let (a, b) = (with("Roof repair", "org:1"), with("Payroll audit", "N/A"));
        for (a, b) in [(&a, &b), (&b, &a)] {
            let r = engine.match_plans(a, b);
            assert_eq!(r.breakdown.code_score, None);
            assert_eq!(r.breakdown.owner_org_score, None);
        }
        // A real owner still short-circuits.
        let r = engine.match_plans(&with("Roof repair", "NAB"), &with("Payroll audit", "NAB"));
        assert!(r.breakdown.deterministic_match);
    }

    // Pins the goals component: shared goal titles (folded) score 1.0.
    #[test]
    fn goals_corroborate() {
        let engine = MatchingEngine::default_config();
        let mut a = project("Apollo platform migration");
        let mut b = project("Apollo platform migrate");
        a.goals = vec![Goal {
            title: "Cut latency".into(),
            ..Default::default()
        }];
        b.goals = vec![Goal {
            title: "CUT LATENCY".into(),
            ..Default::default()
        }];
        let r = engine.match_plans(&a, &b);
        assert_eq!(r.breakdown.goals_score, Some(1.0));
    }

    // Pins the owner-org exact component (1.0 / 0.0 / None).
    #[test]
    fn owner_org_exact_and_mismatch() {
        let mut a = project("A");
        let mut b = project("B");
        a.owner_org_id = Some("organization:9a2f".into());
        b.owner_org_id = Some("organization:9a2f".into());
        assert_eq!(owner_org_score(&a, &b), Some(1.0));
        b.owner_org_id = Some("organization:bbbb".into());
        assert_eq!(owner_org_score(&a, &b), Some(0.0));
        b.owner_org_id = None;
        assert_eq!(owner_org_score(&a, &b), None);
    }

    // Pins the parent component: any two plans with a parent_ref
    // compare it exactly (matching parents → 1.0, differing → 0.0);
    // absent on either side → None. There is no kind-based skip.
    #[test]
    fn parent_component_compares_refs() {
        let mut a = project("A");
        let mut b = project("B");
        a.parent_ref = Some("parent-1".into());
        b.parent_ref = Some("parent-1".into());
        assert_eq!(parent_score(&a, &b), Some(1.0));
        b.parent_ref = Some("parent-2".into());
        assert_eq!(parent_score(&a, &b), Some(0.0));
        // Absent on one side → not comparable.
        b.parent_ref = None;
        assert_eq!(parent_score(&a, &b), None);
        // A blank one is absent too: two of them are not the same parent (AU-43).
        for blank in ["", "  ", "\t", "\u{200b}"] {
            a.parent_ref = Some(blank.into());
            b.parent_ref = Some(blank.into());
            assert_eq!(parent_score(&a, &b), None, "{blank:?}");
            b.parent_ref = Some("parent-1".into());
            assert_eq!(parent_score(&a, &b), None, "{blank:?}");
        }
    }

    // Pins the timeframe Gaussian: equal dates → 1.0, a σ-sized gap →
    // ≈0.607, no comparable pair → None.
    #[test]
    fn timeframe_gaussian_decay() {
        let mut a = project("A");
        let mut b = project("B");
        a.start_date = Some("2026-01-01".into());
        b.start_date = Some("2026-01-01".into());
        assert!((timeframe_score(&a, &b, 90.0).unwrap() - 1.0).abs() < 1e-9);
        // A 90-calendar-day gap at σ=90 → exp(-0.5) ≈ 0.6065.
        b.start_date = Some("2026-04-01".into()); // +90 calendar days
        let s = timeframe_score(&a, &b, 90.0).unwrap();
        assert!((s - (-0.5_f64).exp()).abs() < 1e-6, "got {s}");
        // No comparable date pair → None.
        let plain_a = project("A");
        let plain_b = project("B");
        assert_eq!(timeframe_score(&plain_a, &plain_b, 90.0), None);
    }

    // Pins relationships typed-set Jaccard: same (relation, id) agrees;
    // a different relation kind to the same id does not; strict-empty.
    #[test]
    fn a_relationship_token_ignores_white_space_around_its_id_and_custom_label() {
        let link = |relation: RelationKind, id: &str| {
            relationship_tokens(&[PlanRelationship {
                relation,
                plan_id: id.into(),
            }])
        };
        assert_eq!(
            link(RelationKind::DependsOn, " plan-1 "),
            link(RelationKind::DependsOn, "plan-1")
        );
        assert_eq!(
            link(RelationKind::Custom(" funds ".into()), "\tplan-1"),
            link(RelationKind::Custom("funds".into()), "plan-1")
        );
        assert_eq!(
            set_jaccard_strict(
                &link(RelationKind::DependsOn, " plan-1"),
                &link(RelationKind::DependsOn, "plan-1")
            ),
            Some(1.0)
        );
    }

    #[test]
    fn relationships_typed_set_jaccard() {
        let a = relationship_tokens(&[PlanRelationship {
            relation: RelationKind::DependsOn,
            plan_id: "p2".into(),
        }]);
        let b = relationship_tokens(&[PlanRelationship {
            relation: RelationKind::DependsOn,
            plan_id: "p2".into(),
        }]);
        assert_eq!(set_jaccard_strict(&a, &b), Some(1.0));
        // Different relation to the same id → no overlap.
        let c = relationship_tokens(&[PlanRelationship {
            relation: RelationKind::BlockedBy,
            plan_id: "p2".into(),
        }]);
        assert_eq!(set_jaccard_strict(&a, &c), Some(0.0));
        // Strict emptiness: either side empty → None.
        assert_eq!(set_jaccard_strict(&a, &[]), None);
        assert_eq!(set_jaccard_strict(&[], &[]), None);
    }

    // Pins tags strict Jaccard: partial overlap is the ratio; either side
    // empty is None (NOT 0.0 — strict semantics).
    #[test]
    fn tags_strict_jaccard() {
        let a = vec!["q3".to_string(), "fast-track".to_string()];
        let b = vec!["Q3".to_string()];
        assert!((set_jaccard_strict(&a, &b).unwrap() - 0.5).abs() < 1e-9);
        assert_eq!(set_jaccard_strict(&a, &[]), None);
    }

    // Pins keywords lenient Jaccard: one side populated → 0.0; both empty
    // → None.
    #[test]
    fn keywords_lenient_jaccard() {
        let a = vec!["migration".to_string()];
        assert_eq!(set_jaccard(&a, &[]), Some(0.0));
        assert_eq!(set_jaccard(&[], &[]), None);
    }

    // Pins that status is never scored (informational-only): flipping the
    // status leaves the score unchanged.
    #[test]
    fn status_is_not_scored() {
        let engine = MatchingEngine::default_config();
        let mut a = project("Apollo platform migration");
        let mut b = project("Apollo platform migration");
        a.status = Some(PlanStatus::Active);
        b.status = Some(PlanStatus::Completed);
        let differing = engine.match_plans(&a, &b).score;
        b.status = Some(PlanStatus::Active);
        let same = engine.match_plans(&a, &b).score;
        assert!((differing - same).abs() < 1e-9);
    }

    // Pins that the project phase is never scored, for the same reason
    // status is not: two systems describing one initiative routinely
    // disagree about which phase it is in, and the phase is the field
    // most likely to differ. Scoring it would make the matcher worse
    // exactly where records are hardest to reconcile.
    #[test]
    fn phase_is_not_scored() {
        let engine = MatchingEngine::default_config();
        let mut a = project("Apollo platform migration");
        let mut b = project("Apollo platform migration");
        a.phase = Some(PlanPhase::Initiating);
        b.phase = Some(PlanPhase::Closing);
        let differing = engine.match_plans(&a, &b).score;
        b.phase = Some(PlanPhase::Initiating);
        let same = engine.match_plans(&a, &b).score;
        assert!((differing - same).abs() < 1e-9);
    }

    // Pins the negative case: dissimilar same-kind names with no
    // corroboration fall below threshold and into the Low band.
    #[test]
    fn unrelated_plans_score_low() {
        let engine = MatchingEngine::default_config();
        let a = project("Apollo platform migration");
        let b = project("Cafeteria refit programme");
        let r = engine.match_plans(&a, &b);
        assert!(!r.is_match, "got {}", r.score);
        assert_eq!(r.confidence, Confidence::Low);
    }

    // Pins the one-to-many surface: rank sorts best-first, find_matches
    // filters by threshold, empty candidates handled.
    #[test]
    fn rank_and_find_matches() {
        let engine = MatchingEngine::default_config();
        let query = project("Apollo platform migration");
        let cands = vec![
            project("Cafeteria refit programme"),
            project("Apollo platform migration"),
        ];
        let ranked = engine.rank(&query, &cands);
        assert_eq!(ranked[0].0, 1);
        let matches = engine.find_matches(&query, &cands);
        assert!(matches.iter().all(|(_, r)| r.is_match));
        assert!(engine.match_one_to_many(&query, &[]).is_empty());
    }
}
