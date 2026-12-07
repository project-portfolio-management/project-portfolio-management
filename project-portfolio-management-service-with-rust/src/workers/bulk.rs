//! The bulk-job worker (T-8): a an axa `BackgroundWorker` that runs one queued
//! import or export job to its terminal state. The work itself lives in
//! [`crate::controllers::bulk::run_job`] so it is the same code whether the
//! queue runs it in the background (production) or inline (the test profile's
//! `ForegroundBlocking`).

use crate::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The bulk-job worker.
pub struct BulkWorker {
    /// The shared application context.
    pub ctx: AppContext,
}

/// Arguments for a [`BulkWorker`] job.
#[derive(Deserialize, Debug, Serialize)]
pub struct BulkWorkerArgs {
    /// The `bulk_jobs.pid` to run.
    pub job_pid: Uuid,
}

#[async_trait]
impl BackgroundWorker<BulkWorkerArgs> for BulkWorker {
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    /// [`crate::controllers::bulk::run_job`] leaves a job that is not `queued` alone.
    fn safe_to_repeat() -> bool {
        true
    }

    async fn perform(&self, args: BulkWorkerArgs) -> Result<()> {
        crate::controllers::bulk::run_job(&self.ctx, args.job_pid).await
    }
}

#[cfg(test)]
mod tests {
    use super::BulkWorker;
    use crate::prelude::BackgroundWorker;

    /// A job lost with its worker is run again, not held for a person: `run_job` claims only a `queued` job, so a
    /// second run is harmless, and one lost before that claim would otherwise stay `queued`, which no sweep reads.
    #[test]
    fn a_lost_bulk_job_may_run_again() {
        assert!(BulkWorker::safe_to_repeat());
    }
}
