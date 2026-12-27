// The Alt+F card, the same for every item: whether it shows, why, what it's
// worth and its step. A step is set where the item is decided: its row on the
// Loot tab, its base's rank in Gear, or else a rule of its own.
import { computed } from 'vue'
import { CSTEP_NAMES, CURRENCY_TYPE } from './currency-settings'
import type { CStep, ItemEdit } from './currency-settings'
import { isGem, gemSectionRule, isLevellingRule, isRecipeRule, placeLine, rowOfItem } from './card-row'
import * as write from './currency-edit'
import { OWN_RULE_TYPE, conditionSignature } from './edits'
import type { StylePatch } from './edits'
import { rankForStep, scoreLine, useItemScore } from './item-score'
import type { ItemFacts } from './item-facts'
import { LV_GEAR_TYPE, QUESTLIKE_NOTE, levellingNote } from './levelling-gear'
import { useLootAnswer } from './loot-answer'
import { isPoe2Loot, lootPriceText } from './loot-game'
import { currencyFullLook } from './loot-looks'
import { POE2_LOOT } from './loot-numbers2'
import { lootRows } from './loot-rows'
import { evalCondition, matchItem } from './match'
import type { MatchResult } from './match'
import { OWN_REST_TYPE, PLAIN_GEAR } from './own-base'
import { ruleLabel } from './parse'
import { chancingWhy, keptUniqueWhy, plainFlaskWhy, restWhy, ruleNote } from './rule-names'
import { CHANCING_TYPE } from './chancing'
import { gateConds } from './levelling'
import type { FilterBlock } from './parse'
import { SAFETY_RULE_TYPE } from './safety'
import { PRESET_TYPE } from './preset-rules'
import { BUILD_RULE_TYPE } from './build-rules'
import { RULE_TYPE } from './rules'
import { GEAR_STEP_CSS, LOOT_STEP_CSS } from './step-css'
import { STEP_SHORT } from './score-steps'
import type { LootFilterStore } from './store'
import { WEIGHT_TYPE } from './weight-settings'
import type { LootFilterWidget } from './widget'

export interface CardStep {
  // Its number key.
  key: string
  label: string
  title: string
  css?: string
  // The step the item is on now.
  on: boolean
  disabled: boolean
  run: () => void
}

export interface CardProps {
  store: LootFilterStore
  config: LootFilterWidget
  facts: ItemFacts
  match: MatchResult
  areaLevel: number
}

// The step a Loot, Gear or levelling gear rule shows its items at (none: a rule of another kind).
function stepOfRule (b: FilterBlock | null): CStep | null {
  if (b?.type !== CURRENCY_TYPE && b?.type !== WEIGHT_TYPE && b?.type !== LV_GEAR_TYPE) return null
  if (b.tier === 'faint') return 0
  const m = /^(?:s|flask[a-z]*)([0-5])$/.exec(b.tier ?? '')
  return m && Number(m[1]) as CStep
}

const NO_MAPS_STEP = 'A map keeps the look of its tier; this shows it'

