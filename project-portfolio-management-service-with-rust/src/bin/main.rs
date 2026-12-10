//! `project-portfolio-management-service` binary entrypoint: parses the command line and runs
//! [`App::run`]. See the crate library docs for the service overview.

#![forbid(unsafe_code)]
// Production code does not panic (spec/rust-checked-arithmetic, RCA-P-1 and RCA-NONE-1): an `Option` or a `Result` is handled, never unwrapped. Tests may.
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented
    )
)]
#![deny(missing_docs)]

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

use project_portfolio_management::app::App;

#[tokio::main]
async fn main() -> axa::Result<()> {
    // First, so every command's connections take it and not the one axa would install (spec PQC-1).
    project_portfolio_management::tls::install_provider();
    App::run(axa::cli::parse(
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_DESCRIPTION"),
    ))
    .await
}
