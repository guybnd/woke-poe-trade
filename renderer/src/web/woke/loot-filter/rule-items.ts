// The items of the tier picked on the Rules tab: pick several, move them
// (menu or drag), hide them with rules of their own, take them off, add more.
import { computed, onUnmounted, ref } from 'vue'
import { openMenu, toast } from '../ui/layer'
import { basePrice } from './economy'
import { addEdit, conditionSignature, moveTargets, nextEditId } from './edits'
import type { FilterEdit, StylePatch } from './edits'
import { byPrice, pickBases } from './groups'
import type { AddResult, TierNode } from './groups'
import { tierLabel } from './names'
import { ruleLabel } from './parse'
import type { Visibility } from './parse'
import { classBasesOf, firstLive } from './rule-rows'
import type { RulesCtx } from './rule-select'
import { tierMoveEntries as sharedTierMoveEntries, useTierMove } from './tier-move'

const DRAG_TYPE = 'application/x-woke-bases'

export function useRuleItems ({ store, config, sel, anchor }: RulesCtx) {
  const { selType, selTier, picked, lastPicked, tier, isOwnGroup } = sel
  const dragOver = ref<string | null>(null)

  // Today's price of a base, in groups poe.ninja prices.
  function priceOf (base: string): number | null {
    return basePrice(store.prices.lookup.value, selType.value, base)
  }
  const tierItems = computed(() => byPrice(tier.value?.bases ?? [], priceOf))
  const targets = computed(() => store.doc.value && selType.value ? moveTargets(store.doc.value, selType.value) : [])

  // The editor follows the items to their new tier.
  const moveBases = useTierMove(store, {
    type: () => selType.value,
    from: () => selTier.value,
    anchor,
    after: (to) => { picked.value = []; selTier.value = to }
  })

  function pickBase (b: string, e: MouseEvent) {
    picked.value = pickBases(tierItems.value, picked.value, b, e.shiftKey, lastPicked.value)
    lastPicked.value = b
  }

  // ---- a class's bases, each hidden on its own ----

  // Game data loads a moment after start: look again until the catalog is there.
  const catalogTick = ref(0)
  let catalogTimer: ReturnType<typeof setTimeout> | undefined
  onUnmounted(() => { clearTimeout(catalogTimer) })
  const classBases = computed<string[]>(() => {
    // Read so a later tick looks again.
    if (isOwnGroup.value || catalogTick.value < 0) return []
    const bases = classBasesOf(tier.value)
    if (bases) return bases
    clearTimeout(catalogTimer)
    catalogTimer = setTimeout(() => { catalogTick.value++ }, 500)
    return []
  })

  function toggleClassBase (base: string) {
    const type = selType.value
    const t = tier.value
    if (!type || !t) return
    const own = config().edits.find(e => e.kind === 'item' && e.type === type && e.tier === t.tier && e.base === base)
    if (own) {
      const undo = store.removeEdit(own.id)
      toast(`${base} back to this rule`, { anchor: anchor(), undo })
      return
    }
    const undo = store.editWithUndo({ kind: 'item', type, tier: t.tier, base, visibility: 'Hide', patch: {}, anchor: conditionSignature(firstLive(t)) })
    toast(`Hid ${base}`, { anchor: anchor(), undo })
  }

  // ---- several items at once ----

  function ownVisibility (type: string, t: string, base: string): Visibility | undefined {
    const own = config().edits.find(e => e.kind === 'item' && e.type === type && e.tier === t && e.base === base)
    return own?.kind === 'item' ? own.visibility : undefined
  }

  // Changes the picked items' own rules, one undo for all of them.
  function bulkOwnRules (t: TierNode, change: { visibility?: Visibility, patch?: StylePatch }) {
    const type = selType.value
    if (!type || !picked.value.length) return undefined
    const block = firstLive(t)
    return store.editsWithUndo(picked.value.map(base => ({
      kind: 'item' as const,
      type,
      tier: t.tier,
      base,
      // A look change leaves an item you already hid hidden.
      visibility: change.visibility ?? ownVisibility(type, t.tier, base) ?? block.visibility,
      patch: change.patch ?? {},
      anchor: conditionSignature(block)
    })))
  }

  function bulkHide () {
    const t = tier.value
    if (!t) return
    const n = picked.value.length
    const undo = bulkOwnRules(t, { visibility: 'Hide' })
    picked.value = []
    if (undo) toast(`Hid ${n} item${n === 1 ? '' : 's'}`, { anchor: anchor(), undo })
  }

  function bulkTakeOff () {
    const type = selType.value
    const from = selTier.value
    if (!type || !from || !picked.value.length) return
    const bases = picked.value
    const moved = (e: FilterEdit, b: string) => e.kind === 'move' && e.type === type && e.base === b && e.to === from
    const undo = store.changeWithUndo(c => {
      let edits = c.edits
      for (const base of bases) {
        edits = edits.some(e => moved(e, base))
          ? edits.filter(e => !moved(e, base))
          : addEdit(edits, { id: nextEditId(), kind: 'move', type, base, from, to: '' })
      }
      c.edits = edits
    })
    picked.value = []
    toast(`Took ${bases.length} item${bases.length === 1 ? '' : 's'} off ${tierLabel(from)}`, { anchor: anchor(), undo })
  }

  function tierMoveEntries (bases: () => string[]) {
    return sharedTierMoveEntries(store.doc.value, selType.value, selTier.value, t => { moveBases(bases(), t) })
  }

  function bulkMoveMenu (e: MouseEvent) {
    const list = [...picked.value]
    openMenu(e, tierMoveEntries(() => list))
  }

  // ---- one item ----

  function moveEditHere (b: string) {
    return config().edits.find(e => e.kind === 'move' && e.type === selType.value && e.base === b && e.to === selTier.value)
  }
  const movedHere = (b: string) => Boolean(moveEditHere(b))

  function takeOff (b: string) {
    const type = selType.value
    const from = selTier.value
    if (!type || !from) return
    const moved = moveEditHere(b)
    const undo = moved ? store.removeEdit(moved.id) : store.editWithUndo({ kind: 'move', type, base: b, from, to: '' })
    picked.value = picked.value.filter(x => x !== b)
    toast(moved ? `${b} is back where it was` : `Took ${b} off ${tierLabel(from)}`, { anchor: anchor(), undo })
  }

  function addItem (r: AddResult) {
    const type = selType.value
    const to = selTier.value
    if (!type || !to) return
    const from = r.sameGroup ? r.block?.tier ?? '' : ''
    const undo = store.editWithUndo({ kind: 'move', type, base: r.base, from, to })
    const note = r.caughtBy ? `. ${ruleLabel(r.caughtBy.type, r.caughtBy.tier)} comes first, so it still decides how it looks` : ''
    toast(`${r.sameGroup ? 'Moved' : 'Added'} ${r.base} to ${tierLabel(to)}${note}`, { anchor: anchor(), undo })
  }

  // A whole family from the add box, one undo for all of them.
  function addItems (label: string, rs: AddResult[]) {
    const type = selType.value
    const to = selTier.value
    if (!type || !to || !rs.length) return
    const undo = store.editsWithUndo(rs.map(r => ({ kind: 'move' as const, type, base: r.base, from: r.sameGroup ? r.block?.tier ?? '' : '', to })))
    const caught = rs.filter(r => r.caughtBy).length
    const note = caught ? `. ${caught} of them sit in an earlier rule, which still decides how they look` : ''
    toast(`Added ${rs.length} ${label} to ${tierLabel(to)}${note}`, { anchor: anchor(), undo })
  }

  // Every tier drawn in its own look, so you see the result before you pick.
  function baseMenu (ev: MouseEvent, b: string) {
    const moved = moveEditHere(b)
    openMenu(ev, [
      ...tierMoveEntries(() => picked.value.includes(b) ? [...picked.value] : [b]),
      { separator: true as const },
      picked.value.includes(b) && picked.value.length > 1
        ? { label: `Take ${picked.value.length} off this tier`, icon: 'fas fa-times', action: bulkTakeOff }
        : { label: moved ? 'Back to where it was' : 'Take it off this tier', icon: 'fas fa-times', action: () => { takeOff(b) } }
    ])
  }

  // ---- dragging onto a tier ----

  function onDragStart (b: string, e: DragEvent) {
    if (!picked.value.includes(b)) picked.value = [b]
    e.dataTransfer?.setData(DRAG_TYPE, JSON.stringify(picked.value))
    e.dataTransfer?.setData('text/plain', picked.value.join(', '))
    if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move'
  }

  function canDrop (t: TierNode): boolean {
    return t.tier !== selTier.value && targets.value.includes(t.tier)
  }

  function onDragOver (t: TierNode, e: DragEvent) {
    if (!e.dataTransfer?.types.includes(DRAG_TYPE) || !canDrop(t)) return
    e.preventDefault()
    e.dataTransfer.dropEffect = 'move'
    dragOver.value = t.tier
  }

  function onDrop (t: TierNode, e: DragEvent) {
    dragOver.value = null
    const raw = e.dataTransfer?.getData(DRAG_TYPE)
    if (!raw || !canDrop(t)) return
    e.preventDefault()
    try { moveBases(JSON.parse(raw) as string[], t.tier) } catch {}
  }

  return { priceOf, tierItems, targets, pickBase, classBases, toggleClassBase, ownVisibility, bulkOwnRules, bulkHide, bulkTakeOff, bulkMoveMenu, movedHere, takeOff, addItem, addItems, baseMenu, dragOver, onDragStart, onDragOver, onDrop }
}
