//! The matcher's one integration-test binary (`autotests = false` in `Cargo.toml`): one link instead of two.
//! Filter by module, for example `cargo test --test main public_api::`.

mod property_tests;
mod public_api;
