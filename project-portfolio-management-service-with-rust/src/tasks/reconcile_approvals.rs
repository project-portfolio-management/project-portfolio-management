//! `reconcile_approvals` task: apply decisions that never reached what they decide (AU-22).
//!
//! ```text
//! cargo run -- task reconcile_approvals               # dry run: lists them, changes nothing
//! cargo run -- task reconcile_approvals apply:true    # applies each decision
//! ```
//!
//! Before AU-22 a decision (or withdrawal) was committed first and applied afterwards, so a failure in between left a
//! document version `in_review`, or a process execution waiting, on a request that is no longer pending. No new ones
//! arise. Each is applied in a transaction of its own with the same code and audit rows a decision uses; the audit
//! actor is whoever decided (or, for a withdrawal, requested).

use crate::models::_entities::approval_requests;
use crate::prelude::*;

/// Settled requests that something still waits on, oldest first.
const STUCK: &str = "SELECT a.* FROM approval_requests a
    WHERE a.status <> 'pending' AND (
        EXISTS (SELECT 1 FROM document_versions v
                 WHERE v.pid = a.subject_pid AND a.subject_kind = 'document_version'
                   AND v.approval_pid = a.pid AND v.status = 'in_review')
        OR EXISTS (SELECT 1 FROM process_executions e
                    WHERE e.pid = a.process_execution_pid AND e.current_step = a.process_step
                      AND e.status = 'running'))
    ORDER BY a.id";

/// Apply one decision in its own transaction.
async fn apply_one(ctx: &AppContext, approval: &approval_requests::Model) -> Result<()> {
    let mut tx = crate::db::begin(ctx).await?;
    crate::controllers::approvals::apply_outcome(&mut tx, approval).await?;
    tx.commit().await?;
    Ok(())
}

/// Find the stuck decisions and, with `apply`, apply them.
///
/// # Errors
///
/// When the list cannot be read, or some decision could not be applied (the others are).
pub async fn run(ctx: &AppContext, apply: bool) -> Result<Vec<approval_requests::Model>> {
    let stuck: Vec<approval_requests::Model> = sqlx::query_as(STUCK)
        .fetch_all(crate::db::pool(ctx))
        .await?;
    if apply {
        // One that cannot be applied does not keep the later ones stuck; it is named at the end.
        let mut failed = Vec::new();
        for approval in &stuck {
            if let Err(error) = apply_one(ctx, approval).await {
                tracing::error!(approval = %approval.pid, %error, "could not apply a stuck decision");
                failed.push(approval.pid.to_string());
            }
        }
        if !failed.is_empty() {
            return Err(Error::string(&format!(
                "{} of {} could not be applied (the rest were): {}",
                failed.len(),
                stuck.len(),
                failed.join(", ")
            )));
        }
    }
    Ok(stuck)
}

/// The `reconcile_approvals` CLI task.
pub struct ReconcileApprovals;

#[async_trait]
impl Task for ReconcileApprovals {
    /// Task metadata for the command line.
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "reconcile_approvals".to_string(),
            detail: "Apply approval decisions that never reached their document version or process. Dry run unless apply:true."
                .to_string(),
        }
    }

    /// List the stuck decisions, and apply them with `apply:true`.
    ///
    /// # Errors
    ///
    /// An unknown argument or a failed statement.
    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        if let Some(key) = vars.cli.keys().find(|key| *key != "apply") {
            return Err(Error::string(&format!("unknown argument {key:?}")));
        }
        let apply = vars.cli.get("apply").is_some_and(|v| v == "true");
        let stuck = run(ctx, apply).await?;
        println!(
            "{}: {} stuck",
            if apply {
                "reconcile approvals (APPLIED)"
            } else {
                "reconcile approvals (dry run: nothing changed; add apply:true)"
            },
            stuck.len()
        );
        for a in &stuck {
            println!("  {} {} {}", a.pid, a.status, a.subject_kind);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_named_for_the_command_line() {
        assert_eq!(ReconcileApprovals.task().name, "reconcile_approvals");
    }
}
