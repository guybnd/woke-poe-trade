// The lines of a passive's stat. The game's text breaks a long sentence with
// the same "\n" that sets two stats apart ("Regenerate 5 Mana\nper second, up
// to 50 per second"), so a line that carries on the one before joins it.
const CARRIES_ON = /\b(?:an?|the|per|from|past|than|against|and|or|of|to|for|on|in|with|by|if|equal|grants|Cast|\d+% (?:more|less|increased|reduced))$/

export function statLines (stat: string): string[] {
  const out: string[] = []
  for (const line of stat.split('\n').map(l => l.trim()).filter(Boolean)) {
    const last = out.at(-1)
    if (last != null && !line.startsWith('•') && (/^[a-z]/.test(line) || /^Recently\b/.test(line) || CARRIES_ON.test(last))) out[out.length - 1] = `${last} ${line}`
    else out.push(line)
  }
  return out
}
