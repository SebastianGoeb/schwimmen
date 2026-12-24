import { HighPerfConfiguration } from "../../eingabe/configuration.ts";
import { TeamState } from "../state/state";
import { Gender } from "../../eingabe/gender.ts";
import { relayScore, RelayValidity, validateRelay } from "./relay.ts";
import { penaltySecondsPerViolation } from "./common";

/** The part of the configuration that scoring a single team depends on. */
export type TeamScoreConfiguration = Pick<
  HighPerfConfiguration,
  | "minSwimmersPerTeam"
  | "maxSwimmersPerTeam"
  | "minMalesPerTeam"
  | "minFemalesPerTeam"
  | "relays"
  | "numSwimmers"
  | "genders"
  | "disciplineToSwimmerToTime"
>;

export enum TeamError {
  MIN_SWIMMERS = "min-swimmers",
  MAX_SWIMMERS = "max-swimmers",
  MIN_MALES = "min-males",
  MIN_FEMALES = "min-females",
}

export interface TeamValidity {
  valid: boolean;
  errors: TeamError[];
  relayValidities: RelayValidity[];
}

function countSwimmers(teamState: TeamState, configuration: TeamScoreConfiguration) {
  const swimmerPresent = new Int8Array(configuration.numSwimmers);
  for (const relayState of teamState.relays) {
    for (const swimmerIndex of relayState.swimmerIndices) {
      swimmerPresent[swimmerIndex] = 1;
    }
  }

  let numSwimmers = 0;
  for (const isPresent of swimmerPresent) {
    numSwimmers += isPresent;
  }
  return numSwimmers;
}

function countGenders(teamState: TeamState, configuration: TeamScoreConfiguration): { males: number; females: number } {
  const male = 1;
  const female = 2;

  const swimmerGenders = new Int8Array(configuration.numSwimmers);
  for (const relayState of teamState.relays) {
    for (const swimmerIndex of relayState.swimmerIndices) {
      if (configuration.genders[swimmerIndex] == Gender.MALE) {
        swimmerGenders[swimmerIndex] = male;
      } else {
        swimmerGenders[swimmerIndex] = female;
      }
    }
  }

  let males = 0;
  for (const g of swimmerGenders) {
    if (g == male) {
      males++;
    }
  }

  let females = 0;
  for (const g of swimmerGenders) {
    if (g == female) {
      females++;
    }
  }
  return { males, females };
}

function calcTeamViolations(
  teamState: TeamState,
  configuration: TeamScoreConfiguration,
): { minSwimmers: number; maxSwimmers: number; minMales: number; minFemales: number } {
  const numSwimmers = countSwimmers(teamState, configuration);
  const { males, females } = countGenders(teamState, configuration);
  return {
    minSwimmers: Math.max(configuration.minSwimmersPerTeam - numSwimmers, 0),
    maxSwimmers: Math.max(numSwimmers - configuration.maxSwimmersPerTeam, 0),
    minMales: Math.max(configuration.minMalesPerTeam - males, 0),
    minFemales: Math.max(configuration.minFemalesPerTeam - females, 0),
  };
}

export function teamScore(teamState: TeamState, configuration: TeamScoreConfiguration): number {
  let relaysScore = 0;
  for (let relayIndex = 0; relayIndex < teamState.relays.length; relayIndex++) {
    relaysScore += relayScore(
      teamState.relays[relayIndex],
      configuration.relays[relayIndex],
      configuration.disciplineToSwimmerToTime,
      configuration.numSwimmers,
      configuration.genders,
    );
  }

  const violations = calcTeamViolations(teamState, configuration);
  return (
    relaysScore +
    penaltySecondsPerViolation *
      (violations.minSwimmers + violations.maxSwimmers + violations.minMales + violations.minFemales)
  );
}

export function validateTeam(teamState: TeamState, configuration: TeamScoreConfiguration): TeamValidity {
  const relayValidities = teamState.relays.map((relayState) =>
    validateRelay(relayState, configuration.numSwimmers, configuration.genders),
  );

  const violations = calcTeamViolations(teamState, configuration);
  const errors = [
    violations.minSwimmers > 0 && TeamError.MIN_SWIMMERS,
    violations.maxSwimmers > 0 && TeamError.MAX_SWIMMERS,
    violations.minMales > 0 && TeamError.MIN_MALES,
    violations.minFemales > 0 && TeamError.MIN_FEMALES,
  ].filter((it) => it !== false);

  return { valid: errors.length === 0 && relayValidities.every((it) => it.valid), errors, relayValidities };
}
