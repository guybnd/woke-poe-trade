// Changing whole tiers on the Rules tab: shown or hidden, on or off, their
// look, "Show from", and taking the changes back. Your own rules (one item
// each) and picked items change their own edits instead of the tier.
import { computed } from 'vue'
import { toast } from '../ui/layer'
import type { FilterEdit, StylePatch } from './edits'
import { alsoShownBy, groupName } from './groups'
import type { TierNode } from './groups'
import { showFrom, showFromChanges } from './ladder'
import { tierLabel } from './names'
import { tierName } from './parse'
import type { Visibility } from './parse'
import { emptied, firstLive, touchesTier } from './rule-rows'
import type { RulesCtx } from './rule-select'

export function useRuleTiers ({ store, config, sel, anchor }: RulesCtx, bulkOwnRules: (t: TierNode, change: { visibility?: Visibility, patch?: StylePatch }) => unknown) {
  const { selType, selTier, group, tier, lad, band, bulkLook, isOwnGroup } = sel

  // A NeverSink group of hide-only rules (Maps to hide): on/off switches, not
  // a ladder with looks nobody sees.
  const isSwitchGroup = computed(() => Boolean(group.value) && !isOwnGroup.value && !group.value!.type.startsWith('woke->') &&
    // As NeverSink ships it: hiding every tier yourself mustn't turn a ladder into switches.
    group.value!.tiers.every(t => store.sourceVisibility(group.value!.type, t.tier) === 'Hide'))

  function setRuleOn (t: TierNode, on: boolean) {
    const type = selType.value
    if (!type || on === !t.disabled) return
    // Back to how NeverSink has it is no change at all.
    const prev = config().edits.find(e => e.kind === 'visibility' && e.type === type && e.tier === t.tier && e.on !== undefined)
    if (prev) store.removeEdit(prev.id)
    else store.edit({ kind: 'visibility', type, tier: t.tier, visibility: firstLive(t).visibility, on })
  }

  // "Show from T16": one pick sets every tier, folded or not, so nobody has to
  // split a band in the side panel to hide part of it.
  const showFromList = computed(() => showFrom(lad.value))
  const showFromOptions = computed(() => [
    ...(showFromList.value.at == null ? [{ value: 'mixed', label: 'Mixed' }] : []),
    ...showFromList.value.tiers.map((x, i) => ({ value: String(i), label: i === showFromList.value.tiers.length - 1 ? `${x.label} (all)` : x.label })),
    { value: '-1', label: 'Nothing (hide all)' }
  ])

  function setShowFrom (v: string) {
    const type = selType.value
    if (!type || v === 'mixed') return
    const changes = showFromChanges(showFromList.value, Number(v))
    if (!changes.length) return
    const undo = store.editsWithUndo(changes.map(c => ({ kind: 'visibility' as const, type, tier: c.tier, visibility: c.visibility })))
    const pick = showFromList.value.tiers[Number(v)]
    toast(pick ? `Showing ${groupName(type)} from ${pick.label}` : `Hiding all ${groupName(type)}`, { anchor: anchor(), undo })
  }

  // Uncomments every tier of a row (one undo for a folded band).
  function setRowOn (tiers: TierNode[]) {
    const type = selType.value
    if (!type) return
    const off = tiers.filter(t => t.disabled && !emptied(t))
    if (!off.length) return
    // One "on" edit per tier, in one step: it replaces your own "off" (keeping the
    // Show or Hide it carried), and still works if NeverSink has it off as well.
    store.editsWithUndo(off.map(t => {
      const mine = config().edits.find(e => e.kind === 'visibility' && e.type === type && e.tier === t.tier && e.on === false)
      return { kind: 'visibility' as const, type, tier: t.tier, visibility: mine?.kind === 'visibility' ? mine.visibility : firstLive(t).visibility, on: true }
    }))
  }

  function setRowShown (tiers: TierNode[], show: boolean) {
    const type = selType.value
    if (!type) return
    const visibility: Visibility = show ? 'Show' : 'Hide'
    if (isOwnGroup.value) {
      for (const t of tiers) {
        const own = ownEditFor(t)
        if (own) store.edit({ ...own, visibility, patch: {} })
      }
      return
    }
    store.editsWithUndo(tiers.map(t => ({ kind: 'visibility' as const, type, tier: t.tier, visibility })))
  }

  function ownEditFor (t: TierNode) {
    const id = t.blocks[0]?.editId
    return config().edits.find(e => e.kind === 'item' && e.id === id) as Extract<FilterEdit, { kind: 'item' }> | undefined
  }

  function patchTier (patch: StylePatch) {
    if (!selType.value || !selTier.value) return
    if (bulkLook.value) {
      bulkOwnRules(tier.value!, { patch })
      return
    }
    if (isOwnGroup.value) {
      const own = tier.value && ownEditFor(tier.value)
      if (own) store.edit({ ...own, patch })
      return
    }
    if (band.value) {
      const type = selType.value
      store.editsWithUndo(band.value.map(t => ({ kind: 'style' as const, type, tier: t.tier, patch })))
      return
    }
    store.edit({ kind: 'style', type: selType.value, tier: selTier.value, patch })
  }

  function setTierVisibility (v: Visibility) {
    if (!selType.value || !selTier.value) return
    if (bulkLook.value) {
      bulkOwnRules(tier.value!, { visibility: v })
      return
    }
    if (isOwnGroup.value) {
      const own = tier.value && ownEditFor(tier.value)
      if (own) store.edit({ ...own, visibility: v, patch: {} })
      return
    }
    if (band.value) {
      const type = selType.value
      store.editsWithUndo(band.value.map(t => ({ kind: 'visibility' as const, type, tier: t.tier, visibility: v })))
      return
    }
    store.edit({ kind: 'visibility', type: selType.value, tier: selTier.value, visibility: v })
  }

  // A hidden tier whose items another rule still shows (its Fated twin, say):
  // said on the tier, so "hidden" never quietly means "still drops".
  const shownElsewhere = computed(() => store.doc.value && selType.value && selTier.value && !isOwnGroup.value
    ? alsoShownBy(store.doc.value, selType.value, selTier.value)
    : [])

  function hideElsewhere () {
    const list = shownElsewhere.value
    if (!list.length) return
    const undo = store.editsWithUndo(list.map(o => ({ kind: 'visibility' as const, type: o.type, tier: o.tier, visibility: 'Hide' as const })))
    toast(`Hid ${list.map(o => `${groupName(o.type)} › ${tierName(o.block)}`).join(', ')}`, { anchor: anchor(), undo })
  }

  function tierChanged (t: string): boolean {
    return config().edits.some(e => e.type === selType.value && touchesTier(e, t))
  }

  function resetTier (t: string) {
    const type = selType.value
    const undo = store.changeWithUndo(c => { c.edits = c.edits.filter(e => !(e.type === type && touchesTier(e, t))) })
    toast(`${tierLabel(t)} is back to NeverSink's`, { anchor: anchor(), undo })
  }

  const groupHiddenByMe = computed(() => config().edits.some(e => e.kind === 'group' && e.type === selType.value))
  function toggleGroup () {
    if (!selType.value) return
    store.edit({ kind: 'group', type: selType.value, hidden: !groupHiddenByMe.value })
  }

  return { isSwitchGroup, setRuleOn, showFromList, showFromOptions, setShowFrom, setRowOn, setRowShown, ownEditFor, patchTier, setTierVisibility, shownElsewhere, hideElsewhere, tierChanged, resetTier, groupHiddenByMe, toggleGroup }
}
