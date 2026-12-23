import { stat, pseudoStatByRef } from '@/assets/data'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import type { FiltersCreationContext } from '../create-stat-filters'
import { FilterTag, type InternalTradeId } from '../interfaces'
import { propToFilter } from './item-property'
import { statToNotFilter } from './utils'

type Job = NonNullable<NonNullable<ParsedItem['heistContract']>['requiredJob']>

const JOB_IDS: Record<Job, InternalTradeId> = {
  'Lockpicking': 'item.heist_job_lockpicking',
  'Brute Force': 'item.heist_job_bruteforce',
  'Perception': 'item.heist_job_perception',
  'Demolition': 'item.heist_job_demolition',
  'Counter-Thaumaturgy': 'item.heist_job_counterthaumaturgy',
  'Trap Disarmament': 'item.heist_job_trapdisarmament',
  'Agility': 'item.heist_job_agility',
  'Deception': 'item.heist_job_deception',
  'Engineering': 'item.heist_job_engineering'
}

const ENCHANTS = stat('# Enchant Modifiers')

export function applyHeistRules (ctx: FiltersCreationContext) {
  const { item } = ctx
  if (item.rarity === ItemRarity.Unique) return
  if (item.category === ItemCategory.HeistContract) contractRows(ctx, item.heistContract)
  if (item.category === ItemCategory.HeistBlueprint) blueprintRows(ctx, item.heistBlueprint)
}

/** A number searched as it is, whatever the search range. */
function addCount (ctx: FiltersCreationContext, ref: string, tradeId: InternalTradeId, value: number | undefined) {
  if (value === undefined) return
  ctx.filters.push(propToFilter({
    ref,
    tradeId,
    roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value },
    sources: [],
    disabled: false
  }, { ...ctx, searchInRange: 0 }))
}

function contractRows (ctx: FiltersCreationContext, contract: ParsedItem['heistContract']) {
  if (contract?.requiredJob && contract.jobLevel) {
    const id = JOB_IDS[contract.requiredJob]
    addCount(ctx, id, id, contract.jobLevel)
  }
  if (contract?.targetValue === 'Priceless') {
    ctx.filters.push(propToFilter({
      ref: 'Heist Target: Priceless',
      tradeId: 'item.heist_target_priceless',
      roll: undefined,
      sources: [],
      disabled: false
    }, ctx))
  }
}

function blueprintRows (ctx: FiltersCreationContext, blueprint: ParsedItem['heistBlueprint']) {
  // One without enchants is searched among those without.
  if (!ctx.filters.some(row => row.tag === FilterTag.Enchant)) {
    ctx.filters.push(statToNotFilter({ stat: pseudoStatByRef(ENCHANTS)!, type: ModifierType.Pseudo, disabled: false }))
  }
  addCount(ctx, 'Wings Revealed: #', 'item.heist_wings_revealed', blueprint?.wingsRevealed)
  addCount(ctx, 'Total Wings: #', 'item.heist_wings_total', blueprint?.wingsTotal)
}
