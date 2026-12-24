import { HighPerfConfiguration } from "../../eingabe/configuration.ts";
import { State } from "../state/state";
import { teamScore, TeamScoreConfiguration, TeamValidity, validateTeam } from "./team";
import { penaltySecondsPerViolation } from "./common";
import { relayTime } from "./relay.ts";

/** The part of the configuration that scoring a complete state depends on. */
export type StateScoreConfiguration = TeamScoreConfiguration &
  Pick<
    HighPerfConfiguration,
    "allMustSwim" | "numTeams" | "maxTimeDifferencePerRelaySeconds" | "minStartsPerSwimmer" | "maxStartsPerSwimmer"
  >;

export enum StateError {
  MIN_STARTS_PER_SWIMMER = "min-starts-per-swimmer",
  MAX_STARTS_PER_SWIMMER = "max-starts-per-swimmer",
  ALL_MUST_SWIM = "all-must-swim",
  SWIMMER_IN_MULTIPLE_TEAMS = "swimmer-in-multiple-teams",
  MAX_TIME_DIFFERENCE_PER_RELAY = "max-time-difference-per-relay",
}

export interface StateValidity {
  valid: boolean;
  errors: StateError[];
  teamValidities: TeamValidity[];
}

function calculateStartsPerSwimmer(state: State, configuration: StateScoreConfiguration): Int8Array {
  const swimmerStarts = new Int8Array(configuration.numSwimmers);
  for (const teamState of state.teams) {
    for (const relayState of teamState.relays) {
      for (const swimmerIndex of relayState.swimmerIndices) {
        swimmerStarts[swimmerIndex]++;
      }
    }
  }
  return swimmerStarts;
}

function calculateMinStartsPerSwimmerViolations(
  startsPerSwimmer: Int8Array,
  configuration: StateScoreConfiguration,
): number {
  let violations = 0;
  for (let swimmerIndex = 0; swimmerIndex < startsPerSwimmer.length; swimmerIndex++) {
    const starts = startsPerSwimmer[swimmerIndex];
    violations += Math.max(configuration.minStartsPerSwimmer[swimmerIndex] - starts, 0);
  }
  return violations;
}

function calculateMaxStartsPerSwimmerViolations(
  startsPerSwimmer: Int8Array,
  configuration: StateScoreConfiguration,
): number {
  let violations = 0;
  for (let schimmerIndex = 0; schimmerIndex < startsPerSwimmer.length; schimmerIndex++) {
    const starts = startsPerSwimmer[schimmerIndex];
    violations += Math.max(starts - configuration.maxStartsPerSwimmer[schimmerIndex], 0);
  }
  return violations;
}

function calculateAllMustSwimViolations(startsPerSwimmer: Int8Array, configuration: StateScoreConfiguration): number {
  if (!configuration.allMustSwim) {
    return 0;
  }

  let violations = 0;
  for (let schimmerIndex = 0; schimmerIndex < startsPerSwimmer.length; schimmerIndex++) {
    const starts = startsPerSwimmer[schimmerIndex];
    if (starts == 0) {
      violations++;
    }
  }
  return violations;
}

function calculateSwimmerInMultipleTeamsViolations(state: State, configuration: StateScoreConfiguration): number {
  const hasMultipleTeams = new Int8Array(configuration.numSwimmers);
  const primaryTeamNumber = new Int8Array(configuration.numSwimmers);
  for (let i = 0; i < primaryTeamNumber.length; i++) {
    primaryTeamNumber[i] = -1;
  }

  for (let teamIndex = 0; teamIndex < state.teams.length; teamIndex++) {
    const teamState = state.teams[teamIndex];
    for (const relayState of teamState.relays) {
      for (const swimmerIndex of relayState.swimmerIndices) {
        if (hasMultipleTeams[swimmerIndex] == 0) {
          if (primaryTeamNumber[swimmerIndex] == -1) {
            primaryTeamNumber[swimmerIndex] = teamIndex;
          } else if (primaryTeamNumber[swimmerIndex] != teamIndex) {
            hasMultipleTeams[swimmerIndex] = 1;
          }
        }
      }
    }
  }

  let violations = 0;
  for (const hasMultiple of hasMultipleTeams) {
    if (hasMultiple == 1) {
      violations++;
    }
  }

  return violations;
}

function calculateRelayTimeDifferencePenaltySeconds(state: State, configuration: StateScoreConfiguration): number {
  if (configuration.numTeams <= 1) {
    return 0;
  }

  let penalty = 0;
  for (let relayIndex = 0; relayIndex < configuration.relays.length; relayIndex++) {
    let max = 0;
    let min = 9999999;
    for (const teamState of state.teams) {
      const relayConfiguration = configuration.relays[relayIndex];
      const time = relayTime(teamState.relays[relayIndex], relayConfiguration, configuration.disciplineToSwimmerToTime);
      max = Math.max(time, max);
      min = Math.min(time, min);
    }
    const timeDifference = max - min;
    if (timeDifference > configuration.maxTimeDifferencePerRelaySeconds) {
      penalty += timeDifference + penaltySecondsPerViolation;
    }
  }

  return penalty;
}

function calculateStateViolations(
  state: State,
  configuration: StateScoreConfiguration,
): { minStarts: number; maxStarts: number; allMustSwim: number; swimmerInMultipleTeams: number } {
  const startsPerSwimmer = calculateStartsPerSwimmer(state, configuration);
  return {
    minStarts: calculateMinStartsPerSwimmerViolations(startsPerSwimmer, configuration),
    maxStarts: calculateMaxStartsPerSwimmerViolations(startsPerSwimmer, configuration),
    allMustSwim: calculateAllMustSwimViolations(startsPerSwimmer, configuration),
    swimmerInMultipleTeams: calculateSwimmerInMultipleTeamsViolations(state, configuration),
  };
}

export function stateScore(state: State, configuration: StateScoreConfiguration): number {
  let teamsScore = 0;
  for (const teamState of state.teams) {
    teamsScore += teamScore(teamState, configuration);
  }

  const violations = calculateStateViolations(state, configuration);
  return (
    teamsScore +
    penaltySecondsPerViolation *
      (violations.minStarts + violations.maxStarts + violations.allMustSwim + violations.swimmerInMultipleTeams) +
    calculateRelayTimeDifferencePenaltySeconds(state, configuration)
  );
}

export function validateState(state: State, configuration: StateScoreConfiguration): StateValidity {
  const teamValidities = state.teams.map((team) => validateTeam(team, configuration));

  const violations = calculateStateViolations(state, configuration);
  const errors = [
    violations.minStarts > 0 && StateError.MIN_STARTS_PER_SWIMMER,
    violations.maxStarts > 0 && StateError.MAX_STARTS_PER_SWIMMER,
    violations.allMustSwim > 0 && StateError.ALL_MUST_SWIM,
    violations.swimmerInMultipleTeams > 0 && StateError.SWIMMER_IN_MULTIPLE_TEAMS,
    calculateRelayTimeDifferencePenaltySeconds(state, configuration) > 0 && StateError.MAX_TIME_DIFFERENCE_PER_RELAY,
  ].filter((it) => it !== false);

  return { valid: errors.length === 0 && teamValidities.every((it) => it.valid), errors, teamValidities };
}
