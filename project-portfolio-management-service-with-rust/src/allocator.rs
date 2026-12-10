//! The process allocator's own figures (spec NFR "Allocator").
//!
//! The binary sets jemalloc (`tikv-jemallocator`) as the global allocator on every target but MSVC, and
//! [`read`] asks it, through `tikv-jemalloc-ctl`, how much the process has allocated and how much memory it holds.
//! `/metrics.prom` reads them at each scrape ([`crate::metrics::Metrics::render`]). In this crate's own tests the
//! global allocator is the system's, so jemalloc's figures there describe only what jemalloc itself was asked for.

/// One reading of the allocator, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    /// Bytes the program has allocated and not freed.
    pub allocated: u64,
    /// Bytes in pages the allocator holds resident, its own bookkeeping included; at least `allocated`.
    pub resident: u64,
}

/// Read the allocator's figures, refreshing its statistics first. `None` where there is no jemalloc (MSVC) or a read
/// failed; the caller leaves the last figures in place.
#[cfg(not(target_env = "msvc"))]
#[must_use]
pub fn read() -> Option<Reading> {
    use tikv_jemalloc_ctl::{epoch, stats};
    // jemalloc's statistics are a snapshot taken when the epoch advances.
    epoch::advance().ok()?;
    let allocated = u64::try_from(stats::allocated::read().ok()?).ok()?;
    let resident = u64::try_from(stats::resident::read().ok()?).ok()?;
    Some(Reading {
        allocated,
        resident,
    })
}

/// No jemalloc on MSVC, so no figures.
#[cfg(target_env = "msvc")]
#[must_use]
pub const fn read() -> Option<Reading> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_env = "msvc"))]
    #[test]
    fn jemalloc_answers_and_holds_at_least_what_it_handed_out() {
        // The tests' global allocator is the system's (and this crate forbids the `unsafe` it would take to ask jemalloc
        // directly), so this checks that the figures are read and consistent, not their size.
        let reading = read().expect("jemalloc reports its statistics");
        assert!(reading.resident >= reading.allocated, "{reading:?}");
        assert!(reading.resident > 0, "{reading:?}");
    }
}