export function useItemCard (props: CardProps) {
  const cfg = computed(() => props.config.presets.currency)
  const name = computed(() => props.facts.baseType || props.facts.name)

  // When the safety net is what shows the item, the card works on the rule
  // behind it: that's the one a step or Go to rule is about.
  const byNet = computed(() => props.match.final?.block.type === SAFETY_RULE_TYPE)
  const behind = computed<MatchResult | null>(() => {
    const doc = props.store.doc.value
    if (!doc || !byNet.value) return null
    return matchItem({ ...doc, blocks: doc.blocks.filter(b => b.type !== SAFETY_RULE_TYPE) }, { ...props.facts, areaLevel: props.areaLevel })
  })
  const rule = computed<FilterBlock | null>(() => (behind.value?.final ?? props.match.final)?.block ?? null)
  const isOwn = computed(() => rule.value?.type === OWN_RULE_TYPE)
  // A normal map is the Loot tab's (its Maps slider), though the rule that
  // shows it is our skeleton's.
  const plainMap = computed(() => cfg.value.on && !byNet.value && rule.value?.type === OWN_REST_TYPE && /^maps\d+$/.test(rule.value.tier ?? ''))
  const byLevelling = computed(() => !byNet.value && rule.value?.type === LV_GEAR_TYPE)
  const byLoot = computed(() => !byNet.value && (rule.value?.type === CURRENCY_TYPE || plainMap.value))

  // ---- the Loot tab's row ----
  const listed = computed(() => lootRows(props.store, { gems: isGem(props.facts) }))
  const row = computed(() => rowOfItem(listed.value, cfg.value, props.facts, props.match.final?.block ?? null))
  const stack = computed(() => Math.max(1, props.facts.stackSize ?? 1))
  const loot = useLootAnswer(props.store, cfg, row, stack)
  const onRow = computed(() => byLoot.value && !!row.value)
  // The section and row it is on the Loot tab, for the rule's name and Go to rule.
  const place = computed(() => {
    if (row.value) return { cat: row.value.cat, catName: loot.catName.value, name: row.value.name }
    const sec = gemSectionRule(rule.value?.comment ?? '')
    return sec && { cat: sec.cat, catName: sec.name, name: name.value }
  })

  // ---- Gear's score ----
  const { score, setRank, dropRank } = useItemScore(props.store, props.config, () => props.facts, () => props.match)
  const byScore = computed(() => rule.value?.type === WEIGHT_TYPE && !byNet.value && !!score.value)
  // Always show / Always hide is for a rare's base; a flask has its rank only.
  // Never on Base ranks hides its white and magic ones too.
  const canMode = computed(() => byScore.value && !score.value!.flask && !!score.value!.base && (props.facts.rarity === 'Rare' || props.config.presets.weights.bases[score.value!.base] === 'never'))
  const baseMode = computed(() => {
    const m = canMode.value ? props.config.presets.weights.bases[score.value!.base!] : undefined
    return m === 'never' ? 'off' : m ?? 'auto'
  })
  const ownRank = computed(() => byScore.value && !!score.value!.base && score.value!.base in props.config.presets.weights.ranks)
  function setBaseMode (v: 'auto' | 'off') {
    const w = props.config.presets.weights
    const rest = Object.fromEntries(Object.entries(w.bases).filter(([n]) => n !== score.value!.base))
    w.bases = v === 'off' ? { ...rest, [score.value!.base!]: v } : rest
  }

  // ---- a rule of its own ----
  const ownEdit = computed(() => isOwn.value ? props.config.edits.find(e => e.kind === 'item' && e.id === rule.value!.editId) as Extract<LootFilterWidget['edits'][number], { kind: 'item' }> | undefined : undefined)
  const named = computed(() => !!props.facts.baseType && props.store.canName(props.facts.baseType))
  const canOwn = computed(() => !byLoot.value && !byScore.value && named.value && (isOwn.value ? !!ownEdit.value : !!rule.value?.type && !!rule.value.tier))
  function setOwn (visibility: 'Show' | 'Hide', patch: StylePatch) {
    const from = ownEdit.value ?? { type: rule.value!.type!, tier: rule.value!.tier!, anchor: conditionSignature(rule.value!) }
    // Shown ones, and one the safety net shows, go above every other rule.
    const pin = visibility === 'Show' || byNet.value ? { pin: true } : {}
    props.store.edit({ kind: 'item', type: from.type, tier: from.tier, base: props.facts.baseType!, visibility, patch, anchor: from.anchor, ...pin })
  }
  const stepLook = (n: CStep) => currencyFullLook(n, '', cfg.value)
  const sameLook = (p: StylePatch, n: CStep) => {
    const s = stepLook(n)
    return p.fontSize === s.fontSize && JSON.stringify([p.text, p.background, p.border]) === JSON.stringify([s.text, s.background, s.border])
  }

  // ---- what it does now ----
  // Always the matched rule's doing. What the settings say only gives the
  // reason, while it comes to the same: a levelling rule, or a change to the
  // whole rule from an older version, can decide over them.
  const visible = computed(() => props.match.visibility !== 'Hide')
  const said = computed(() => {
    if (onRow.value) return loot.shown.value
    if (byScore.value) return baseMode.value === 'off' ? 0 : baseMode.value === 'always' ? Math.max(1, score.value!.step) : score.value!.step
    const own = ownEdit.value
    return own?.visibility === 'Show' ? ([1, 2, 3, 4, 5] as CStep[]).find(n => sameLook(own.patch, n)) ?? 0 : 0
  })
  const step = computed(() => visible.value ? (byNet.value && rule.value?.type === LV_GEAR_TYPE ? null : stepOfRule(rule.value)) ?? said.value : 0)
  const agrees = computed(() => step.value === said.value && visible.value === (said.value !== 0 || (onRow.value && loot.verdict.value === 'Faint')))
  // Your changes to the whole rule, made in an older version.
  const older = computed(() => props.config.edits.filter(e => e.type === rule.value?.type && (e.kind === 'group' || (e.kind !== 'item' && 'tier' in e && e.tier === rule.value.tier))))
  const olderSwitch = computed(() => older.value.some(e => e.kind === 'group' || e.kind === 'visibility'))
  // Hidden by the rule we're sure of, but a showing rule above might catch it
  // first (its copy doesn't say enough): never claim "Hidden" then.
  const maybe = computed(() => !visible.value && props.match.uncertain.some(u => u.block.visibility !== 'Hide'))
  const verdict = computed(() => {
    if (maybe.value) return 'Probably shows'
    if (onRow.value && agrees.value) return loot.verdict.value
    if (!visible.value) return 'Hidden'
    if (step.value === 0 || !(onRow.value || byScore.value || byLevelling.value)) return 'Shows'
    return `Shows · ${byScore.value ? STEP_SHORT[step.value] : CSTEP_NAMES[step.value]}`
  })

  function placeOf (b: { type: string | null, tier: string | null }): string {
    const at = place.value
    const s = b.type === CURRENCY_TYPE && at ? /^s([0-5])$/.exec(b.tier ?? '') : null
    if (s) return `Loot › ${at!.catName}, ${CSTEP_NAMES[Number(s[1])]}`
    // A map's or waystone's tier rule is its Loot row's.
    if (at && b.type === OWN_REST_TYPE && /^maps(up)?\d+$/.test(b.tier ?? '')) return `Loot › ${at.catName}, ${at.name}`
    return ruleLabel(b.type, b.tier)
  }

  // Why, when the settings say something else or nothing.
  function whyNot (b: FilterBlock): string {
    // Shown whatever its score ("every rare at this Strictness", weights.ts).
    const always = byScore.value && visible.value ? /always: (.+)$/.exec(b.comment ?? '')?.[1] : null
    if (always && !older.value.length) return `Always shows: ${always}. ${scoreLine(score.value!)}.`
    if (olderSwitch.value) return `An older change of yours ${visible.value ? 'shows' : 'hides'} this whole rule (${placeOf(b)}). Drop it in the editor, on History.`
    if (isLevellingRule(b.comment)) return `The levelling rules show it at ${CSTEP_NAMES[step.value]} below maps.`
    // The game knows a transfigured gem only by its base gem.
    if (onRow.value && props.facts.transfigured) return `The filter can't tell the versions of ${props.facts.filterBase ?? 'a transfigured gem'} apart, so the loudest one's step decides.`
    return isRecipeRule(b.comment) ? placeLine(b.tier ?? '', b.comment, props.facts, cfg.value) : ruleWhy(b)
  }

  // A rule that isn't the Loot or Gear settings' own answer: what it's for.
  function ruleWhy (b: FilterBlock): string {
    // Its look or limits aren't what the filter wrote.
    if (older.value.length) return `An older change of yours is on this rule (${placeOf(b)}). See it in the editor, on History.`
    const at = { ...props.facts, areaLevel: props.areaLevel }
    const rest = b.type === OWN_REST_TYPE
      ? restWhy(b, {
          visible: visible.value,
          loot: !cfg.value.on ? 'off' : gateConds(cfg.value).some(c => evalCondition(c, at) === false) ? 'later' : 'on',
          gear: props.config.presets.weights.on,
          newestFlasks: !!props.store.doc.value?.blocks.some(x => x.type === OWN_REST_TYPE && x.tier === 'newestflasks'),
          inMaps: props.areaLevel >= (isPoe2Loot() ? 65 : 68)
        })
      : null
    if (rest) return rest
    const note = b.type === PRESET_TYPE || b.type === BUILD_RULE_TYPE || b.type === RULE_TYPE ? ruleNote(b.comment) : ''
    if (note) return `${b.type === PRESET_TYPE ? 'Preset' : b.type === BUILD_RULE_TYPE ? 'Your build' : 'Your rule'}: ${note}.`
    if (b.type === CURRENCY_TYPE && b.tier?.startsWith('u-')) return keptUniqueWhy(b.tier)
    if (b.type === CHANCING_TYPE) return chancingWhy(b.comment, props.config.presets.chancing.extra.includes(props.facts.baseType ?? ''))
    if (b.type === WEIGHT_TYPE && /: (?:always hide|never): these bases$/.test(b.comment)) return `${name.value}: Always hide.`
    if (b.type === WEIGHT_TYPE) return plainFlaskWhy(b.comment) ?? `${byScore.value || visible.value ? 'A rule of Gear\'s' : 'Gear has no score for it, so its rule for the rest'} ${!visible.value ? 'hides it' : step.value ? `shows it at ${STEP_SHORT[step.value]}` : 'shows it faint'}.`
    return `Rule: ${placeOf(b)}.`
  }

  const why = computed(() => {
    const b = rule.value
    if (!b) return "No rule matches, so it drops with the game's default look."
    if (byNet.value) {
      const min = isPoe2Loot() ? lootPriceText(POE2_LOOT.safetyMinDiv * (props.store.prices.divine?.value ?? POE2_LOOT.divineFallback)) : `${props.config.safetyNet.minChaos}c`
      const net = `Your price safety net shows it: worth ${min} or more.`
      return b.type === SAFETY_RULE_TYPE ? net : `${net} Without it: ${placeOf(b)}, ${behind.value!.visibility === 'Hide' ? 'hidden' : 'shown'}.`
    }
    if (onRow.value || byScore.value ? !agrees.value : olderSwitch.value) return whyNot(b)
    if (onRow.value) return `${loot.whyLine.value ? `${loot.whyLine.value}. ` : ''}Set by ${loot.decides.value}.`
    if (byLoot.value) return placeLine(plainMap.value ? 'mapfloor' : b.tier ?? '', b.comment, props.facts, cfg.value)
    if (byScore.value) {
      const s = score.value!
      const own = baseMode.value === 'off' ? `${s.base}: Always hide. `
        : baseMode.value === 'always' && s.step === 0 ? `${s.base}: Always show. `
          : s.pinned ? `Always shows: ${s.pinned}. ` : ''
      return `${own}${scoreLine(s)}.`
    }
    if (byLevelling.value) {
      const note = levellingNote(b.comment)
      return note === QUESTLIKE_NOTE ? `Always shows: ${note}.` : `The levelling rules ${visible.value ? 'show' : 'hide'} it: ${note}.`
    }
    if (isOwn.value) return visible.value ? 'Your own rule for this item.' : 'Your own rule hides it.'
    return ruleWhy(b)
  })

  // What it's worth: the price the filter uses. Gear has none: it's scored.
  const price = computed(() => {
    const i = row.value
    if (byScore.value) return 'No price: scored by its base and mods'
    if (!i) return 'No price'
    const yours = loot.edit.value.price != null
    if (loot.fixed.value != null || (i.none && !yours)) return 'No price'
    const n = i.uniques?.filter(u => u.counted).length ?? 0
    const each = `~${lootPriceText(loot.base.value, i.name)}`
    const from = yours ? 'yours' : n ? `average of ${n} unique${n === 1 ? '' : 's'}` : i.why ? 'base price' : i.est ? 'a guess' : 'poe.ninja'
    const pile = loot.pile.value
    return pile > 1 ? `${each} each, ${pile} of them (${from})` : `${each} (${from})`
  })

  // ---- setting the step ----
  const putRow = (patch: Partial<ItemEdit>) => {
    // A special row's points and Always on Gear would decide over the step.
    const w = props.config.presets.weights
    const n = row.value!.name
    if (patch.step != null && w.cases?.[n] != null) w.cases = Object.fromEntries(Object.entries(w.cases).filter(([k]) => k !== n))
    for (const k of ['caseOff', 'caseAlways'] as const) if (patch.step != null && w[k]?.includes(n)) w[k] = w[k]!.filter(x => x !== n)
    write.setItemEdit(cfg.value, row.value!.name, Object.fromEntries(Object.entries({ ...loot.edit.value, ...patch }).filter(([, v]) => v !== undefined)) as ItemEdit)
  }

  const reason = computed(() => byLoot.value ? 'It has no row of its own on the Loot tab: Go to rule opens the rule'
    : byScore.value ? 'Its mods decide it, not its base: Go to rule opens Gear'
      : named.value ? 'No rule to change for this item' : "The filter can't name this item, so it can't have a rule of its own")

  const steps = computed<CardStep[]>(() => {
    if (onRow.value && loot.normalMap.value) {
      const on = loot.mode.value === 'always'
      return [{ key: '1', label: 'Show', title: NO_MAPS_STEP, on, disabled: false, run: () => putRow({ step: undefined, supply: 1, priced: undefined }) }]
    }
    if (byScore.value) {
      const s = score.value!
      return ([1, 2, 3, 4] as const).map(n => {
        const to = rankForStep(s, n)
        const at = step.value === n
        return {
          key: String(n),
          label: STEP_SHORT[n],
          css: GEAR_STEP_CSS[n],
          on: at,
          disabled: !to,
          title: !s.base ? reason.value : at ? `${name.value} lands on ${STEP_SHORT[n]}` : to ? `${s.base}: ${to.label}, for every one of it` : `No rank of its base brings it to ${STEP_SHORT[n]}`,
          run: () => {
            if (baseMode.value !== 'auto') setBaseMode('auto')
            if (to && to.key !== s.rank) setRank(to.key)
          }
        }
      })
    }
    return ([1, 2, 3, 4, 5] as CStep[]).map(n => ({
      key: String(n),
      label: CSTEP_NAMES[n],
      css: LOOT_STEP_CSS[n],
      on: step.value === n,
      disabled: !onRow.value && !canOwn.value,
      title: onRow.value ? `${row.value!.name}: always ${CSTEP_NAMES[n]}, whatever the price` : canOwn.value ? `A rule of its own: ${name.value} always shows, looking ${CSTEP_NAMES[n]}` : reason.value,
      run: () => { if (onRow.value) putRow({ step: n, supply: undefined, priced: undefined }); else setOwn('Show', stepLook(n)) }
    }))
  })
  const hide = computed<CardStep>(() => {
    const can = onRow.value || canMode.value || canOwn.value
    return {
      key: '0',
      label: 'Hide',
      on: onRow.value ? loot.mode.value === 'off' : canMode.value ? baseMode.value === 'off' : isOwn.value && !visible.value,
      disabled: !can,
      title: canMode.value ? `Always hide every rare ${score.value!.base}` : can ? `Always hide ${name.value}` : byScore.value && score.value!.flask ? "A flask has no Always hide: Don't care, in Gear, is the lowest" : reason.value,
      run: () => {
        if (onRow.value) putRow({ step: 0, supply: undefined, priced: undefined })
        else if (!canMode.value) setOwn('Hide', {})
        else if (baseMode.value !== 'off') setBaseMode('off')
      }
    }
  })
  // Takes back what the item itself was set to: its price, score or the rule
  // below decides again.
  const auto = computed(() => {
    const e = loot.edit.value
    const set = onRow.value ? e.step != null || e.supply === 1 || !!e.priced : byScore.value ? baseMode.value !== 'auto' || ownRank.value : isOwn.value
    const label = byScore.value ? 'By score' : !onRow.value ? 'Filter decides' : loot.normalMap.value ? 'By tier' : loot.secMode.value === 'auto' ? 'By price' : 'As its section'
    return {
      label,
      on: !set,
      title: set ? `Back to ${label.toLowerCase()}` : `Nothing set for this item: ${label.toLowerCase()}`,
      run: () => {
        if (!set) return
        if (onRow.value) putRow({ step: undefined, supply: undefined, priced: undefined })
        else if (byScore.value) {
          if (baseMode.value !== 'auto') setBaseMode('auto')
          if (ownRank.value) dropRank()
        } else if (ownEdit.value) props.store.removeEdit(ownEdit.value.id)
      }
    }
  })

  // ---- the label ----
  const look = computed(() => onRow.value && agrees.value && !older.value.length
    ? currencyFullLook(loot.shown.value || 1, row.value!.cat, cfg.value, { conds: row.value!.conds, name: row.value!.name, hidden: loot.shown.value === 0 })
    : null)

  // ---- Go to rule ----
  // These rules open the item's own row on the Loot tab.
  const opensRow = (b: FilterBlock) => (b.type === CURRENCY_TYPE && /^s[0-5]$/.test(b.tier ?? '')) || plainMap.value || /^map(\d+|floor)$/.test(b.tier ?? '') || gemSectionRule(b.comment) != null
  // So do the filter's plain rules, which hold a priced item until prices are in.
  const plainRow = (b: FilterBlock) => b.type === OWN_REST_TYPE && !/^maps/.test(b.tier ?? '') && !PLAIN_GEAR.test(b.tier ?? '')
  // Right after the start there are no rows until prices are in: a jump waits
  // for them, or it would open the Loot tab's first page.
  const goToWaits = computed(() => !place.value && !props.store.prices.lootLookup.value && !!rule.value && (opensRow(rule.value) || plainRow(rule.value)))
  const goTo = computed<{ at: { type: string, tier: string }, label: string } | null>(() => {
    const b = rule.value
    if (!b?.type || !b.tier || b.tier.startsWith('#')) return null
    const label = placeOf(b)
    const loot = (tier: string) => ({ at: { type: CURRENCY_TYPE, tier }, label })
    // A step rule, or a normal map's tier rule, opens the item's own row on the Loot tab.
    if (place.value && opensRow(b)) return loot(`cat:${place.value.cat}:${place.value.name}`)
    // Any of our own map or waystone rules opens the Maps page, and the rest of
    // the filter's plain rules the item's own page.
    if (b.type === OWN_REST_TYPE) {
      if (/^maps/.test(b.tier)) return loot('mapfloor')
      if (PLAIN_GEAR.test(b.tier)) return { at: { type: WEIGHT_TYPE, tier: 'weights' }, label }
      if (place.value) return loot(`cat:${place.value.cat}:${place.value.name}`)
    }
    if (b.type === CURRENCY_TYPE) return loot(isRecipeRule(b.comment) ? 'recipes' : b.tier)
    if (b.type === WEIGHT_TYPE && byScore.value) return { at: { type: WEIGHT_TYPE, tier: score.value!.flask ? 'flask' : 'weights' }, label }
    return { at: { type: b.type, tier: b.tier }, label }
  })

  return { name, verdict, visible, maybe, why, price, steps, hide, auto, look, goTo, goToWaits, placeOf, onRow, byScore, byLoot }
}
