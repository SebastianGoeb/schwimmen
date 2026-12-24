use super::relay::relay_time;
use super::team::{TeamValidity, team_score, validate_team};
use super::{PENALTY_SECONDS_PER_VIOLATION, errors, penalty_seconds};
use crate::configuration::Configuration;
use crate::state::State;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateError {
    MinStartsPerSwimmer,
    MaxStartsPerSwimmer,
    AllMustSwim,
    SwimmerInMultipleTeams,
    MaxTimeDifferencePerRelay,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateValidity {
    pub errors: Vec<StateError>,
    /// Indexed by team.
    pub teams: Vec<TeamValidity>,
}

impl StateValidity {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty() && self.teams.iter().all(TeamValidity::is_valid)
    }
}

pub fn state_score(state: &State, configuration: &Configuration) -> f64 {
    let teams_score: f64 = state
        .teams
        .iter()
        .map(|team| team_score(team, configuration))
        .sum();
    let violations = violations(state, configuration);
    teams_score
        + penalty_seconds(violations.iter().map(|(count, _)| count).sum())
        + time_difference_penalty_seconds(state, configuration)
}

pub fn validate_state(state: &State, configuration: &Configuration) -> StateValidity {
    let mut errors = errors(&violations(state, configuration));
    if time_difference_penalty_seconds(state, configuration) > 0.0 {
        errors.push(StateError::MaxTimeDifferencePerRelay);
    }
    StateValidity {
        errors,
        teams: state
            .teams
            .iter()
            .map(|team| validate_team(team, configuration))
            .collect(),
    }
}

/// Every rule except the time difference, whose penalty also depends on how large the difference is.
fn violations(state: &State, configuration: &Configuration) -> [(usize, StateError); 4] {
    let starts = starts_per_swimmer(state, configuration.genders.len());
    let too_few = starts
        .iter()
        .zip(&configuration.min_starts_per_swimmer)
        .map(|(&starts, min)| min.saturating_sub(starts))
        .sum();
    let too_many = starts
        .iter()
        .zip(&configuration.max_starts_per_swimmer)
        .map(|(starts, &max)| starts.saturating_sub(max))
        .sum();
    let not_swimming = if configuration.all_must_swim {
        starts.iter().filter(|&&starts| starts == 0).count()
    } else {
        0
    };
    [
        (too_few, StateError::MinStartsPerSwimmer),
        (too_many, StateError::MaxStartsPerSwimmer),
        (not_swimming, StateError::AllMustSwim),
        (
            swimmers_in_multiple_teams(state, configuration.genders.len()),
            StateError::SwimmerInMultipleTeams,
        ),
    ]
}

fn starts_per_swimmer(state: &State, num_swimmers: usize) -> Vec<usize> {
    let mut starts = vec![0; num_swimmers];
    for relay in state.teams.iter().flat_map(|team| &team.relays) {
        for &swimmer in &relay.swimmer_indices {
            starts[swimmer] += 1;
        }
    }
    starts
}

fn swimmers_in_multiple_teams(state: &State, num_swimmers: usize) -> usize {
    #[derive(Clone, Copy, PartialEq)]
    enum Teams {
        None,
        One(usize),
        Multiple,
    }

    let mut teams = vec![Teams::None; num_swimmers];
    for (team_index, team) in state.teams.iter().enumerate() {
        for &swimmer in team.relays.iter().flat_map(|it| &it.swimmer_indices) {
            teams[swimmer] = match teams[swimmer] {
                Teams::None => Teams::One(team_index),
                Teams::One(other) if other == team_index => Teams::One(other),
                _ => Teams::Multiple,
            };
        }
    }
    teams.iter().filter(|&&it| it == Teams::Multiple).count()
}

/// For each relay whose slowest and fastest team are too far apart: one violation plus the difference itself.
fn time_difference_penalty_seconds(state: &State, configuration: &Configuration) -> f64 {
    if configuration.num_teams <= 1 {
        return 0.0;
    }

    configuration
        .relays
        .iter()
        .enumerate()
        .map(|(relay_index, relay_configuration)| {
            let (min, max) = state
                .teams
                .iter()
                .map(|team| {
                    relay_time(
                        &team.relays[relay_index],
                        relay_configuration,
                        &configuration.discipline_to_swimmer_to_time,
                    )
                })
                .fold((f64::INFINITY, 0.0_f64), |(min, max), time| {
                    (min.min(time), max.max(time))
                });
            max - min
        })
        .filter(|&difference| difference > configuration.max_time_difference_per_relay_seconds)
        .map(|difference| difference + PENALTY_SECONDS_PER_VIOLATION)
        .sum()
}
