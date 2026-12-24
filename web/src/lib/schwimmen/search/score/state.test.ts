import { expect, test } from "vitest";
import { stateScore, StateScoreConfiguration, validateState } from "./state.ts";
import { parseTestTable } from "./test-table.ts";
import table from "./state.test.csv?raw";

type StateScoreTestSpec = {
  description: string;
  minStartsPerSwimmer: number[];
  maxStartsPerSwimmer: number[];
  swimmerIndices: number[][][]; // team -> relay -> leg -> swimmer
  expectedScore: number;
  expectedErrors: string[];
  expectedTeamErrors: string[][];
} & Pick<
  StateScoreConfiguration,
  | "genders"
  | "disciplineToSwimmerToTime"
  | "relays"
  | "numTeams"
  | "minSwimmersPerTeam"
  | "allMustSwim"
  | "maxTimeDifferencePerRelaySeconds"
>;

test.each(parseTestTable<StateScoreTestSpec>(table))("$description -> $expectedScore", (spec) => {
  const configuration: StateScoreConfiguration = {
    ...spec,
    numSwimmers: spec.genders.length,
    minStartsPerSwimmer: Int8Array.from(spec.minStartsPerSwimmer),
    maxStartsPerSwimmer: Int8Array.from(spec.maxStartsPerSwimmer),
    // the other team limits are covered by team.test.csv
    maxSwimmersPerTeam: spec.genders.length,
    minMalesPerTeam: 0,
    minFemalesPerTeam: 0,
  };
  const state = {
    teams: spec.swimmerIndices.map((team) => ({ relays: team.map((swimmerIndices) => ({ swimmerIndices })) })),
  };

  expect(stateScore(state, configuration)).toBe(spec.expectedScore);

  const validity = validateState(state, configuration);
  expect(validity.errors).toEqual(spec.expectedErrors);
  expect(validity.teamValidities.map((it) => it.errors)).toEqual(spec.expectedTeamErrors);
  expect(validity.valid).toBe([...spec.expectedErrors, ...spec.expectedTeamErrors.flat()].length === 0);
});
