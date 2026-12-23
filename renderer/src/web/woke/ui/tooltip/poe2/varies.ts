// The game's item text keeps # for a number each copy has its own ("Area Level: #").
// With no copy to read it from, the word stands in (Guy's pick, 23 Dec 2026).

/** The line up to its unknown number, and the words that stand in for it; null when there is none. */
export function variesParts (line: string): [lead: string, words: string] | null {
  const uncut = /^(.*\bto )level #$/i.exec(line)
  if (uncut) return [uncut[1], 'a level that varies']
  const pair = /^([^#]+: )#(?:\/(\d+))?$/.exec(line)
  return pair && [pair[1], pair[2] ? `varies, out of ${pair[2]}` : 'varies']
}

export const withVaries = (line: string): string => variesParts(line)?.join('') ?? line
