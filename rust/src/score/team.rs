use super::relay::{RelayError, relay_score, validate_relay};
use super::{errors, penalty_seconds};
use crate::configuration::{Configuration, Gender};
use crate::state::TeamState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamError {
    MinSwimmers,
    MaxSwimmers,
    MinMales,
    MinFemales,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamValidity {
    pub errors: Vec<TeamError>,
    /// Indexed by relay.
    pub relay_errors: Vec<Vec<RelayError>>,
}

impl TeamValidity {
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty() && self.relay_errors.iter().all(Vec::is_empty)
    }
}

pub fn team_score(state: &TeamState, configuration: &Configuration) -> f64 {
    let relays_score: f64 = state
        .relays
        .iter()
        .zip(&configuration.relays)
        .map(|(relay, relay_configuration)| {
            relay_score(
                relay,
                relay_configuration,
                &configuration.discipline_to_swimmer_to_time,
                &configuration.genders,
            )
        })
        .sum();
    let violations = violations(state, configuration);
    relays_score + penalty_seconds(violations.iter().map(|(count, _)| count).sum())
}

pub fn validate_team(state: &TeamState, configuration: &Configuration) -> TeamValidity {
    TeamValidity {
        errors: errors(&violations(state, configuration)),
        relay_errors: state
            .relays
            .iter()
            .map(|relay| validate_relay(relay, &configuration.genders))
            .collect(),
    }
}

fn violations(state: &TeamState, configuration: &Configuration) -> [(usize, TeamError); 4] {
    let (males, females) = count_genders(state, &configuration.genders);
    let swimmers = males + females;
    [
        (
            configuration.min_swimmers_per_team.saturating_sub(swimmers),
            TeamError::MinSwimmers,
        ),
        (
            swimmers.saturating_sub(configuration.max_swimmers_per_team),
            TeamError::MaxSwimmers,
        ),
        (
            configuration.min_males_per_team.saturating_sub(males),
            TeamError::MinMales,
        ),
        (
            configuration.min_females_per_team.saturating_sub(females),
            TeamError::MinFemales,
        ),
    ]
}

/// The number of different males and females in the team.
fn count_genders(state: &TeamState, genders: &[Gender]) -> (usize, usize) {
    let mut present = vec![false; genders.len()];
    for &swimmer in state.relays.iter().flat_map(|it| &it.swimmer_indices) {
        present[swimmer] = true;
    }
    let count = |gender| {
        present
            .iter()
            .zip(genders)
            .filter(|&(&present, &it)| present && it == gender)
            .count()
    };
    (count(Gender::Male), count(Gender::Female))
}
