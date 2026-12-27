import fs from 'fs'
import path from 'path'

// Every map mod line in the game data (what the overlay matches against).
export function areaMods (): string[] {
  const ndjson = fs.readFileSync(path.resolve(__dirname, '../../../../renderer/public/data/en/stats.ndjson'), 'utf8')
  const out = new Set<string>()
  for (const line of ndjson.split('\n')) {
    if (!line.includes('fromAreaMods')) continue
    const entry = JSON.parse(line)
    for (const stat of ('stats' in entry ? entry.stats : [entry])) {
      if (!stat.fromAreaMods || stat.fromAreaMods === 'heist_exclusive') continue
      for (const m of stat.matchers) out.add(m.string)
    }
  }
  return [...out]
}
