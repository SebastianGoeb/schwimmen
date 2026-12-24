//! Scores are seconds, lower is better: the swimming time plus a penalty for every broken rule.

pub mod relay;
pub mod state;
pub mod team;

pub const PENALTY_SECONDS_PER_VIOLATION: f64 = 5.0 * 60.0;

fn penalty_seconds(violations: usize) -> f64 {
    PENALTY_SECONDS_PER_VIOLATION * violations as f64
}

/// The errors whose violation count is not zero.
fn errors<E: Copy>(violations: &[(usize, E)]) -> Vec<E> {
    violations
        .iter()
        .filter(|(count, _)| *count > 0)
        .map(|(_, error)| *error)
        .collect()
}
