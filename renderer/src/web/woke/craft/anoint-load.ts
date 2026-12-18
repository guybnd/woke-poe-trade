// The anoint recipes for Craft's Anoint / Instil row, loaded once per game:
// PoE 1 from its passive tree and the game's oil recipes, PoE 2 from its own
// tree's emotion recipes. The same reads as Ctrl + Space's anoint list.
import { STAT_BY_REF_V2 } from '@/assets/data'
import { notableOils } from '@/web/price-check/filters/pseudo/anointments'
import { anointRecipes, type AnointRecipe } from '../search/lookups/anoint-list'
import { passiveList, poe2Passives, withOils } from '../search/lookups/tree'

const cache: Partial<Record<'poe1' | 'poe2', Promise<AnointRecipe[]>>> = {}

export function loadAnointRecipes (game: 'poe1' | 'poe2'): Promise<AnointRecipe[]> {
  const p = cache[game] ??= read(game)
  p.catch(() => { cache[game] = undefined })
  return p
}

async function read (game: 'poe1' | 'poe2'): Promise<AnointRecipe[]> {
  if (game === 'poe2') {
    const { loadPoe2PassiveTreeFile } = await import('@/assets/data/poe2/passive-tree')
    return anointRecipes(poe2Passives(await loadPoe2PassiveTreeFile()))
  }
  const { loadPassiveTree, passiveTreeClusters } = await import('../pob-builds/passive-tree')
  const nodes = await loadPassiveTree()
  const list = passiveList(nodes.values(), passiveTreeClusters()?.named ?? null)
  return anointRecipes(withOils(list, name => notableOils(name, STAT_BY_REF_V2)))
}
