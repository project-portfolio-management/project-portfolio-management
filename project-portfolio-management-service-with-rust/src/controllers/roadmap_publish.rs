//! Publishing a public product roadmap's pending changes as one change set (RE-2).
//!
//! * `POST /api/plans/{pid}/roadmap/publish/preview`: what publishing this change set would change, and what
//!   conflicts; writes nothing.
//! * `POST /api/plans/{pid}/roadmap/publish`: every change, in one transaction with one audit row per record and kind of change, or
//!   none of them.
//!
//! An editor gathers changes in the browser. Each changed field carries its **base**, the value the editor first saw,
//! and its **value**, what the editor wants. A field **conflicts** when its stored value is now neither the base nor
//! the value: someone else changed it to something else meanwhile. (A field someone else already changed to the same
//! value is not a conflict; it is simply already done.) Any conflict refuses the whole set with `409`, naming each
//! conflicting field with its base, value and current value. Values are compared as they would be stored: trimmed
//! text, an empty text as none, lists as given.
//!
//! A change set may also translate the roadmap and its items, remove items (each with the item's fields as first seen,
//! so a change to it meanwhile is a conflict), and order placements (each touched placement's item ids as first seen
//! and as wanted; an item moves between placements by leaving one order and joining another) (RE-37).
//!
//! A change set may also add items (`new`). The routes are `POST`s, so an `Idempotency-Key` makes a retry whose first
//! answer was lost return that answer instead of writing twice (BR-1).

use std::collections::{BTreeMap, BTreeSet};

use crate::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::public_roadmaps::{self as pr, ItemPayload};
use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::models::_entities::public_roadmap_items as items;
use crate::models::_entities::public_roadmaps as roadmaps;
use crate::models::audit_logs::Model as AuditModel;
use crate::public_roadmap::{self as rules, Detail};

/// The roadmap's own fields a change set may change.
pub const ROADMAP_FIELDS: [&str; 6] = [
    "title",
    "slug",
    "vision",
    "service_description",
    "category_pid",
    "published",
];
/// An item's fields a change set may change.
pub const ITEM_FIELDS: [&str; 8] = [
    "title",
    "description",
    "expected_outcome",
    "phase",
    "tags",
    "organization_pids",
    "details",
    "placement",
];

/// One changed field: what the editor first saw, and what it wants.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub(crate) struct FieldChange {
    /// The value when the editor first read it.
    base: Value,
    /// The value the editor wants.
    value: Value,
}

/// A change to an existing item.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub(crate) struct ItemChange {
    /// The item.
    pid: Uuid,
    /// Field name to change.
    #[serde(default)]
    fields: BTreeMap<String, FieldChange>,
    /// Language code to translatable field to change; a `value` of `null` or `""` removes that translation.
    #[serde(default)]
    translations: Translations,
}

/// Language code to field to change.
type Translations = BTreeMap<String, BTreeMap<String, TranslationChange>>;

/// One changed translation.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub(crate) struct TranslationChange {
    /// The translation when the editor first read it; `null` when there was none.
    base: Value,
    /// The translation wanted; `null` or `""` removes it.
    value: Value,
    /// The text it was translated from, as the editor saw it; needed unless `value` removes the translation. When the
    /// record has another text by now, the translation is kept as needing review.
    #[serde(default)]
    source: Value,
}

/// An item to remove.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub(crate) struct Removal {
    /// The item.
    pid: Uuid,
    /// Each of the item's fields, and its `translations`, as the editor first saw them: one changed since is a conflict.
    base: BTreeMap<String, Value>,
}

/// The order of one touched placement.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub(crate) struct OrderChange {
    /// The placement; `null` for the unplaced items.
    placement: Option<String>,
    /// Its items' ids in the order the editor first saw.
    base: Vec<Uuid>,
    /// Its items' ids in the order wanted, with the items moved into it and without those moved out or removed.
    value: Vec<Uuid>,
}

/// A change set.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ChangeSet {
    /// The roadmap's own fields: field name to change.
    #[serde(default)]
    roadmap: BTreeMap<String, FieldChange>,
    /// Changes to existing items.
    #[serde(default)]
    items: Vec<ItemChange>,
    /// Items to add, each as `POST …/roadmap/items` takes it.
    #[serde(default)]
    new: Vec<ItemPayload>,
    /// The roadmap's own translations: language code to field to change.
    #[serde(default)]
    translations: Translations,
    /// Items to remove.
    #[serde(default)]
    removed: Vec<Removal>,
    /// The order of every placement an item moves within, out of or into.
    #[serde(default)]
    order: Vec<OrderChange>,
}

