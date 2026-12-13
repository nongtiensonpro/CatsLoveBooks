use tracing_subscriber::EnvFilter;

/// Initialises console logging from `LIBRARUST_LOG` (defaults to `info`).
///
/// Safe to call more than once; an existing global subscriber is kept.
pub fn init_default() {
    let filter =
        EnvFilter::try_from_env("LIBRARUST_LOG").unwrap_or_else(|_| EnvFilter::new("info"));

    // A subscriber may already be installed (for example by a test host).
    // Logging setup must never abort startup.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}
