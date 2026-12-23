// A league's name for a tight spot (the price check's title bar): its first
// word (Guy, 23 Dec). "Conquerors of Wraeclast" is "Conquerors", "Dawn of the
// Hunt" "Dawn", a private "Masters of Chaos (PL12345)" "Masters". The mode in
// front stays, short: "HC Conquerors", or two leagues would read the same.
// The full name is on the title's hover.
const MODES: Record<string, string> = { HC: 'HC', Hardcore: 'HC', SSF: 'SSF', R: 'R', Ruthless: 'R' }

// First words that say nothing on their own ("My League (PL123)").
const FILLER = new Set(['The', 'A', 'An', 'My', 'Our'])

export function shortLeagueName (id: string): string {
  const words = id.trim().split(/\s+/)
  const modes: string[] = []
  while (words.length > 1 && Object.hasOwn(MODES, words[0])) modes.push(MODES[words.shift()!])
  if (words.length > 1 && FILLER.has(words[0]) && !words[1].startsWith('(')) words.shift()
  return [...modes, words[0]].join(' ')
}