/// A field's value as it would be stored, or what is wrong with it.
///
/// # Errors
///
/// A message when the value has the wrong type for the field.
pub fn normal(field: &str, v: &Value) -> std::result::Result<Value, String> {
    let text = |v: &Value| match v {
        Value::Null => Ok(Value::Null),
        Value::String(s) => Ok(json!(rules::stored_text(Some(s)))),
        _ => Err(format!("{field} is text or null")),
    };
    match field {
        "title"
        | "slug"
        | "description"
        | "expected_outcome"
        | "phase"
        | "vision"
        | "service_description" => text(v),
        "tags" => serde_json::from_value::<Vec<String>>(v.clone())
            .map(|t| json!(rules::stored_tags(&t)))
            .map_err(|_| "tags is a list of text".to_string()),
        "details" => serde_json::from_value::<Vec<Detail>>(v.clone())
            .map(|d| json!(rules::stored_details(&d)))
            .map_err(|_| "details is a list of { text, level }".to_string()),
        "organization_pids" => serde_json::from_value::<Vec<Uuid>>(v.clone())
            .map(|o| {
                let mut seen = Vec::new();
                for p in o {
                    if !seen.contains(&p) {
                        seen.push(p);
                    }
                }
                json!(seen)
            })
            .map_err(|_| "organization_pids is a list of ids".to_string()),
        "category_pid" => serde_json::from_value::<Option<Uuid>>(v.clone())
            .map(|c| json!(c))
            .map_err(|_| "category_pid is an id or null".to_string()),
        "published" => v
            .as_bool()
            .map(|b| json!(b))
            .ok_or_else(|| "published is true or false".to_string()),
        "placement" => match v {
            Value::Null => Ok(Value::Null),
            Value::String(p) if rules::is_placement(p) => Ok(json!(p)),
            _ => Err(format!(
                "placement is one of {}, or null",
                rules::PLACEMENTS.join(", ")
            )),
        },
        other => Err(format!("`{other}` cannot be changed here")),
    }
}

/// Whether a field conflicts: its current value is neither the base the editor saw nor the value it wants.
#[must_use]
pub fn conflicts(base: &Value, value: &Value, current: &Value) -> bool {
    current != base && current != value
}

/// The roadmap's current value of a field, as stored.
fn roadmap_current(r: &roadmaps::Model, field: &str) -> Value {
    match field {
        "title" => json!(r.title),
        "slug" => json!(r.slug),
        "vision" => json!(r.vision),
        "service_description" => json!(r.service_description),
        "category_pid" => json!(r.category_pid),
        "published" => json!(r.published),
        _ => Value::Null,
    }
}

/// An item's current value of a field, as stored.
fn item_current(i: &items::Model, field: &str) -> Value {
    match field {
        "title" => json!(i.title),
        "description" => json!(i.description),
        "expected_outcome" => json!(i.expected_outcome),
        "phase" => json!(i.phase),
        "tags" => i.tags.clone(),
        "organization_pids" => json!(i.organization_pids),
        "details" => i.details.clone(),
        "placement" => json!(i.placement),
        _ => Value::Null,
    }
}

/// What a change set would do: the fields that change, the items added, and the conflicts and problems that refuse
/// it. Built once and used by both the preview and the publish, so the two cannot disagree.
#[derive(Debug, Default)]
struct Plan {
    /// Roadmap field to its new value.
    roadmap: BTreeMap<String, Value>,
    /// The roadmap's translations as they will be stored, when they change.
    translations: Option<Translated>,
    /// Item to its changed fields and their new values.
    items: Vec<(items::Model, BTreeMap<String, Value>)>,
    /// Item to its translations as they will be stored.
    item_translations: Vec<(items::Model, Translated)>,
    removed: Vec<items::Model>,
    /// Placement to its items' ids before and after.
    order: Vec<(Option<String>, Vec<Uuid>, Vec<Uuid>)>,
    /// What the preview reports: one entry per changed field.
    changes: Vec<Value>,
    conflicts: Vec<Value>,
    problems: Vec<String>,
}

/// A record's translations as they will be stored, and the languages that change.
#[derive(Debug)]
struct Translated {
    stored: Value,
    languages: Vec<String>,
}

