// Made-up logs of both games: a player going between maps, side areas, bosses,
// home and elsewhere, with quiet gaps, AFK, restarts, deaths and other players.
import fs from 'fs'
import path from 'path'

export const FIX = path.resolve(__dirname, '../../../../testing/fixtures/client-logs')
export const AREAS_JSON = path.resolve(__dirname, '../../../../renderer/public/data/poe2/areas.json')

export function random (seed: number) {
  const rnd = () => {
    seed = (seed + 0x6D2B79F5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  return { rnd, one: <T>(l: readonly T[]): T => l[Math.floor(rnd() * l.length)], upto: (n: number) => Math.floor(rnd() * n) }
}
export type Random = ReturnType<typeof random>

const ONE: Array<[string, string]> = [
  ['MapWorldsStrand', 'Strand'], ['MapWorldsStrand', 'Strand'], ['MapWorldsCemetery', 'Cemetery'], ['MapWorldsCitySquare', 'City Square'], ['MapWorldsDunes', 'Dunes'], ['MapWorldsJungleValley', 'Jungle Valley'],
  ['MapWorldsMemoryVault2', "Zealot's Vault"], ['MapWorldsMemoryVault1', "Machinist's Vault"], ['MapWorldsPrimordialBoss3', 'Absence of Patience and Wisdom'], ['MavenHub', "The Maven's Crucible"], ['MapWorldsShapersRealm', "The Shaper's Realm"],
  ['SettlersBossFallenStar', 'Starfall Crater'], ['SettlersBossFallenStar2', 'Starfall Crater'], ['MapSideArea1', 'Suffering Halls'], ['AbyssLeagueDepths', 'Abyssal Depths'], ['Abyss_Hub', 'The Hub'], ['ChayulaLeagueTower_1', 'Tower'],
  ['HideoutLuxurious', 'Luxurious Hideout'], ['HideoutLuxurious', 'Luxurious Hideout'], ['HeistHub', 'The Rogue Harbour'], ['HeistBunker', 'Bunker'], ['Labyrinth_Airlock', "Aspirants' Plaza"], ['1_3_town', 'The Sarn Encampment'], ['2_10_town', 'Oriath Docks'], ['1_1_2', 'The Coast'], ['2_9_3', 'The Descent'],
  ['ExpeditionLogBook_Forest', 'Forest Ruins'], ['Delve_Main', 'Azurite Mine'], ['Menagerie_Hub', 'The Menagerie'], ['SanctumFoyer_1', 'The Forbidden Sanctum'], ['KalguuranSettlersLeague', 'Kingsmarch'], ['MapAtziri1', 'The Apex of Sacrifice'], ['AfflictionTown', 'Wildwood']
]
const NPCS = ['Einhar, Beastmaster', 'Alva, Master Explorer', 'Niko, Master of the Depths', 'Sister Cassia', 'Jun, Veiled Master', 'Strange Voice', 'The Maven', 'The Envoy', 'Tane Octavius', 'Kirac', 'Merveil', 'Oshabi', 'The Trialmaster', 'Dannig, Warrior Skald', 'Zed']
const SAYS = ['The Nameless Seer has appeared nearby.', 'Ha! Another beast.', 'Time to see what lies below.', 'Feed me!', "I'll be watching."]

export function madeLog (r: Random, poe2: boolean, steps: number): string[] {
  const table = JSON.parse(fs.readFileSync(AREAS_JSON, 'utf-8'))
  const list = table.areas as Record<string, unknown> | undefined
  const ids2: Array<[string, string]> = Object.entries(list ?? {}).map(([id, a]: [string, any]) => [id, Array.isArray(a) ? String(a[0]) : String(a.name ?? id)])
  const maps2 = ids2.filter(([id]) => /^Map(?!Hideout|Uber)/.test(id))
  const other2 = ids2.filter(([id]) => /^(Abyss_|Expedition|Hideout|Conquerors_|Delirium|G\d+_town|G_Endgame|MapUber|Breach|Sanctum|MapHideout)/.test(id))
  const pool: Array<[string, string]> = poe2
    ? [...Array.from({ length: 10 }, () => r.one(maps2)), ...Array.from({ length: 12 }, () => r.one(other2.length ? other2 : maps2)), r.one(ids2), ['HideoutFelled', 'Felled Hideout'], ['HideoutFelled', 'Felled Hideout'], ['MapSomethingNew', 'Something New'], ['MapHideoutShrine_Claimable', 'Shrine Hideout'], ['Conquerors_New', 'New Castle'], ['ExpeditionLogBook_Tundra', 'Frigid Bluffs'], ['ExpeditionSubArea_Cave', 'Cave']]
    : ONE
  let t = Date.UTC(2026, 9, 3, 3) + r.upto(40) * 86_400_000 + r.upto(86_400) * 1000
  const p = (n: number) => String(n).padStart(2, '0')
  const out: string[] = []
  const stamp = () => { const d = new Date(t); return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}` }
  const say = (s: string, tag = 'INFO Client 4242') => out.push(`${stamp()} 11223344 cffb0716 [${tag}] ${s}`)
  const wait = (max: number) => { t += r.upto(max * 1000) }
  const me = r.one(['Zed', 'Exile_one'])
  const alt = 'Mule'
  const friend = 'Pal'
  const levels: Record<string, number> = { [me]: 80 + r.upto(10), [alt]: 30, [friend]: 90 }
  const recent: Array<[string, string, string, number]> = []
  let who = me
  for (let i = 0; i < steps; i++) {
    let [id, name] = r.one(pool)
    let level = /Map|Conq|Exped/.test(id) ? 65 + r.upto(20) : 1 + r.upto(83)
    let seed = r.rnd() < 0.06 ? '' : String(1 + r.upto(9e8))
    if (recent.length && r.rnd() < 0.45) [id, name, seed, level] = r.one(recent.slice(-4))
    recent.push([id, name, seed, level])
    out.push(`${stamp()} 11223344 1186a0e0 [DEBUG Client 4242] Generating level ${level} area "${id}"${seed ? ` with seed ${seed}` : ''}`)
    wait(6)
    const names = r.rnd() < 0.93
    if (names) poe2 ? say(`[SCENE] Set Source [${name}]`) : say(`: You have entered ${name}.`)
    for (let k = r.upto(7); k > 0; k--) {
      wait(r.one([5, 40, 200, 500]))
      const x = r.rnd()
      if (x < 0.16) say(`: ${r.one([who, who, who, friend])} has been slain.`)
      else if (x < 0.27) { const c = r.one([who, who, friend]); say(`: ${c} (${c === friend ? 'Slayer' : 'Elementalist'}) is now level ${++levels[c]}`) } else if (x < 0.34) say(': AFK mode is now ON. Autoreply "This player is AFK."')
      else if (x < 0.41) say(': AFK mode is now OFF.')
      else if (x < 0.6) say(`${r.one(NPCS)}: ${r.one(SAYS)}`)
      else if (x < 0.63) say(`${who}: Out of mana!`)
      else if (x < 0.7) say(`${r.one(['#', '$', '%', '&', '@From '])}${friend}: ${r.one(['hi', ': Zed has been slain.', 'You have entered Strand.'])}`)
      else if (x < 0.73) out.push('a line without a time')
      else if (x < 0.76 && poe2) say(`[SCENE] Set Source [${r.one(['(null)', 'Act 3', name, 'Atlas'])}]`)
      else if (x < 0.78) say('Loading Mirage Terrain MIRAGE')
      else say('Enumerated adapter: made up', 'DEBUG Client 4242')
    }
    wait(r.one([20, 200, 900]))
    const y = r.rnd()
    if (y < 0.05) t += (14 + r.upto(4)) * 60_000
    else if (y < 0.08) t += r.upto(20) * 3_600_000
    else if (y < 0.13) {
      t += r.one([20, 200, 2000, 9000]) * 1000
      out.push(`${stamp()} ***** LOG FILE OPENING *****`)
      if (r.rnd() < 0.3) who = who === me ? alt : me
    } else if (y < 0.17) {
      say(`Connected to ams02.login.pathofexile${poe2 ? '2' : ''}.com in 15ms.`)
      if (r.rnd() < 0.5) who = who === me ? alt : me
    } else if (y < 0.18) t -= r.upto(100) * 1000
  }
  return out
}
