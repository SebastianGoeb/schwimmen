//! Runs the test tables of the TypeScript implementation against the Rust port.

use schwimmen::configuration::{Configuration, Gender, RelayConfiguration};
use schwimmen::score::PENALTY_SECONDS_PER_VIOLATION;
use schwimmen::score::relay::{relay_score, relay_time, validate_relay};
use schwimmen::score::state::{state_score, validate_state};
use schwimmen::score::team::{team_score, validate_team};
use schwimmen::state::{RelayState, State, TeamState};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::fmt::Debug;

const RELAY: &str = include_str!("../../web/src/lib/schwimmen/search/score/relay.test.csv");
const TEAM: &str = include_str!("../../web/src/lib/schwimmen/search/score/team.test.csv");
const STATE: &str = include_str!("../../web/src/lib/schwimmen/search/score/state.test.csv");

/// One test case: column name -> cell. The description is plain text, every other cell is JSON.
struct Row(HashMap<String, String>);

impl Row {
    fn description(&self) -> &str {
        &self.0["description"]
    }

    fn get<T: DeserializeOwned>(&self, column: &str) -> T {
        let cell = self
            .0
            .get(column)
            .unwrap_or_else(|| panic!("no column {column}"));
        serde_json::from_str(cell)
            .unwrap_or_else(|error| panic!("{}: {column}: {error}", self.description()))
    }

    fn genders(&self) -> Vec<Gender> {
        self.get::<Vec<u8>>("genders")
            .into_iter()
            .map(|it| match it {
                0 => Gender::Male,
                1 => Gender::Female,
                _ => panic!("{}: unknown gender {it}", self.description()),
            })
            .collect()
    }

    fn relays(&self) -> Vec<RelayConfiguration> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Relay {
            team: bool,
            discipline_indices: Vec<usize>,
        }
        self.get::<Vec<Relay>>("relays")
            .into_iter()
            .map(|it| RelayConfiguration {
                team: it.team,
                discipline_indices: it.discipline_indices,
            })
            .collect()
    }

    /// No limits except for the columns that both the team and the state table have.
    fn configuration(&self) -> Configuration {
        let genders = self.genders();
        Configuration {
            all_must_swim: false,
            min_swimmers_per_team: self.get("minSwimmersPerTeam"),
            max_swimmers_per_team: genders.len(),
            min_males_per_team: 0,
            min_females_per_team: 0,
            num_teams: 1,
            max_time_difference_per_relay_seconds: 0.0,
            min_starts_per_swimmer: vec![0; genders.len()],
            max_starts_per_swimmer: vec![usize::MAX; genders.len()],
            relays: self.relays(),
            genders,
            discipline_to_swimmer_to_time: self.get("disciplineToSwimmerToTime"),
        }
    }
}

fn rows(table: &str) -> Vec<Row> {
    let rows: Vec<Row> = csv::ReaderBuilder::new()
        .delimiter(b'|')
        .quoting(false)
        .trim(csv::Trim::All)
        .from_reader(table.as_bytes())
        .deserialize()
        .map(|row| Row(row.expect("malformed table")))
        .collect();
    assert!(!rows.is_empty());
    rows
}

fn team(relays: Vec<Vec<usize>>) -> TeamState {
    let relays = relays
        .into_iter()
        .map(|swimmer_indices| RelayState { swimmer_indices })
        .collect();
    TeamState { relays }
}

/// The names the tables use: `MinOneMale` is "min-one-male".
fn names<E: Debug>(errors: &[E]) -> Vec<String> {
    let kebab_case = |name: String| {
        name.chars().fold(String::new(), |mut result, c| {
            if c.is_uppercase() && !result.is_empty() {
                result.push('-');
            }
            result.extend(c.to_lowercase());
            result
        })
    };
    errors
        .iter()
        .map(|it| kebab_case(format!("{it:?}")))
        .collect()
}

#[test]
fn penalty_is_5_minutes() {
    assert_eq!(PENALTY_SECONDS_PER_VIOLATION, 300.0);
}

