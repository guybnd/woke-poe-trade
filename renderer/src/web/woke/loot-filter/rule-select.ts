// What's picked on the filter editor's Rules tab: a rule group, a tier in it,
// and items in that tier. The editor owns it, not the tab: jumps (Alt+F, the
// search box, Back) set it before the tab has loaded, and it's still there
// after a visit to another tab.
import { computed, ref, shallowRef, watch } from 'vue'
import { CLUSTER_PRICE_TYPE } from './cluster-prices'
import { OWN_RULE_TYPE } from './edits'
import { buildTree } from './groups'
import type { GroupNode, TierNode } from './groups'
import { buildLadder } from './ladder'
import type { Ladder } from './ladder'
import { RULE_TYPE } from './rules'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'

export const CLUSTER_GROUP = 'jewels->cluster'
const EMPTY_LADDER: Ladder = { axis: null, rows: [], marks: [], specials: [], cut: null }

// What the Rules tab's parts work on.
export interface RulesCtx {
  store: LootFilterStore
  config: () => LootFilterWidget
  sel: RuleSelect
  // Where notes show.
  anchor: () => HTMLElement | null | undefined
}

export type RuleSelect = ReturnType<typeof useRuleSelect>

export function useRuleSelect (doc: () => LootFilterStore['doc']['value']) {
  const selType = ref<string | null>(null)
  const selTier = ref<string | null>(null)
  // Bases picked in the selected tier (shift-click adds), to move or drag.
  const picked = ref<string[]>([])
  const lastPicked = ref<string | null>(null)
  // The look controls change the picked items, not the tier.
  const bulkLook = ref(false)
  watch(picked, (list) => { if (!list.length) bulkLook.value = false })
  // Clicking a band or mark edits all its tiers, unless asked for just one.
  // The tier picked out of its band to change alone; any other pick ends it.
  const soloTier = ref<string | null>(null)
  // The own rule open in the rule builder.
  const editingRuleId = ref<number | null>(null)
  // The tier a jump landed on, till the tab has scrolled to its row.
  const reveal = shallowRef<string | null>(null)

  const tree = computed(() => {
    const d = doc()
    return d ? buildTree(d) : []
  })
  // Your made rules have their own row above the list.
  // The cluster price rules live on the Cluster page (ClusterPriceBand), not as a group of their own.
  const hasClusterPage = computed(() => tree.value.some(x => x.groups.some(g => g.type === CLUSTER_GROUP)))
  const navTree = computed(() => tree.value.map(x => ({ ...x, groups: x.groups.filter(g => g.type !== RULE_TYPE && !(g.type === CLUSTER_PRICE_TYPE && hasClusterPage.value)) })).filter(x => x.groups.length))
  const allGroups = computed(() => tree.value.flatMap(s => s.groups))
  const group = computed<GroupNode | null>(() => allGroups.value.find(g => g.type === selType.value) ?? null)
  const tier = computed<TierNode | null>(() => group.value?.tiers.find(t => t.tier === selTier.value) ?? null)
  const isOwnGroup = computed(() => selType.value === OWN_RULE_TYPE)
  const lad = computed<Ladder>(() => group.value ? buildLadder(group.value.tiers) : EMPTY_LADDER)
  const band = computed<TierNode[] | null>(() => {
    if (!selTier.value || soloTier.value === selTier.value || isOwnGroup.value) return null
    const has = (ts: TierNode[]) => ts.length > 1 && ts.some(t => t.tier === selTier.value)
    return lad.value.rows.find(r => has(r.tiers))?.tiers ?? lad.value.marks.find(m => has(m.tiers))?.tiers ?? null
  })
  const bandIsMark = computed(() => Boolean(band.value && lad.value.marks.some(m => m.tiers === band.value)))

  // An undo can take a picked item off the tier.
  const tierBases = computed(() => tier.value?.bases ?? [])
  watch(tierBases, (list) => {
    if (picked.value.some(b => !list.includes(b))) picked.value = picked.value.filter(b => list.includes(b))
  })

  function pick (type: string | null, t: string | null, bases: string[] = []) {
    selType.value = type
    selTier.value = t
    picked.value = bases
  }

  function pickRow (tiers: TierNode[]) {
    pick(selType.value, tiers[0].tier)
    soloTier.value = null
  }

  // One tier of a band, edited alone.
  function pickSolo (t: TierNode) {
    pick(selType.value, t.tier)
    soloTier.value = t.tier
  }

  function selectGroup (type: string) {
    selType.value = type
    // The top of the ladder, not a mark that happens to come first in the file.
    pick(type, lad.value.rows[0]?.tiers[0]?.tier ?? group.value?.tiers[0]?.tier ?? null)
  }

  // Alt+F, search and jumps land on the row itself, even far down a long
  // group: the tab scrolls to it, once it's there.
  function goToTier (type: string, t: string, base?: string) {
    pick(type, t, base ? [base] : [])
    reveal.value = t
  }

  // Default selection once the filter loads.
  watch(tree, () => {
    if (!selType.value || (!group.value && selType.value !== RULE_TYPE)) {
      const first = allGroups.value.find(g => g.type === 'currency') ?? allGroups.value[0]
      if (first) selectGroup(first.type)
    }
  })

  return { selType, selTier, picked, lastPicked, bulkLook, soloTier, editingRuleId, reveal, hasClusterPage, navTree, allGroups, group, tier, isOwnGroup, lad, band, bandIsMark, pick, pickRow, pickSolo, selectGroup, goToTier }
}
