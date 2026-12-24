use super::{errors, penalty_seconds};
use crate::configuration::{Gender, RelayConfiguration};
use crate::state::RelayState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayError {
    MaxOneStartPerSwimmer,
    MinOneMale,
    MinOneFemale,
}

/// # Panics
///
/// If a swimmer has no time for the discipline of their leg.
pub fn relay_time(
    state: &RelayState,
    configuration: &RelayConfiguration,
    discipline_to_swimmer_to_time: &[Vec<Option<f64>>],
) -> f64 {
    let times = state
        .swimmer_indices
        .iter()
        .zip(&configuration.discipline_indices)
        .map(|(&swimmer, &discipline)| {
            discipline_to_swimmer_to_time[discipline][swimmer]
                .expect("swimmer has no time for this discipline")
        });
    if configuration.team {
        times.fold(0.0, f64::max)
    } else {
        times.sum()
    }
}

pub fn relay_score(
    state: &RelayState,
    configuration: &RelayConfiguration,
    discipline_to_swimmer_to_time: &[Vec<Option<f64>>],
    genders: &[Gender],
) -> f64 {
    let violations = violations(state, genders);
    relay_time(state, configuration, discipline_to_swimmer_to_time)
        + penalty_seconds(violations.iter().map(|(count, _)| count).sum())
}

pub fn validate_relay(state: &RelayState, genders: &[Gender]) -> Vec<RelayError> {
    errors(&violations(state, genders))
}

fn violations(state: &RelayState, genders: &[Gender]) -> [(usize, RelayError); 3] {
    let count = |gender| {
        state
            .swimmer_indices
            .iter()
            .filter(|&&swimmer| genders[swimmer] == gender)
            .count()
    };
    [
        (
            repeated_starts(&state.swimmer_indices),
            RelayError::MaxOneStartPerSwimmer,
        ),
        (
            1usize.saturating_sub(count(Gender::Female)),
            RelayError::MinOneFemale,
        ),
        (
            1usize.saturating_sub(count(Gender::Male)),
            RelayError::MinOneMale,
        ),
    ]
}

/// The number of legs whose swimmer already swam an earlier leg. Relays are a handful of legs, so comparing them
/// pairwise is cheaper than allocating a counter per swimmer.
fn repeated_starts(swimmer_indices: &[usize]) -> usize {
    (0..swimmer_indices.len())
        .filter(|&leg| swimmer_indices[..leg].contains(&swimmer_indices[leg]))
        .count()
}