#[test]
fn relay_table() {
    for row in rows(RELAY) {
        let description = row.description();
        let genders = row.genders();
        let times: Vec<Vec<Option<f64>>> = row.get("disciplineToSwimmerToTime");
        let configuration = RelayConfiguration {
            team: row.get("team"),
            discipline_indices: row.get("disciplineIndices"),
        };
        let relay = RelayState {
            swimmer_indices: row.get("swimmerIndices"),
        };

        assert_eq!(
            relay_time(&relay, &configuration, &times),
            row.get::<f64>("expectedTime"),
            "time of: {description}"
        );
        assert_eq!(
            relay_score(&relay, &configuration, &times, &genders),
            row.get::<f64>("expectedScore"),
            "score of: {description}"
        );
        assert_eq!(
            names(&validate_relay(&relay, &genders)),
            row.get::<Vec<String>>("expectedErrors"),
            "errors of: {description}"
        );
    }
}

#[test]
#[should_panic(expected = "swimmer has no time for this discipline")]
fn swimmer_without_time_is_a_programming_error() {
    let relay = RelayState {
        swimmer_indices: vec![0],
    };
    let configuration = RelayConfiguration {
        team: false,
        discipline_indices: vec![0],
    };
    relay_time(&relay, &configuration, &[vec![None]]);
}

#[test]
fn team_table() {
    for row in rows(TEAM) {
        let description = row.description();
        let configuration = Configuration {
            max_swimmers_per_team: row.get("maxSwimmersPerTeam"),
            min_males_per_team: row.get("minMalesPerTeam"),
            min_females_per_team: row.get("minFemalesPerTeam"),
            ..row.configuration()
        };
        let team = team(row.get("swimmerIndices"));
        let expected_errors: Vec<String> = row.get("expectedErrors");
        let expected_relay_errors: Vec<Vec<String>> = row.get("expectedRelayErrors");

        assert_eq!(
            team_score(&team, &configuration),
            row.get::<f64>("expectedScore"),
            "score of: {description}"
        );
        let validity = validate_team(&team, &configuration);
        let relay_errors: Vec<_> = validity.relay_errors.iter().map(|it| names(it)).collect();
        assert_eq!(
            names(&validity.errors),
            expected_errors,
            "errors of: {description}"
        );
        assert_eq!(
            relay_errors, expected_relay_errors,
            "relay errors of: {description}"
        );
        assert_eq!(
            validity.is_valid(),
            expected_errors.is_empty() && expected_relay_errors.concat().is_empty(),
            "validity of: {description}"
        );
    }
}

#[test]
fn state_table() {
    for row in rows(STATE) {
        let description = row.description();
        let configuration = Configuration {
            all_must_swim: row.get("allMustSwim"),
            num_teams: row.get("numTeams"),
            max_time_difference_per_relay_seconds: row.get("maxTimeDifferencePerRelaySeconds"),
            min_starts_per_swimmer: row.get("minStartsPerSwimmer"),
            max_starts_per_swimmer: row.get("maxStartsPerSwimmer"),
            ..row.configuration()
        };
        let teams: Vec<Vec<Vec<usize>>> = row.get("swimmerIndices");
        let state = State {
            teams: teams.into_iter().map(team).collect(),
        };
        let expected_errors: Vec<String> = row.get("expectedErrors");
        let expected_team_errors: Vec<Vec<String>> = row.get("expectedTeamErrors");

        assert_eq!(
            state_score(&state, &configuration),
            row.get::<f64>("expectedScore"),
            "score of: {description}"
        );
        let validity = validate_state(&state, &configuration);
        let team_errors: Vec<_> = validity.teams.iter().map(|it| names(&it.errors)).collect();
        assert_eq!(
            names(&validity.errors),
            expected_errors,
            "errors of: {description}"
        );
        assert_eq!(
            team_errors, expected_team_errors,
            "team errors of: {description}"
        );
        assert_eq!(
            validity.is_valid(),
            expected_errors.is_empty() && expected_team_errors.concat().is_empty(),
            "validity of: {description}"
        );
    }
}