/// Work out a change set against what is stored now.
async fn plan(
    tx: &mut crate::db::Tx,
    r: &roadmaps::Model,
    list: &[items::Model],
    set: &ChangeSet,
) -> Result<Plan> {
    let mut p = Plan::default();
    plan_roadmap(tx, r, set, &mut p).await?;
    plan_items(tx, list, set, &mut p).await?;
    plan_removals(list, set, &mut p);
    plan_order(list, set, &mut p);
    for (n, item) in set.new.iter().enumerate() {
        let found = pr::item_problems(tx, item.title.as_deref(), item).await?;
        p.problems.extend(
            found
                .into_iter()
                .map(|e| format!("new item {}: {e}", n + 1)),
        );
        p.changes.push(json!({ "subject": "new_item", "index": n, "title": rules::stored_text(item.title.as_deref()), "placement": item.placement }));
    }
    Ok(p)
}

/// One field against what is stored: its new value when it changes, with the conflict or problem noted in `p` when it
/// may not. `at` names the record in the change and conflict lines.
fn plan_field(
    at: &Value,
    field: &str,
    c: &FieldChange,
    current: &Value,
    p: &mut Plan,
) -> Option<Value> {
    let line = |more: Value| {
        let mut out = at.clone();
        if let (Some(o), Value::Object(m)) = (out.as_object_mut(), more) {
            o.insert("field".to_string(), json!(field));
            o.extend(m);
        }
        out
    };
    let (base, value) = match (normal(field, &c.base), normal(field, &c.value)) {
        (Ok(base), Ok(value)) => (base, value),
        (base, value) => {
            p.problems.extend(value.err());
            p.problems.extend(base.err().map(|e| format!("base: {e}")));
            return None;
        }
    };
    if conflicts(&base, &value, current) {
        p.conflicts.push(line(
            json!({ "base": base, "value": value, "current": current }),
        ));
        return None;
    }
    if *current == value {
        return None;
    }
    p.changes
        .push(line(json!({ "from": current, "to": value })));
    Some(value)
}

/// The roadmap's own fields and translations.
async fn plan_roadmap(
    tx: &mut crate::db::Tx,
    r: &roadmaps::Model,
    set: &ChangeSet,
    p: &mut Plan,
) -> Result<()> {
    let at = json!({ "subject": "roadmap" });
    for (field, c) in &set.roadmap {
        if !ROADMAP_FIELDS.contains(&field.as_str()) {
            p.problems
                .push(format!("roadmap field `{field}` cannot be changed here"));
            continue;
        }
        if let Some(value) = plan_field(&at, field, c, &roadmap_current(r, field), p) {
            p.roadmap.insert(field.clone(), value);
        }
    }
    if let Some(t) = p.roadmap.get("title") {
        rules::title_problems(t.as_str(), &mut p.problems);
    }
    match p.roadmap.get("slug").map(Value::as_str) {
        None => {}
        Some(Some(s)) if rules::is_slug(s) => {
            if pr::slug_is_anothers(tx, Some(r.id), s).await? {
                p.conflicts.push(
                    json!({ "subject": "roadmap", "field": "slug", "taken": true,
                                         "base": r.slug, "value": s, "current": r.slug }),
                );
            }
        }
        Some(_) => p.problems.push(
            "slug is lower-case letters, digits and single hyphens, at most 64 characters"
                .to_string(),
        ),
    }
    for f in ["vision", "service_description"] {
        if let Some(v) = p.roadmap.get(f) {
            rules::text_problems(f, v.as_str(), &mut p.problems);
        }
    }
    if let Some(Value::String(c)) = p.roadmap.get("category_pid") {
        let active: Option<bool> =
            sqlx::query_scalar("SELECT active FROM roadmap_categories WHERE pid = $1::uuid")
                .bind(c)
                .fetch_optional(tx.conn())
                .await?;
        if active != Some(true) {
            p.problems
                .push(format!("{c} is not an active roadmap category"));
        }
    }
    // A translation is made from the text as this change set leaves it.
    let mut sources = pr::roadmap_sources(r);
    for (field, source) in &mut sources {
        if let Some(v) = p.roadmap.get(*field) {
            *source = v.clone();
        }
    }
    p.translations = plan_translations(
        &at,
        &r.translations,
        &rules::ROADMAP_FIELDS,
        [&pr::roadmap_sources(r), &sources],
        &set.translations,
        p,
    );
    Ok(())
}

