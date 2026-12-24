import { expect, test } from "vitest";
import { parseTestTable } from "./test-table.ts";
import table from "./team.test.csv?raw";
import { teamScore, TeamScoreConfiguration, validateTeam } from "./team.ts";

type TeamScoreTestSpec = {
  description: string;
  swimmerIndices: number[][]; // relay -> leg -> swimmer
  expectedScore: number;
  expectedErrors: string[];
  expectedRelayErrors: string[][];
} & Omit<TeamScoreConfiguration, "numSwimmers">;

test.each(parseTestTable<TeamScoreTestSpec>(table))("$description -> $expectedScore", (spec) => {
  const configuration = { ...spec, numSwimmers: spec.genders.length };
  const team = { relays: spec.swimmerIndices.map((swimmerIndices) => ({ swimmerIndices })) };

  expect(teamScore(team, configuration)).toBe(spec.expectedScore);

  const validity = validateTeam(team, configuration);
  expect(validity.errors).toEqual(spec.expectedErrors);
  expect(validity.relayValidities.map((it) => it.errors)).toEqual(spec.expectedRelayErrors);
  expect(validity.valid).toBe([...spec.expectedErrors, ...spec.expectedRelayErrors.flat()].length === 0);
});
