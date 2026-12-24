//! A candidate line-up: which swimmer swims which leg.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    pub teams: Vec<TeamState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamState {
    pub relays: Vec<RelayState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelayState {
    /// The swimmer of each leg.
    pub swimmer_indices: Vec<usize>,
}