/// The changes to existing items' fields and translations.
async fn plan_items(
    tx: &mut crate::db::Tx,
    list: &[items::Model],
    set: &ChangeSet,
    p: &mut Plan,
) -> Result<()> {
    let mut seen = Vec::new();
    for change in &set.items {
        let Some(i) = list.iter().find(|i| i.pid == change.pid) else {
            p.conflicts.push(
                json!({ "subject": "item", "item": change.pid, "field": null, "gone": true }),
            );
            continue;
        };
        if seen.contains(&change.pid) {
            p.problems
                .push(format!("item {} is changed twice", change.pid));
            continue;
        }
        seen.push(change.pid);
        let at = json!({ "subject": "item", "item": i.pid });
        let mut new_values = BTreeMap::new();
        for (field, c) in &change.fields {
            if !ITEM_FIELDS.contains(&field.as_str()) {
                p.problems
                    .push(format!("item field `{field}` cannot be changed here"));
                continue;
            }
            if let Some(value) = plan_field(&at, field, c, &item_current(i, field), p) {
                new_values.insert(field.clone(), value);
            }
        }
        let after = with_values(i, &new_values);
        if let Some(t) = plan_translations(
            &at,
            &i.translations,
            &rules::ITEM_FIELDS,
            [&pr::item_sources(i), &pr::item_sources(&after)],
            &change.translations,
            p,
        ) {
            p.item_translations.push((i.clone(), t));
        }
        if !new_values.is_empty() {
            let payload = payload_of(&new_values);
            let title = payload.title.clone().unwrap_or_else(|| i.title.clone());
            p.problems
                .extend(pr::item_problems(tx, Some(&title), &payload).await?);
            p.items.push((i.clone(), new_values));
        }
    }
    Ok(())
}

/// An item as it reads once its changed translatable fields are written.
fn with_values(i: &items::Model, values: &BTreeMap<String, Value>) -> items::Model {
    let mut out = i.clone();
    for (field, v) in values {
        let text = || v.as_str().map(str::to_string);
        match field.as_str() {
            "title" => out.title = text().unwrap_or_default(),
            "description" => out.description = text(),
            "expected_outcome" => out.expected_outcome = text(),
            "phase" => out.phase = text(),
            "tags" => out.tags = v.clone(),
            "details" => out.details = v.clone(),
            _ => {}
        }
    }
    out
}

/// A translation's value as stored: trimmed, and an empty text as none.
fn normal_translation(v: &Value) -> Value {
    let stored = rules::stored_translation(&Value::Null, v);
    match stored.get("value") {
        Some(Value::String(s)) if s.is_empty() => Value::Null,
        Some(v) => v.clone(),
        None => Value::Null,
    }
}

/// A record's translations: what they become, or `None` when nothing changes. Sending a translation that reads as
/// needing review, unchanged, says it still holds, as the direct route does. `sources` are the record's texts as
/// stored and as this change set leaves them.
fn plan_translations(
    at: &Value,
    stored: &Value,
    fields: &[&str],
    [before, sources]: [&BTreeMap<&str, Value>; 2],
    set: &Translations,
    p: &mut Plan,
) -> Option<Translated> {
    // What the editor was shown: a translation whose source was cleared is kept but not shown.
    let seen = rules::shown_translations(stored, before);
    let shown = rules::shown_translations(stored, sources);
    let mut all = stored.as_object().cloned().unwrap_or_default();
    let mut languages = Vec::new();
    for (lang, changes) in set {
        let mut body = BTreeMap::new();
        let mut made_from = BTreeMap::new();
        for (field, c) in changes {
            let (base, value) = (normal_translation(&c.base), normal_translation(&c.value));
            let current = seen
                .get(lang)
                .and_then(|l| l.get(field))
                .and_then(|t| t.get("value"))
                .cloned()
                .unwrap_or(Value::Null);
            let mut line = at.clone();
            line["language"] = json!(lang);
            line["field"] = json!(field);
            if conflicts(&base, &value, &current) {
                line["base"] = base;
                line["value"] = value;
                line["current"] = current;
                p.conflicts.push(line);
                continue;
            }
            let source = if value.is_null() {
                Ok(Value::Null)
            } else {
                normal(field, &c.source)
            };
            let from = match source {
                Ok(Value::Null) if !value.is_null() => {
                    p.problems.push(format!(
                        "the `{field}` translation into `{lang}` needs its `source`, the text it was made from"
                    ));
                    continue;
                }
                Ok(from) => from,
                Err(e) => {
                    p.problems.push(format!("source: {e}"));
                    continue;
                }
            };
            // Saying again that it holds says so only of the text the record has.
            let current_source = sources.get(field.as_str()) == Some(&from);
            let needs_review = shown
                .get(lang)
                .and_then(|l| l.get(field))
                .and_then(|t| t.get("needs_review"))
                == Some(&json!(true));
            // A translation that fits the text it was made from but not the one the record has (another number of tags,
            // say) cannot be kept for review: someone else changed the text's shape meanwhile.
            let present = sources.get(field.as_str()).unwrap_or(&Value::Null);
            if !value.is_null()
                && !current_source
                && rules::translation_problem(fields, field, present, &value).is_some()
                && rules::translation_problem(fields, field, &from, &value).is_none()
            {
                line["base"] = base;
                line["value"] = value;
                line["current"] = current;
                line["source"] = from;
                line["current_source"] = present.clone();
                p.conflicts.push(line);
                continue;
            }
            if current != value || (needs_review && current_source) {
                if !value.is_null() && !current_source {
                    line["needs_review"] = json!(true);
                }
                made_from.insert(field.as_str(), from);
                line["from"] = current;
                line["to"] = value.clone();
                p.changes.push(line);
                body.insert(field.clone(), value);
            }
        }
        if body.is_empty() {
            continue;
        }
        match pr::merge_language(&mut all, lang, fields, sources, &made_from, &body) {
            Ok(()) => languages.push(lang.clone()),
            Err(found) => p.problems.extend(found),
        }
    }
    (!languages.is_empty()).then_some(Translated {
        stored: Value::Object(all),
        languages,
    })
}

