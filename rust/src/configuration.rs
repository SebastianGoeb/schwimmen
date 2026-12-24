//! The fixed input of a search. Swimmers, disciplines and relays are identified by their index.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RelayConfiguration {
    /// The discipline of each leg.
    pub discipline_indices: Vec<usize>,
    /// In a team relay everybody swims at once, so the slowest swimmer determines the time.
    pub team: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Configuration {
    pub all_must_swim: bool,
    pub min_swimmers_per_team: usize,
    pub max_swimmers_per_team: usize,
    pub min_males_per_team: usize,
    pub min_females_per_team: usize,
    pub num_teams: usize,
    pub max_time_difference_per_relay_seconds: f64,
    /// Indexed by swimmer.
    pub min_starts_per_swimmer: Vec<usize>,
    /// Indexed by swimmer.
    pub max_starts_per_swimmer: Vec<usize>,
    pub relays: Vec<RelayConfiguration>,
    /// Indexed by swimmer, so its length is the number of swimmers.
    pub genders: Vec<Gender>,
    /// Seconds, indexed by discipline, then swimmer. `None` if the swimmer has no time for the discipline.
    pub discipline_to_swimmer_to_time: Vec<Vec<Option<f64>>>,
}
