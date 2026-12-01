//! `deployment_rename` task (SA-21, SA-R13 rule 5): deliberately rename a database's stored
//! deployment identity when a customer deployment is renamed.
//!
//! ```text
//! cargo run -- task deployment_rename old:<current-name> new:<new-name>
//! ```
//!
//! Changes the one-row `deployment` table only when `old` matches the stored name, and records an
//! audit entry in the same transaction. No HTTP route reads or writes the deployment name.

use crate::prelude::*;

/// Parse `old:<name>` and `new:<name>` CLI task arguments.
///
/// # Errors
///
/// Missing, unknown or malformed arguments.
pub fn parse_args<'a>(
    args: impl IntoIterator<Item = (&'a String, &'a String)>,
) -> Result<(String, String)> {
    let (mut old, mut new) = (None, None);
    for (key, value) in args {
        match key.as_str() {
            "old" => old = Some(value.trim().to_string()),
            "new" => new = Some(value.trim().to_string()),
            _ => return Err(Error::string(&format!("unknown argument {key:?}"))),
        }
    }
    let old = old
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::string("required argument old:<current-name> is missing"))?;
    let new = new
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::string("required argument new:<new-name> is missing"))?;
    Ok((old, new))
}

/// The `deployment_rename` CLI task.
pub struct DeploymentRename;

#[async_trait]
impl Task for DeploymentRename {
    /// Task metadata for the command line.
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "deployment_rename".to_string(),
            detail: "Rename this database's stored deployment identity (SA-R13). Args: old:<current> new:<next>."
                .to_string(),
        }
    }

    /// Rename the stored deployment identity when `old` matches, writing an audit entry.
    ///
    /// # Errors
    ///
    /// Missing/invalid names, mismatch against the stored name, or database errors.
    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let (old, new) = parse_args(&vars.cli)?;
        crate::deployment_id::rename(ctx, &old, &new)
            .await
            .map_err(Error::Message)?;
        println!("deployment renamed: {old} -> {new}");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::parse_args;

    #[test]
    fn parses_old_and_new_and_rejects_missing_or_unknown() {
        let ok = [
            ("old".to_string(), " acme-old ".to_string()),
            ("new".to_string(), "acme-new".to_string()),
        ];
        assert_eq!(
            parse_args(ok.iter().map(|(k, v)| (k, v))).unwrap(),
            ("acme-old".to_string(), "acme-new".to_string())
        );
        let missing_old = [("new".to_string(), "acme-new".to_string())];
        assert!(parse_args(missing_old.iter().map(|(k, v)| (k, v))).is_err());
        let missing = [("old".to_string(), "acme-old".to_string())];
        assert!(parse_args(missing.iter().map(|(k, v)| (k, v))).is_err());
        let unknown = [
            ("old".to_string(), "a".to_string()),
            ("new".to_string(), "b".to_string()),
            ("extra".to_string(), "c".to_string()),
        ];
        assert!(parse_args(unknown.iter().map(|(k, v)| (k, v))).is_err());
    }
}
