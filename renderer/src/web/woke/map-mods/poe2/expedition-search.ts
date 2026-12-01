// Ctrl+Space in PoE 2 (0.5): Expedition remnant mods, Logbooks and Sagas.
//   "remnant mods"            every remnant mod, yours rated first
//   "remnant crit"            remnant mods with "crit" in them
//   "sagas", "logbook boss"   what each Saga does, and the bosses' area levels
//   "logbook mods"            what a Logbook's islands can have
// Fed through map-mods/poe2/search.ts, beside the waystone answers.
import { AppConfig } from '@/web/Config'
import type { Lookup, LookupAction, LookupCard, LookupContext } from '../../search/lookups/types'
import { RATE_TITLE, RATE_WORD } from '../rules'
import type { ModRating } from '../rules'
import type { MapModsWidget } from '../widget'
import { ALDURS_SAGA, LOGBOOK, SAGA_BOSS, islandBosses, remnantKey, sagaLine } from './expedition'
import type { ExpeditionData, RemnantMod } from './expedition'
import { poe2State } from './state'

const MAP_MODS_TYPE = 'woke-map-mods'
const REMNANT_SOURCE = 'https://poe2db.tw/us/Expedition#RemnantMod'
const LOGBOOK_SOURCE = 'https://poe2db.tw/us/Expedition_Logbook'
const MAX_ROWS = 40

const REMNANT_WORDS = /\bremnants?\b/
const MOD_WORDS = /\bmods?\b|\bmodifiers?\b/
const SAGA_WORDS = /\bsagas?\b/
const LOGBOOK_WORDS = /\blog ?books?\b/

function actions (ctx: LookupContext, source: string): LookupAction[] {
  const out: LookupAction[] = []
  if (ctx.tools.has(MAP_MODS_TYPE)) out.push({ label: 'Open Map mods', tool: MAP_MODS_TYPE })
  out.push({ label: 'Source: poe2db', url: source })
  return out
}

function ratings (): Record<string, ModRating> {
  try {
    const w = AppConfig().widgets.find(w => w.wmType === MAP_MODS_TYPE) as MapModsWidget | undefined
    if (!w || !w.poe2) return {}
    return poe2State(w).expedition.ratings
  } catch { return {} }
}

const ORDER: Record<ModRating, number> = { deadly: 0, warn: 1, good: 2, ok: 3 }

function remnantCard (id: string, title: string, mods: RemnantMod[], ctx: LookupContext): LookupCard {
  const rated = ratings()
  const rows = [...mods].sort((a, b) => ORDER[rated[remnantKey(a)] ?? 'ok'] - ORDER[rated[remnantKey(b)] ?? 'ok'])
  const marked = rows.filter(m => rated[remnantKey(m)])
  return {
    id,
    group: 'Atlas',
    name: title,
    sub: mods.length === 1
      ? (rated[remnantKey(mods[0])] ? RATE_TITLE[rated[remnantKey(mods[0])]] : 'Not rated')
      : `${mods.length} mods${marked.length ? `, ${marked.length} rated` : ''}`,
    icon: 'fas fa-gem',
    sections: [{
      table: {
        head: ['Mod', 'Side', 'Yours'],
        rows: rows.slice(0, MAX_ROWS).map(m => ({
          cells: [m.lines.join(', '), m.kind === 'S' ? 'Upside' : 'Downside', rated[remnantKey(m)] ? RATE_WORD[rated[remnantKey(m)]] : '–']
        }))
      }
    }, { text: ['Rate remnant mods in Map mods, Expedition tab: the price check of a Logbook or Saga lists your Bad and Care ones.'] }],
    actions: actions(ctx, REMNANT_SOURCE)
  }
}

function sagaCard (data: ExpeditionData, ctx: LookupContext): LookupCard {
  const bosses = islandBosses(data)
  return {
    id: 'poe2-expedition:sagas',
    group: 'Atlas',
    name: 'Logbooks and Sagas',
    sub: 'A Saga picks your next Logbook\'s boss',
    icon: 'fas fa-book',
    sections: [
      { text: [`${LOGBOOK} (0.5): reveals an Ocean Biome on the Atlas with at least one Grand Expedition. Used at a Logbook Expedition node; it has no mods of its own.`] },
      {
        label: 'Sagas: active in your inventory, they change the next reveal',
        rows: [...Object.keys(SAGA_BOSS), ALDURS_SAGA].map(s => ({ label: s, value: sagaLine(s) ?? '', item: { name: s } }))
      },
      ...(bosses.length
        ? [{ label: 'Bosses, by the area level they need', rows: bosses.map(b => ({ label: b.lines[0].replace(/^Area contains /, ''), value: `Area level ${b.level ?? '?'}+` })) }]
        : [])
    ],
    actions: actions(ctx, LOGBOOK_SOURCE)
  }
}

function islandCard (data: ExpeditionData, ctx: LookupContext): LookupCard {
  const mods = data.island.filter(m => !m.boss)
  return {
    id: 'poe2-expedition:islands',
    group: 'Atlas',
    name: 'Logbook island mods',
    sub: `${mods.length} mods a revealed island can have`,
    icon: 'fas fa-book',
    sections: [{ text: mods.map(m => m.lines.join(', ')) }],
    actions: actions(ctx, LOGBOOK_SOURCE)
  }
}

export function expeditionLookup (data: ExpeditionData | null): Lookup {
  return (query, ctx) => {
    const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
    if (q.length < 4 || !data) return []
    const out: LookupCard[] = []
    if (REMNANT_WORDS.test(q)) {
      const rest = q.replace(REMNANT_WORDS, ' ').replace(MOD_WORDS, ' ').replace(/\bexpedition\b/, ' ').replace(/\s+/g, ' ').trim()
      if (rest.length < 3) {
        out.push(remnantCard('poe2-remnant:all', 'Remnant mods', data.remnant, ctx))
      } else {
        const hits = data.remnant.filter(m => m.lines.some(l => l.toLowerCase().includes(rest)))
        if (hits.length) out.push(remnantCard(`poe2-remnant:text:${rest}`, `Remnant mods with "${rest}"`, hits, ctx))
      }
      return out
    }
    // "logbook mods", "island mods": what a reveal's islands can have.
    if ((LOGBOOK_WORDS.test(q) || /\bislands?\b/.test(q)) && MOD_WORDS.test(q)) return [islandCard(data, ctx)]
    // "sagas", "logbook boss", "expedition saga": the item cards carry the
    // one Saga's price; this one says what each does.
    if (SAGA_WORDS.test(q) || (LOGBOOK_WORDS.test(q) && /\bboss(?:es)?\b|\bhow\b|\bsaga/.test(q))) return [sagaCard(data, ctx)]
    return out
  }
}
