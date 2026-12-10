//! Shared plumbing for every larp crate and tool.
//!
//! * [`config`]: where the user's files live (never inside the repository).
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.
//! * [`runinfo`]: facts about the run that the log's summaries repeat.

pub mod config;
pub mod i18n;
pub mod logging;
pub mod pad;
pub mod policy;
pub mod runinfo;
pub mod switch;

pub use config::Config;
pub use policy::{PolicyError, ensure_outside_repo};

use std::sync::atomic::{AtomicU64, Ordering};

static NATIVE_OUTPUT: AtomicU64 = AtomicU64::new(0);

/// Active native ultrawide output. Both dimensions are published together.
pub fn native_output() -> Option<(u32, u32)> {
    let value = NATIVE_OUTPUT.load(Ordering::Acquire);
    (value != 0).then_some((value as u32, (value >> 32) as u32))
}

/// Called before startup or at the title's renderer reset boundary.
pub fn set_native_output(output: Option<(u32, u32)>) {
    let value = output.map_or(0, |(w, h)| u64::from(w) | (u64::from(h) << 32));
    NATIVE_OUTPUT.store(value, Ordering::Release);
}
