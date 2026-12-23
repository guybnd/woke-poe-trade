// The game's item text keeps # for a number each copy has its own ("Area Level: #").
// With no copy to read it from, the word stands in (Guy's pick, 23 Dec 2026).
// A list each copy has its own is named after its label: "Pacts: <Pacts>".

/** The line up to its unknown number or list, and the words that stand in for it; null when there is none. */
export function variesParts (line: string): [lead: string, words: string] | null {
  const uncut = /^(.*\bto )level #$/i.exec(line)
  if (uncut) return [uncut[1], 'a level that varies']
  const list = /^([^<]+: )<(.+)>$/.exec(line)
  if (list && list[1] === `${list[2]}: `) return [list[1], 'varies']
  const pair = /^([^#]+: )#(?:\/(\d+))?$/.exec(line)
  return pair && [pair[1], pair[2] ? `varies, out of ${pair[2]}` : 'varies']
}

export const withVaries = (line: string): string => variesParts(line)?.join('') ?? line