/// The translations' texts alone, without whether each needs review (which follows from the item's own fields).
fn translated_texts(shown: &Value) -> BTreeMap<&str, BTreeMap<&str, &Value>> {
    let mut out = BTreeMap::new();
    for (lang, fields) in shown.as_object().into_iter().flatten() {
        let texts: BTreeMap<&str, &Value> = fields
            .as_object()
            .into_iter()
            .flatten()
            .map(|(f, t)| (f.as_str(), t.get("value").unwrap_or(&Value::Null)))
            .collect();
        if !texts.is_empty() {
            out.insert(lang.as_str(), texts);
        }
    }
    out
}

/// The items to remove: one changed since it was first seen is a conflict, and one already gone is already done.
fn plan_removals(list: &[items::Model], set: &ChangeSet, p: &mut Plan) {
    let changed: BTreeSet<Uuid> = set.items.iter().map(|i| i.pid).collect();
    let mut seen = BTreeSet::new();
    for gone in &set.removed {
        if changed.contains(&gone.pid) {
            p.problems
                .push(format!("item {} is both changed and removed", gone.pid));
            continue;
        }
        let Some(i) = list.iter().find(|i| i.pid == gone.pid) else {
            continue;
        };
        if !seen.insert(i.pid) {
            continue;
        }
        let mut clean = true;
        for field in ITEM_FIELDS {
            let Some(base) = gone.base.get(field) else {
                p.problems.push(format!(
                    "removing item {} needs its `{field}` as first seen",
                    i.pid
                ));
                clean = false;
                continue;
            };
            match normal(field, base) {
                Err(e) => {
                    p.problems.push(format!("base: {e}"));
                    clean = false;
                }
                Ok(base) => {
                    let current = item_current(i, field);
                    if base != current {
                        p.conflicts.push(json!({ "subject": "item", "item": i.pid, "field": field, "removed": true,
                                                 "base": base, "value": null, "current": current }));
                        clean = false;
                    }
                }
            }
        }
        let translations = rules::shown_translations(&i.translations, &pr::item_sources(i));
        match gone.base.get("translations") {
            Some(base) if base.is_object() => {
                if translated_texts(base) != translated_texts(&translations) {
                    p.conflicts.push(json!({ "subject": "item", "item": i.pid, "field": "translations", "removed": true,
                                             "base": base, "value": null, "current": translations }));
                    clean = false;
                }
            }
            _ => {
                p.problems.push(format!(
                    "removing item {} needs its `translations` as first seen",
                    i.pid
                ));
                clean = false;
            }
        }
        if clean {
            p.changes.push(
                json!({ "subject": "removed_item", "item": i.pid, "title": i.title, "placement": i.placement }),
            );
            p.removed.push(i.clone());
        }
    }
}

/// The ids of a placement's live items, in order.
fn order_of(list: &[items::Model], placement: Option<&str>) -> Vec<Uuid> {
    let mut of: Vec<&items::Model> = list
        .iter()
        .filter(|i| i.placement.as_deref() == placement)
        .collect();
    of.sort_by_key(|i| (i.position, i.id));
    of.into_iter().map(|i| i.pid).collect()
}

