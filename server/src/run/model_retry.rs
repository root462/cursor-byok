//! Defines retry policy for one logical model call.

use std::time::Duration;

use super::ModelCycleFailure;

pub(super) const MAX_MODEL_RETRIES: u32 = 8;

/// `retry_index` is zero for the first retry. Independent entropy prevents
/// runs receiving the same error from retrying in lockstep.
pub(super) fn retry_delay(retry_index: u32, entropy: u64) -> Duration {
    let ceiling = (2_000_u64 << retry_index.min(16)).min(60_000);
    let floor = ceiling / 2;
    Duration::from_millis(floor + entropy % (ceiling - floor + 1))
}

pub(super) fn should_retry(failure: &ModelCycleFailure, retries: u32) -> bool {
    failure.retryable && retries < MAX_MODEL_RETRIES
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{ModelCycleFailure, RunFailure};

    fn failure(retryable: bool) -> ModelCycleFailure {
        ModelCycleFailure {
            failure: RunFailure::Provider("failed".into()),
            partial_text: String::new(),
            partial_reasoning: String::new(),
            usage: None,
            retryable,
        }
    }

    #[test]
    fn permits_eight_retries_after_the_initial_attempt() {
        let retryable = failure(true);
        for retries in 0..MAX_MODEL_RETRIES {
            assert!(should_retry(&retryable, retries));
        }
        assert!(!should_retry(&retryable, MAX_MODEL_RETRIES));
    }

    #[test]
    fn retry_delays_are_bounded_and_spread_across_runs() {
        assert_eq!(retry_delay(0, 0), Duration::from_secs(1));
        assert_eq!(retry_delay(0, 1_000), Duration::from_secs(2));
        assert_ne!(retry_delay(2, 7), retry_delay(2, 8));
        assert_eq!(retry_delay(7, 30_000), Duration::from_secs(60));
    }

    #[test]
    fn terminal_failures_never_retry() {
        assert!(!should_retry(&failure(false), 0));
    }
}
