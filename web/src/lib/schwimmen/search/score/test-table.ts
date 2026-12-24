import { parse } from "csv-parse/sync";

/**
 * Parses a table of test cases: one case per row, columns separated by "|". The description is plain text, every other
 * cell is JSON. The format is language-neutral, because the Rust tests in /rust read the same files.
 */
export function parseTestTable<T extends { description: string }>(content: string): T[] {
  // quote: cells contain JSON strings, so double quotes must not be treated as csv quotes
  const rows: Record<string, string>[] = parse(content, { delimiter: "|", quote: "`", trim: true, columns: true });
  return rows.map(
    ({ description, ...cells }) =>
      ({
        description,
        ...Object.fromEntries(Object.entries(cells).map(([column, cell]) => [column, JSON.parse(cell)])),
      }) as T,
  );
}