/// The order of each touched placement: one line per placement, however many moves made it.
fn plan_order(list: &[items::Model], set: &ChangeSet, p: &mut Plan) {
    if set.order.is_empty() {
        return;
    }
    if set.items.iter().any(|i| i.fields.contains_key("placement")) {
        p.problems.push(
            "move an item by the orders of its placements or by its `placement`, not both"
                .to_string(),
        );
        return;
    }
    let removed: BTreeSet<Uuid> = set.removed.iter().map(|r| r.pid).collect();
    let (mut held, mut wanted) = (Vec::new(), Vec::new());
    let mut seen: Vec<Option<&str>> = Vec::new();
    let conflicts_before = p.conflicts.len();
    for o in &set.order {
        let placement = o.placement.as_deref();
        if placement.is_some_and(|n| !rules::is_placement(n)) {
            p.problems.push(format!(
                "placement is one of {}, or null",
                rules::PLACEMENTS.join(", ")
            ));
            return;
        }
        if seen.contains(&placement) {
            p.problems
                .push("a placement is ordered at most once".to_string());
            return;
        }
        seen.push(placement);
        let current = order_of(list, placement);
        held.extend(current.iter().filter(|i| !removed.contains(i)).copied());
        wanted.extend(o.value.iter().copied());
        match rules::order_outcome(&o.base, &o.value, &current, &removed) {
            rules::OrderOutcome::Unchanged => {}
            rules::OrderOutcome::Conflict => p.conflicts.push(json!({
                "subject": "order", "placement": placement, "base": o.base, "value": o.value, "current": current,
            })),
            rules::OrderOutcome::Changed => {
                p.changes.push(json!({ "subject": "order", "placement": placement, "from": current, "to": o.value }));
                p.order
                    .push((o.placement.clone(), current, o.value.clone()));
            }
        }
    }
    // With a conflict the orders cannot add up, and the conflict is what the editor needs to hear.
    if p.conflicts.len() > conflicts_before {
        return;
    }
    // An item the editor saw in one of these placements and wants in one, which a colleague has since moved to another
    // placement or removed.
    let here: BTreeSet<Uuid> = held.iter().copied().collect();
    let first_seen: BTreeSet<Uuid> = set.order.iter().flat_map(|o| &o.base).copied().collect();
    for o in &set.order {
        for pid in &o.value {
            if here.contains(pid) || removed.contains(pid) || !first_seen.contains(pid) {
                continue;
            }
            let now = list.iter().find(|i| i.pid == *pid);
            let from = set.order.iter().find(|s| s.base.contains(pid));
            p.conflicts.push(json!({
                "subject": "item", "item": pid, "field": "placement", "gone": now.is_none(),
                "base": from.and_then(|s| s.placement.as_deref()), "value": o.placement,
                "current": now.and_then(|i| i.placement.as_deref()),
            }));
            if p.conflicts.len() - conflicts_before > list.len() {
                return;
            }
        }
    }
    if p.conflicts.len() == conflicts_before && !rules::orders_are_whole(&held, &wanted) {
        p.problems.push(
            "the orders hold each item of the placements they name once, and no other item"
                .to_string(),
        );
    }
}

/// The changed fields of an item as the item writer takes them; `placement` is applied by a move.
fn payload_of(values: &BTreeMap<String, Value>) -> ItemPayload {
    let text = |f: &str| {
        values
            .get(f)
            .map(|v| v.as_str().unwrap_or_default().to_string())
    };
    ItemPayload {
        title: text("title"),
        description: text("description"),
        expected_outcome: text("expected_outcome"),
        phase: text("phase"),
        tags: values
            .get("tags")
            .and_then(|v| serde_json::from_value(v.clone()).ok()),
        organization_pids: values
            .get("organization_pids")
            .and_then(|v| serde_json::from_value(v.clone()).ok()),
        details: values
            .get("details")
            .and_then(|v| serde_json::from_value(v.clone()).ok()),
        placement: None,
    }
}

/// The routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/roadmap/publish/preview", post(preview))
        .add("/plans/{pid}/roadmap/publish", post(publish))
}

