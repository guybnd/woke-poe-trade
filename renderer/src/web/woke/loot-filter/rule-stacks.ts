// The Rules tab's stack sizes (gold, splinters): the scale over the ladder and
// the field in each row.
import { computed, ref, watch } from 'vue'
import { readStyle } from './edits'
import type { TierNode } from './groups'
import { ownActions } from './look'
import { tierName } from './parse'
import { firstLive } from './rule-rows'
import type { RulesCtx } from './rule-select'
import { cleanStackSize, stackLadder, tierStack, unreachableTiers } from './stack'

export function useRuleStacks ({ store, config, sel }: RulesCtx) {
  const { selType, group } = sel
  // What you're typing or dragging: shown at once, saved when you let go.
  const stackDrafts = ref<Record<string, number>>({})
  watch(selType, () => { stackDrafts.value = {} })
  // Undo or a reset moves the number out from under a draft.
  watch(() => config().edits, () => { stackDrafts.value = {} })

  function stackSizeOf (t: TierNode): number | null {
    const size = tierStack(t)
    return size == null ? null : stackDrafts.value[t.tier] ?? size
  }
  // Your own rules and the safety net hold copies: those change with what made them.
  const stacksEditable = computed(() => Boolean(group.value) && !group.value!.type.startsWith('woke->'))
  const hasStacks = computed(() => stacksEditable.value && group.value!.tiers.some(t => !t.disabled && tierStack(t) != null))
  const ladder = computed(() => stacksEditable.value ? stackLadder(group.value!.tiers, stackSizeOf) : null)
  const stuckTiers = computed(() => stacksEditable.value && group.value ? unreachableTiers(group.value.tiers, stackSizeOf).map(stackTierName) : [])

  function stackTierName (tier: string): string {
    const t = group.value?.tiers.find(x => x.tier === tier)
    return t ? tierName(firstLive(t)) : tier
  }

  function stackColour (tier: string): string {
    const t = group.value?.tiers.find(x => x.tier === tier)
    if (!t) return 'var(--w-panel-2)'
    const look = readStyle(ownActions(firstLive(t)))
    // Gold's piles are all on black: their text is what tells them apart.
    const c = look.background && look.background[0] + look.background[1] + look.background[2] > 120 ? look.background : look.text
    return c ? `rgb(${c[0]}, ${c[1]}, ${c[2]})` : 'var(--w-panel-2)'
  }

  function previewStack (tier: string, size: number) {
    stackDrafts.value = { ...stackDrafts.value, [tier]: size }
  }

  function dropStackDraft (tier: string) {
    stackDrafts.value = Object.fromEntries(Object.entries(stackDrafts.value).filter(([k]) => k !== tier))
  }

  function setStack (tier: string, size: number) {
    dropStackDraft(tier)
    const t = group.value?.tiers.find(x => x.tier === tier)
    const type = selType.value
    if (!t || !type || tierStack(t) === size) return
    const mine = config().edits.find(e => e.kind === 'stack' && e.type === type && e.tier === tier)
    if (mine && store.sourceStack(type, tier) === size) store.removeEdit(mine.id)
    else store.edit({ kind: 'stack', type, tier, size })
  }

  function onStackInput (t: TierNode, e: Event) {
    const size = cleanStackSize((e.target as HTMLInputElement).value)
    if (size != null) previewStack(t.tier, size)
  }

  // Esc leaves the field the way it came. The panel blurs it right after.
  function cancelStack (t: TierNode, e: Event) {
    dropStackDraft(t.tier)
    ;(e.target as HTMLInputElement).value = String(tierStack(t) ?? '')
  }

  function onStackChange (t: TierNode, e: Event) {
    const input = e.target as HTMLInputElement
    const size = cleanStackSize(input.value)
    // Left empty: back to what it was.
    if (size == null) {
      dropStackDraft(t.tier)
      input.value = String(tierStack(t) ?? '')
      return
    }
    input.value = String(size)
    setStack(t.tier, size)
  }

  return { stackSizeOf, hasStacks, ladder, stuckTiers, stackTierName, stackColour, previewStack, dropStackDraft, setStack, onStackInput, cancelStack, onStackChange }
}
