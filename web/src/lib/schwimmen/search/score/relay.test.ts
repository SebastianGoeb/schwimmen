import { expect, test } from "vitest";
import { relayScore, relayTime, validateRelay } from "./relay.ts";
import { parseTestTable } from "./test-table.ts";
import table from "./relay.test.csv?raw";
import { HighPerfConfiguration, HighPerfRelayConfiguration } from "../../eingabe/configuration.ts";
import { RelayState } from "../state/state.ts";

type RelayScoreTestSpec = {
  description: string;
  expectedTime: number;
  expectedScore: number;
  expectedErrors: string[];
} & HighPerfRelayConfiguration &
  Pick<HighPerfConfiguration, "disciplineToSwimmerToTime" | "numSwimmers" | "genders"> &
  RelayState;

test.each(parseTestTable<RelayScoreTestSpec>(table))(
  "$description -> $expectedScore",
  ({
    expectedTime,
    expectedScore,
    expectedErrors,
    disciplineToSwimmerToTime,
    team,
    disciplineIndices,
    swimmerIndices,
    numSwimmers,
    genders,
  }) => {
    const time = relayTime({ swimmerIndices }, { team, disciplineIndices }, disciplineToSwimmerToTime);
    expect(time).toBe(expectedTime);

    const score = relayScore(
      { swimmerIndices },
      { team, disciplineIndices },
      disciplineToSwimmerToTime,
      numSwimmers,
      genders,
    );
    expect(score).toBe(expectedScore);

    const validity = validateRelay({ swimmerIndices }, numSwimmers, genders);
    expect(validity).toEqual({ valid: expectedErrors.length == 0, errors: expectedErrors });
  },
);

test("a swimmer without a time for their discipline is a programming error", () => {
  const relay = { team: false, disciplineIndices: [0] };
  expect(() => relayTime({ swimmerIndices: [0] }, relay, [[undefined]])).toThrow("Programmierfehler");
});