/// `POST /api/plans/{pid}/roadmap/publish/preview`
#[debug_handler]
async fn preview(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Json(set): Json<ChangeSet>,
) -> Result<Response> {
    let plan_row = super::governance::find_item(&ctx, &pid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let r = pr::roadmap_for_write(&mut tx, plan_row.pid).await?;
    let list = pr::live_items(&mut tx, r.id).await?;
    let p = plan(&mut tx, &r, &list, &set).await?;
    // Nothing is written; the transaction only held the roadmap still while it was read.
    drop(tx);
    format::json(
        json!({ "changes": p.changes, "conflicts": p.conflicts, "problems": p.problems,
                         "would_publish": p.conflicts.is_empty() && p.problems.is_empty() }),
    )
}

/// `POST /api/plans/{pid}/roadmap/publish`
#[debug_handler]
async fn publish(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(set): Json<ChangeSet>,
) -> Result<Response> {
    let plan_row = super::governance::find_item(&ctx, &pid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let r = pr::roadmap_for_write(&mut tx, plan_row.pid).await?;
    let list = pr::live_items(&mut tx, r.id).await?;
    let p = plan(&mut tx, &r, &list, &set).await?;
    if !p.conflicts.is_empty() {
        use axum::response::IntoResponse;
        // Nothing is written: the transaction is dropped, and the answer names every conflict.
        return Ok((
            axum::http::StatusCode::CONFLICT,
            axum::Json(json!({
                "error": "conflict",
                "description": "someone else changed what this change set changes; nothing was published",
                "conflicts": p.conflicts,
            })),
        )
            .into_response());
    }
    if !p.problems.is_empty() {
        return Err(unprocessable(&p.problems.join("; ")));
    }
    write_set(&mut tx, plan_row.pid, &caller, &r, &p).await?;
    for item in &set.new {
        let row = pr::insert_item(&mut tx, r.id, item).await?;
        AuditModel::record_on(
            tx.conn(),
            plan_row.pid,
            "public_roadmap_item_added",
            caller.actor(),
            Some(json!({ "item": row.pid, "placement": row.placement, "by": "publish" })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    let row: roadmaps::Model = sqlx::query_as("SELECT * FROM public_roadmaps WHERE id = $1")
        .bind(r.id)
        .fetch_one(tx.conn())
        .await?;
    let list = pr::live_items(&mut tx, r.id).await?;
    tx.commit().await?;
    format::json(json!({ "applied": p.changes, "roadmap": pr::roadmap_view(&row, &list) }))
}

/// Write everything a change set changes but its new items, with an audit row for each record and kind of change.
async fn write_set(
    tx: &mut crate::db::Tx,
    plan_pid: Uuid,
    caller: &MaybeAuthUser,
    r: &roadmaps::Model,
    p: &Plan,
) -> Result<()> {
    if let Some(slug) = p.roadmap.get("slug").and_then(Value::as_str) {
        pr::keep_earlier_slug(tx, r, slug).await?;
    }
    if !p.roadmap.is_empty() {
        let get = |f: &str| p.roadmap.get(f).cloned();
        sqlx::query(
            "UPDATE public_roadmaps SET
                 title = COALESCE($2, title),
                 vision = CASE WHEN $3 THEN $4 ELSE vision END,
                 service_description = CASE WHEN $5 THEN $6 ELSE service_description END,
                 category_pid = CASE WHEN $7 THEN $8 ELSE category_pid END,
                 published = COALESCE($9, published),
                 slug = COALESCE($10, slug),
                 updated_at = now()
             WHERE id = $1",
        )
        .bind(r.id)
        .bind(get("title").and_then(|v| v.as_str().map(str::to_string)))
        .bind(p.roadmap.contains_key("vision"))
        .bind(get("vision").and_then(|v| v.as_str().map(str::to_string)))
        .bind(p.roadmap.contains_key("service_description"))
        .bind(get("service_description").and_then(|v| v.as_str().map(str::to_string)))
        .bind(p.roadmap.contains_key("category_pid"))
        .bind(
            get("category_pid")
                .and_then(|v| serde_json::from_value::<Option<Uuid>>(v).ok().flatten()),
        )
        .bind(get("published").and_then(|v| v.as_bool()))
        .bind(get("slug").and_then(|v| v.as_str().map(str::to_string)))
        .execute(tx.conn())
        .await
        .map_err(pr::slug_clash)?;
        AuditModel::record_on(
            tx.conn(),
            plan_pid,
            "public_roadmap_changed",
            caller.actor(),
            Some(json!({ "roadmap": r.pid, "fields": p.roadmap.keys().collect::<Vec<_>>(), "by": "publish" })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    for (i, values) in &p.items {
        let mut row = pr::update_item(tx, i, &payload_of(values)).await?;
        if let Some(placement) = values.get("placement") {
            row = pr::place_item(tx, &row, placement.as_str(), None).await?;
        }
        AuditModel::record_on(
            tx.conn(),
            plan_pid,
            "public_roadmap_item_changed",
            caller.actor(),
            Some(json!({ "item": row.pid, "fields": values.keys().collect::<Vec<_>>(), "by": "publish" })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    write_translations(tx, plan_pid, caller, r, p).await?;
    for i in &p.removed {
        pr::remove_item(tx, i).await?;
        AuditModel::record_on(
            tx.conn(),
            plan_pid,
            "public_roadmap_item_removed",
            caller.actor(),
            Some(json!({ "item": i.pid, "public_id": i.public_id, "by": "publish" })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    for (placement, from, to) in &p.order {
        sqlx::query(
            "UPDATE public_roadmap_items i SET position = w.n - 1, placement = $2, updated_at = now()
             FROM unnest($3::uuid[]) WITH ORDINALITY AS w (pid, n)
             WHERE i.roadmap_id = $1 AND i.pid = w.pid",
        )
        .bind(r.id)
        .bind(placement)
        .bind(to)
        .execute(tx.conn())
        .await?;
        AuditModel::record_on(
            tx.conn(),
            plan_pid,
            "public_roadmap_order_changed",
            caller.actor(),
            Some(json!({ "roadmap": r.pid, "placement": placement, "from": from, "to": to, "by": "publish" })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    Ok(())
}

/// Write the translations a change set changes, after the texts they are made from.
async fn write_translations(
    tx: &mut crate::db::Tx,
    plan_pid: Uuid,
    caller: &MaybeAuthUser,
    r: &roadmaps::Model,
    p: &Plan,
) -> Result<()> {
    if let Some(t) = &p.translations {
        sqlx::query(
            "UPDATE public_roadmaps SET translations = $2, updated_at = now() WHERE id = $1",
        )
        .bind(r.id)
        .bind(&t.stored)
        .execute(tx.conn())
        .await?;
        AuditModel::record_on(
            tx.conn(),
            plan_pid,
            "public_roadmap_translated",
            caller.actor(),
            Some(json!({ "roadmap": r.pid, "languages": t.languages, "by": "publish" })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    for (i, t) in &p.item_translations {
        sqlx::query(
            "UPDATE public_roadmap_items SET translations = $2, updated_at = now() WHERE id = $1",
        )
        .bind(i.id)
        .bind(&t.stored)
        .execute(tx.conn())
        .await?;
        AuditModel::record_on(
            tx.conn(),
            plan_pid,
            "public_roadmap_item_translated",
            caller.actor(),
            Some(json!({ "item": i.pid, "languages": t.languages, "by": "publish" })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_conflicts_only_when_someone_else_changed_it_to_something_else() {
        let (a, b, c) = (json!("Now"), json!("Next"), json!("Later"));
        assert!(!conflicts(&a, &b, &a), "unchanged since read");
        assert!(!conflicts(&a, &b, &b), "already changed to the same value");
        assert!(conflicts(&a, &b, &c), "changed to something else");
    }

    /// One case of `tests/fixtures/merge-cases.json` (RE-34), which the web interface's forms are tested with too.
    #[derive(Deserialize)]
    struct MergeCase {
        name: String,
        field: String,
        base: Value,
        mine: Value,
        theirs: Value,
        /// `mine`, `theirs` (a field I did not edit, which an editor does not send), or `choose` (a conflict).
        expected: String,
    }

    #[test]
    fn a_change_set_settles_the_shared_merge_cases_as_written() {
        let cases: Vec<MergeCase> =
            serde_json::from_str(include_str!("../../tests/fixtures/merge-cases.json")).unwrap();
        assert!(cases.len() >= 14, "the cases are still there");
        for c in cases {
            let change = FieldChange {
                base: c.base.clone(),
                value: c.mine.clone(),
            };
            let outcome = if c.mine == c.base {
                "theirs"
            } else {
                let mut p = Plan::default();
                let written = plan_field(&json!({}), &c.field, &change, &c.theirs, &mut p);
                assert!(p.problems.is_empty(), "{}: {:?}", c.name, p.problems);
                if p.conflicts.is_empty() {
                    assert_eq!(written.unwrap_or(c.theirs), c.mine, "{}", c.name);
                    "mine"
                } else {
                    assert_eq!(written, None, "{}: a conflict writes nothing", c.name);
                    "choose"
                }
            };
            assert_eq!(outcome, c.expected, "{}", c.name);
        }
    }

    #[test]
    fn values_are_compared_as_they_are_stored() {
        assert_eq!(normal("title", &json!("  Now  ")), Ok(json!("Now")));
        assert_eq!(normal("description", &json!("   ")), Ok(Value::Null));
        assert_eq!(
            normal("tags", &json!([" Patients "])),
            Ok(json!(["Patients"]))
        );
        let o = uuid::Uuid::new_v4();
        assert_eq!(normal("organization_pids", &json!([o, o])), Ok(json!([o])));
        assert_eq!(normal("placement", &json!("now")), Ok(json!("now")));
        assert!(normal("placement", &json!("soon")).is_err());
        assert!(normal("published", &json!("yes")).is_err());
        assert_eq!(normal("slug", &json!(" x ")), Ok(json!("x")));
        assert!(normal("reviewed_on", &json!("2026-12-18")).is_err());
        assert!(normal("title", &json!(42)).is_err());
    }
}
