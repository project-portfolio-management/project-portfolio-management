//! `deployment_export` task: the whole deployment in documented formats, for a customer who leaves (SA-10).
//!
//! ```text
//! cargo run -- task deployment_export dir:<a new directory>
//! ```
//!
//! The export holds everything, private plans, rates and personal data among it, so the directory is made for its owner
//! alone. `operations/exit.md` says what is in it and how to check it.

use crate::prelude::*;

/// The `deployment_export` CLI task.
pub struct DeploymentExport;

#[async_trait]
impl Task for DeploymentExport {
    /// Task metadata for the command line.
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "deployment_export".to_string(),
            detail: "Export every table (JSON Lines, CSV) and stored file with a manifest (SA-10). Args: dir:<new directory>."
                .to_string(),
        }
    }

    /// Writes the export and says what it holds.
    ///
    /// # Errors
    ///
    /// As [`crate::deployment_export::export`], and when a stored file could not be exported, after everything else was.
    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let dir = crate::deployment_export::directory(&vars.cli)?;
        let manifest = crate::deployment_export::export(ctx, &dir).await?;
        let missing = manifest.missing();
        println!(
            "deployment exported to {}: {} tables, {} rows, {} of {} stored files",
            dir.display(),
            manifest.tables.len(),
            manifest
                .rows()
                .map_or_else(|| "uncounted".to_string(), |n| n.to_string()),
            manifest.files.len() - missing.len(),
            manifest.files.len(),
        );
        if missing.is_empty() {
            return Ok(());
        }
        for file in &missing {
            eprintln!(
                "stored file {}: {}",
                file.pid,
                file.problem.as_deref().unwrap_or("not exported")
            );
        }
        Err(Error::string(
            "the export lacks the stored files named above; their rows in the manifest have no content",
        ))
    }
}
