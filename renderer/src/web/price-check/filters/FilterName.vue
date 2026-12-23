<template>
  <!-- woke: two lines (WOKEPOET-933 pick A, then the compact pick A of Dec 12): the name, then the search's
       switches and quiet facts about the item. Its numbers stack at the right, beside both. -->
  <div class="filter-name" :class="{ 'w-poe-head': poe }">
    <div class="filter-name-line1">
      <div class="filter-name-title" data-no-item-tip="the price check's own item, which the player is already hovering in game">
        <!-- woke: with a Generic/Base choice, clicking the name switches it: the category, or this base type. -->
        <!-- woke: a cluster jewel's title picks another size and type (WOKEPOET-366). -->
        <cluster-type-pick v-if="clusterSize && stats" :item="item" :filters="filters" :stats="stats" :own-size="clusterSize" />
        <button v-else-if="filters.searchRelaxed" type="button" class="filter-name-label filter-name-cycle" data-scope-cycle
          :data-rarity="titleRarity" :title="scopeTitle" :data-goto-spot="filters.searchRelaxed.magicGroup ? 'magic-base' : undefined"
          @click="swapScope" @contextmenu="magicMenu">{{ label }}<i class="fas fa-right-left filter-name-swap" aria-hidden="true" /></button>
        <span v-else class="filter-name-label" :data-rarity="titleRarity" :title="baseName ? `${label}\n${baseName}` : label">{{ label }}</span>
        <!-- woke: this magic item started on its base type by the remembered choice (price-insight/magic-base.ts). -->
        <button v-if="magicPinned" type="button" class="filter-name-pin" data-magic-base-pin
          :title="magicPinTitle" :aria-label="magicPinTitle" @click="magicMenu"><i class="fas fa-thumbtack" aria-hidden="true" /></button>
        <span v-if="baseName" class="filter-name-base" :title="baseName">{{ baseName }}</span>
      </div>
      <!-- woke: one tile per socket colour, each "at least this many" (Guy's pick B), beside the Links box;
           on the name's line, so the switches under it keep their words (Guy, 23 Dec). -->
      <div v-if="filters.socketColours" class="filter-name-colours">
        <span v-for="c of SOCKET_COLOURS" :key="c" class="filter-name-scol" :class="c" :data-socket-colour="c">
          <filter-btn-numeric :chip="poe" :limit="NUMERIC_LIMITS.sockets"
            :filter="filters.socketColours[c]" :name="c.toUpperCase()" />
        </span>
      </div>
      <!-- woke (Guy, 23 Dec): In your build ends the name's line, stacked over the facts that end line 2. -->
      <div class="filter-name-build"><slot name="build" /></div>
      <!-- woke (Guy, 22 Dec): poe.ninja's mark sits in the window's title bar, out of the header. -->
      <Teleport defer to="#price-window [data-pc-title-ninja]">
        <span class="filter-name-ninja"><slot name="ninja" /></span>
      </Teleport>
    </div>
    <div class="filter-name-line2">
      <div class="filter-name-chips">
        <!-- The title's scope switch, moved here while the title picks the type. -->
        <button v-if="clusterSize && stats && filters.searchRelaxed" type="button" data-cluster-scope
          class="filter-name-corrupted" :class="{ on: filters.searchRelaxed.disabled }"
          :title="filters.searchRelaxed.disabled ? 'Searching this size only. Click to search every size.' : 'Searching every size. Click to search this size only.'"
          @click="setScope(filters.searchRelaxed.disabled ? 'generic' : 'base')">{{ filters.searchRelaxed.disabled ? 'This size' : 'Any size' }}</button>
        <!-- woke: a caption over the corrupted and rarity chips says what their "Not" and "Any" are about (Guy's pick B, 16 Dec). -->
        <button v-if="filters.corrupted" type="button" data-corrupted-chip data-caption="Corrupted"
          class="filter-name-corrupted" :class="{ on: filters.corrupted.search !== 'any' }" :data-search="filters.corrupted.search"
          :title="filters.corrupted.twice
            ? 'This item is twice corrupted. Corrupted filter: click to change: Any, Twice Corrupted (corrupted only, once or twice), Not (uncorrupted only).'
            : 'Corrupted filter. Click to change: Any, Corr (corrupted only), Not (uncorrupted only).'"
          @click="cycleCorrupted">
          <!-- The Vaal Orb says what the chip is about. Every label stays in the grid cell,
               so the chip keeps its width and stays under the mouse. -->
          <w-icon item="Vaal Orb" size="sm" title="" />
          <span class="filter-name-corrupted-labels">
            <span v-for="state of corruptedStates" :key="state.search"
              :class="{ shown: state.search === filters.corrupted.search }">{{ (state.search === 'corrupted' && filters.corrupted.twice) ? t('item.twice_corrupted') : state.label }}</span>
          </span>
        </button>
        <filter-btn-logical v-if="searchSub"
          :filter="searchSub" :text="searchSub.name ?? searchSub.baseType!" />
        <!-- woke: a Valdo map's reward is on the Valdo strip (ValdoStrip.vue), not here too (Guy: "why twice?"). -->
        <template v-if="filters.influences">
          <span v-for="influence of filters.influences" :key="influence.value" class="filter-name-influence" :title="influence.value">
            <filter-btn-logical :filter="influence" :text="influence.value" :aria-label="influence.value" :img="`/images/influence-${influence.value}.png`" />
          </span>
        </template>
        <!-- woke: gear steps its rarity: Any, Normal (white bases), Magic (bases to craft or recombine), Rare. -->
        <rarity-chip v-if="filters.rarity && rarityChip" :rarity="filters.rarity" :filters="filters" :item="item" :stats="stats" />
        <filter-btn-logical v-else-if="filters.rarity?.value === 'magic'"
          :filter="filters.rarity" text="Magic" />
        <filter-btn-logical v-if="filters.sanctified" data-sanctified-chip
          title="Sanctified: on, only sanctified items. Off, any."
          :filter="filters.sanctified" text="Sanctified" />
        <filter-btn-logical v-if="filters.unidentified"
          :filter="filters.unidentified" :text="t('item.unidentified')" @click="unidClicked" />
        <filter-btn-logical v-if="filters.veiled"
          :filter="filters.veiled" :text="t('item.veiled')" />
        <filter-btn-logical v-if="filters.foil"
          :filter="filters.foil" :text="t('item.foil_unique')" />
        <!-- Lit only on "Not mirrored": a plain "Mirrored" sends nothing (pathofexile-trade.ts). -->
        <filter-btn-logical v-if="filters.mirrored && !filters.mirrored.hidden" :active="filters.mirrored.disabled"
          :filter="filters.mirrored" :text="t(filters.mirrored.disabled ? 'item.not_mirrored' : 'item.mirrored')" />
        <filter-btn-logical v-if="filters.notCatalysed" data-not-catalysed
          title="Only items without catalyst quality."
          :filter="filters.notCatalysed" :text="t('item.not_catalysed')" />
        <filter-btn-logical v-if="filters.split && !filters.split.hidden" :active="filters.split.disabled"
          :filter="filters.split" :text="t(filters.split.disabled ? 'item.not_split' : 'item.split')" />
      </div>
      <!-- woke: quiet facts (loot filter mark, dust, premiums) ride the switches' row instead of a
           line of their own (Guy's compact pick A, Dec 12). -->
      <div class="filter-name-facts"><slot name="meta" /><slot /></div>
    </div>
    <!-- woke (Guy's pick C, 22 Dec): the numbers in one column of slim chips at the right,
         three of them as tall as the name and switch lines; a fourth starts a second column. -->
    <div class="filter-name-tiles">
      <!-- woke: right-click Links to show or hide the socket colour tiles. -->
      <span v-if="filters.linkedSockets" class="filter-name-links" data-links-tile data-goto-spot="links-box"
        :title="item.sockets?.colours ? (filters.socketColours ? 'Socket colour tiles: show or hide' : 'Socket colour tiles') : undefined"
        :data-tip-keys="item.sockets?.colours ? 'Right-click' : undefined"
        @contextmenu="toggleColourTiles">
        <!-- woke: three small socket dots say the colours are a right-click away (hidden-features audit F10). -->
        <span v-if="item.sockets?.colours && !filters.socketColours" class="filter-name-dots" aria-hidden="true"><i class="r" /><i class="g" /><i class="b" /></span>
        <filter-btn-numeric :chip="poe" :limit="NUMERIC_LIMITS.links"
          :filter="filters.linkedSockets" :name="t('item.linked_sockets')" />
      </span>
      <filter-btn-numeric :chip="poe" v-if="filters.mapTier" :limit="NUMERIC_LIMITS.mapTier"
        :filter="filters.mapTier" :name="poe2 ? 'Waystone Tier' : t('item.map_tier')" />
      <filter-btn-numeric :chip="poe" v-if="filters.areaLevel" :limit="NUMERIC_LIMITS.areaLevel"
        :filter="filters.areaLevel" :name="t('item.area_level')" />
      <filter-btn-numeric :chip="poe" v-if="filters.sentinelCharge"
        :filter="filters.sentinelCharge" :name="t('item.sentinel_charge')" />
      <!-- woke (PoE 2): augmentable sockets, on all gear, 0 and off when it has none (socket-box.ts). -->
      <span v-if="socketBox" data-socket-box data-goto-spot="socket-box"
        :title="socketBoxTitle"><filter-btn-numeric :chip="poe" :limit="NUMERIC_LIMITS.sockets"
        :filter="socketBox" name="Sockets" icon="Artificer's Orb" :icon-title="socketBoxTitle" /></span>
      <!-- woke (PoE 2): a tablet's uses left, on at its own number (uses-box.ts). -->
      <span v-if="usesBox" data-uses-box data-goto-spot="uses-box"
        title="Uses left: tablets with this many uses or more."><filter-btn-numeric :chip="poe" :limit="NUMERIC_LIMITS.uses"
        :filter="usesBox" name="Uses ≥" /></span>
      <!-- woke (Guy, Dec 22-23): one level chip. Its label switches on and off; with both sides, a small ⇄
           swaps item level (at least) and level requirement (at most). -->
      <span v-if="levelFilter" class="filter-name-level" data-level-chip :data-level-kind="levelKind" data-goto-spot="req-level"
        :title="levelTitle"><filter-btn-numeric :chip="poe" @swap="levelSwap"
        :swap-to="levelSwaps ? (levelKind === 'req' ? 'Swap to item level' : 'Swap to level requirement') : undefined"
        :limit="levelKind === 'req' ? NUMERIC_LIMITS.requiredLevel : NUMERIC_LIMITS.itemLevel"
        :filter="levelFilter" :name="levelKind === 'req' ? 'Req ≤' : (levelSwaps ? `${t('trade_result.item_level')} ≥` : t('trade_result.item_level'))" /></span>
      <filter-btn-numeric :chip="poe" v-if="filters.stackSize"
        :filter="filters.stackSize" :name="t('item.stock')" />
      <filter-btn-numeric :chip="poe" v-if="filters.whiteSockets" :limit="NUMERIC_LIMITS.sockets"
        :filter="filters.whiteSockets" :name="t('item.white_sockets')" />
      <filter-btn-numeric :chip="poe" v-if="filters.gemLevel" :limit="NUMERIC_LIMITS.gemLevel"
        :filter="filters.gemLevel" :name="t('item.gem_level')" />
      <filter-btn-numeric :chip="poe" v-if="filters.quality" :limit="NUMERIC_LIMITS.quality"
        :filter="filters.quality" :name="t('item.quality')" />
    </div>
    <!-- woke: a unique's versions need the window's whole width, so they sit under both lines and the numbers. -->
    <div class="filter-name-versions"><slot name="versions" /></div>
  </div>
</template>

<script lang="ts">
import { defineComponent, PropType, computed, inject, nextTick, ref, watch } from 'vue'
import { lazyPart } from '@/web/price-check/lazy-part'
import { useI18n } from '@/web/i18n'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import type { CorruptedSearch, ItemFilters } from './interfaces'
import { CATEGORY_TO_TRADE_ID } from '../trade/pathofexile-trade'
import { WIcon } from '@/web/woke/ui'
import FilterBtnNumeric from './FilterBtnNumeric.vue'
import { NUMERIC_LIMITS } from './numeric-limits'
import { socketColourFilters, hasRarityChip } from './create-item-filters'
import FilterBtnLogical from './FilterBtnLogical.vue'
import { poeOn } from '@/web/woke/price-insight/window-style'
import type { FilterNumeric, FilterOrGroup, StatFilter } from './interfaces'
import { clusterSizeOf } from '@/web/woke/cluster-type/apply'
import { magicBasePrefs, startsOnBase } from '@/web/woke/price-insight/magic-base'
import ClusterTypePick from '@/web/woke/cluster-type/ClusterTypePick.vue'
import { socketBoxFilter, socketBoxRow, socketMin } from './socket-box'
import { usesRow } from './uses-box'

const SOCKET_COLOURS = ['r', 'g', 'b'] as const

export default defineComponent({
  name: 'FilterName',
  components: {
    FilterBtnNumeric,
    FilterBtnLogical,
    WIcon,
    ClusterTypePick,
    // woke: loaded on demand, to keep startup JS in budget.
    RarityChip: lazyPart(() => import('./RarityChip.vue'))
  },
  props: {
    filters: {
      type: Object as PropType<ItemFilters>,
      required: true
    },
    item: {
      type: Object as PropType<ParsedItem>,
      required: true
    },
    // woke: the search's mod rows, for the cluster jewel type picker.
    stats: {
      type: Array as PropType<FilterOrGroup[]>,
      default: undefined
    }
  },
  setup (props) {
    const { t } = useI18n()

    const activeSearch = computed(() => {
      const { filters } = props
      return (filters.searchRelaxed && !filters.searchRelaxed.disabled)
        ? filters.searchRelaxed
        : filters.searchExact
    })

    // The title is what the search looks for, so clicking it to switch scope changes it.
    const label = computed(() => {
      const search = activeSearch.value

      if (search.name) {
        return search.name
      }
      if (search.baseType) {
        return search.baseType
      }
      if (search.category) {
        const tradeId = search.categoryTrade ?? CATEGORY_TO_TRADE_ID.get(search.category)!
        return t(`item_category.${tradeId.replace('.', '_')}`)
      }

      return '??? Report if you see this text'
    })

    const baseName = computed(() => {
      const { item, filters } = props
      // The game names the base "Vestigial Great Crown".
      if (item.uniqueBase) return item.isVestigial ? `Vestigial ${item.uniqueBase.name}` : item.uniqueBase.name
      if (filters.searchRelaxed) return ''
      return (item.info.name !== label.value) ? item.info.name : ''
    })

    function setScope (scope: string) {
      const { filters } = props
      if (filters.searchRelaxed) {
        filters.searchRelaxed.disabled = (scope === 'base')
      }
    }

    // woke: magic gear remembers its start per group (price-insight/magic-base.ts;
    // its saving and menu in magic-base-menu.ts, loaded on the first click).
    const magicGroup = computed(() => props.filters.searchRelaxed?.magicGroup)
    // The saved choice isn't reactive (the config is a shallow ref): a change bumps this.
    const prefsRev = ref(0)
    const magicPinned = computed(() => {
      const relaxed = props.filters.searchRelaxed
      return prefsRev.value >= 0 && Boolean(magicGroup.value && relaxed?.disabled && startsOnBase(magicGroup.value))
    })
    const magicPinTitle = computed(() => (prefsRev.value >= 0 && magicBasePrefs().mode === 'always')
      ? 'Magic items always use their base type.\nClick to change.'
      : 'Remembered: magic items like this use their base type.\nClick to change.')
    const scopeTitle = computed(() => {
      const relaxed = props.filters.searchRelaxed!
      const now = relaxed.disabled ? 'Searching this base type only.' : 'Searching any item of this category.'
      const click = `Click: search ${relaxed.disabled ? 'any item of this category' : 'this base type only'}`
      if (!magicGroup.value) return `${now}\n${click}.`
      return (prefsRev.value >= 0 && magicBasePrefs().mode === 'group')
        ? `${now}\n${click}, and remember it for magic items like this.\nRight-click: when magic items use the base type.`
        : `${now}\n${click} (this check only).\nRight-click: when magic items use the base type.`
    })
    const menuModule = () => import('@/web/woke/price-insight/magic-base-menu')
    function swapScope () {
      const relaxed = props.filters.searchRelaxed!
      const toBase = !relaxed.disabled
      setScope(toBase ? 'base' : 'generic')
      const group = magicGroup.value
      if (group && magicBasePrefs().mode === 'group') {
        menuModule().then(m => { m.setGroupOnBase(group, toBase); prefsRev.value++ }).catch(() => {})
      }
    }
    // Set this check to match a choice just made in the menu.
    function followPrefs () {
      const relaxed = props.filters.searchRelaxed
      if (relaxed && magicGroup.value) relaxed.disabled = startsOnBase(magicGroup.value)
      prefsRev.value++
    }
    function magicMenu (e: MouseEvent) {
      const group = magicGroup.value
      if (!group) return
      e.preventDefault()
      menuModule().then(m => m.openMagicBaseMenu(e, group, followPrefs)).catch(() => {})
    }

    // Short labels keep the chip small; its title says what they mean.
    const corruptedStates: Array<{ search: CorruptedSearch, label: string }> = [
      { search: 'any', label: 'Any' },
      { search: 'corrupted', label: 'Corr' },
      { search: 'not-corrupted', label: 'Not' }
    ]
    // Any linked item: right-click Links shows its colour tiles, off; again hides them unless one is on.
    // The level chip: item level or level requirement, one at a time.
    const levelPick = ref<'ilvl' | 'req'>('ilvl')
    const levelKind = computed<'ilvl' | 'req'>(() => {
      const { itemLevel, requiredLevel } = props.filters
      if (itemLevel && requiredLevel) {
        // A side that's on shows (Base item turns iLvl on); off, the side picked last.
        if (!itemLevel.disabled) return 'ilvl'
        if (!requiredLevel.disabled) return 'req'
        return levelPick.value
      }
      return requiredLevel ? 'req' : 'ilvl'
    })
    // The side that shows is the one kept when it's switched off, however it came on (Base item);
    // another item starts on item level.
    watch(levelKind, (kind) => { levelPick.value = kind }, { flush: 'sync' })
    watch(() => props.item, () => { levelPick.value = 'ilvl' }, { flush: 'sync' })
    const levelFilter = computed(() => levelKind.value === 'req' ? props.filters.requiredLevel : props.filters.itemLevel)
    const levelSwaps = computed(() => Boolean(props.filters.itemLevel && props.filters.requiredLevel))
    const levelTitle = computed(() => {
      return levelKind.value === 'req'
        ? 'Level requirement: items that need this level or lower.'
        : 'Item level: items of this level or higher.'
    })
    // ⇄: the other side, on if this one was. The label only switches on and off (Guy, 23 Dec).
    function levelSwap (wasDisabled: boolean) {
      const { itemLevel, requiredLevel } = props.filters
      if (!itemLevel || !requiredLevel) return
      const [from, to] = levelKind.value === 'ilvl' ? [itemLevel, requiredLevel] : [requiredLevel, itemLevel]
      levelPick.value = levelKind.value === 'ilvl' ? 'req' : 'ilvl'
      to.disabled = wasDisabled
      from.disabled = true
    }

    function toggleColourTiles (e: MouseEvent) {
      // Anywhere on the tile, the number too: copy / paste of a link count isn't worth a dead spot.
      e.preventDefault()
      e.stopPropagation()
      const { filters, item } = props
      if (!filters.socketColours) {
        if (item.sockets?.colours) filters.socketColours = socketColourFilters(item.sockets.colours, false)
      } else if (Object.values(filters.socketColours).every(tile => tile.disabled)) {
        delete filters.socketColours
      }
    }

    function cycleCorrupted () {
      const filter = props.filters.corrupted!
      const at = corruptedStates.findIndex(state => state.search === filter.search)
      filter.search = corruptedStates[(at + 1) % corruptedStates.length].search
    }

    // A non-unique cluster jewel's size: its title becomes the size and type picker.
    const clusterSize = computed(() => {
      const { item } = props
      if (item.category !== ItemCategory.ClusterJewel || item.rarity === ItemRarity.Unique) return null
      return clusterSizeOf(item.info.refName)
    })

    const rarityChip = computed(() => hasRarityChip(props.item))
    // The title takes the colour of the rarity the chip searches (Guy, 21 Dec): Normal white, Magic blue.
    const titleRarity = computed(() => {
      const r = props.filters.rarity
      if (!rarityChip.value || !r || r.disabled) return props.item.rarity
      return ({ normal: ItemRarity.Normal, magic: ItemRarity.Magic, rare: ItemRarity.Rare } as Record<string, ItemRarity>)[r.value] ?? props.item.rarity
    })

    // PoE 2's Sockets box. Its filter object is kept while the box itself
    // edits the row (so typing isn't reset), and made anew when the row
    // changes from elsewhere (another item, a premium read), so the box shows it.
    function rowBox (find: () => StatFilter | undefined) {
      let boxCache: { row: StatFilter, box: FilterNumeric, min: number, disabled: boolean } | null = null
      // The box's own edits: remembered, so the box isn't made anew mid-typing.
      // Corrupted is never changed here: exceptional bases hold more sockets
      // uncorrupted (Guy, 22 Dec).
      const changed = () => {
        const row = find()
        if (row && boxCache?.row === row) { boxCache.min = socketMin(row); boxCache.disabled = row.disabled }
      }
      return computed(() => {
        const row = find()
        if (!row) return null
        const min = socketMin(row)
        const disabled = row.disabled
        if (boxCache && boxCache.row === row && boxCache.min === min && boxCache.disabled === disabled) return boxCache.box
        const made = { row, box: socketBoxFilter(row, changed), min, disabled }
        boxCache = made
        return made.box
      })
    }
    const socketBox = rowBox(() => socketBoxRow(props.stats))
    // A PoE 2 tablet's Uses box, the same way.
    const usesBox = rowBox(() => usesRow(props.stats))
    const socketBoxTitle = 'Augmentable sockets, for runes and soul cores.\nClick to turn on or off. Scroll or type to change it.'

    // woke: the Unidentified chip's click, once the chip has toggled: a rolled
    // unique priced by name swaps copies (CheckedItem.vue).
    const unidSwap = inject<(() => void) | null>('price-check-unid-clicked', null)
    const unidClicked = () => { if (unidSwap) nextTick(unidSwap) }

    return {
      unidClicked,
      socketBox,
      usesBox,
      socketBoxTitle,
      // PoE 2's maps are waystones: its tier box says so (English only, as PoE 2's data).
      poe2: isPoe2Data(),
      t,
      poe: poeOn,
      rarityChip,
      titleRarity,
      SOCKET_COLOURS,
      toggleColourTiles,
      levelKind,
      levelFilter,
      levelSwaps,
      levelTitle,
      levelSwap,
      clusterSize,
      NUMERIC_LIMITS,
      label,
      baseName,
      setScope,
      swapScope,
      scopeTitle,
      magicPinned,
      magicPinTitle,
      magicMenu,
      corruptedStates,
      cycleCorrupted,
      searchSub: computed(() => activeSearch.value.sub)
    }
  }
})
</script>

<style lang="postcss">
.filter-name {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 6px 10px;
  margin-bottom: 0.5rem;
}
/* The title bar's own edge is space enough above the name. */
#price-window .w-pc-verdict-slot:empty + .filter-name { margin-top: -6px; }
.filter-name > * { grid-column: 1 / -1; }
.filter-name > .filter-name-line1 { grid-column: 1; grid-row: 1; }
.filter-name > .filter-name-line2 { grid-column: 1; grid-row: 2; }
/* Line 1: the name. */
.filter-name-line1 {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}
.filter-name-ninja { display: flex; align-items: center; gap: 4px; margin-left: auto; flex: none; }
.filter-name-ninja:not(:has(> :not(span:empty))) { display: none; }
/* Line 2: the search's switches, then the facts. */
.filter-name-line2 {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 8px;
  min-width: 0;
}
/* In your build: at the right end of the name's line. Short of room its words shorten first
   (they are on its hover), then the name. */
.filter-name-build { display: flex; align-items: center; gap: 4px; margin-left: auto; min-width: 0; flex: 0 1000 auto; }
.filter-name-build:has(> [data-swap-chip]) { min-width: calc(24px * var(--w-text-scale, 1)); }
.filter-name-build:has(> [data-build-fit]) { min-width: calc(28px * var(--w-text-scale, 1)); }
.filter-name-build:has(> [data-build-fit] ~ [data-swap-chip]) { min-width: calc(56px * var(--w-text-scale, 1)); }
.filter-name-build:not(:has(> *)) { display: none; }
.filter-name > .filter-name-line1 > .filter-name-build > * { margin-left: 0; flex: none; }
.filter-name > .filter-name-line1 > .filter-name-build > [data-build-fit] { flex: 0 1 auto; min-width: calc(28px * var(--w-text-scale, 1)); overflow: hidden; }
.filter-name-build [data-build-fit-word] { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.filter-name-line2:not(:has(> :not(:empty))) { display: none; }
/* Facts about the item (Filter, dust), small and quiet, at the right end of the switches'
   line, against the number boxes (Guy, 23 Dec); gone when there are none. */
.filter-name-facts {
  display: flex;
  flex: 0 1 auto;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 4px;
  margin-left: auto;
  min-width: 0;
}
.filter-name-facts:empty { display: none; }
/* Evenly spaced: the chips' own left margins are for the lines they used to follow text on. */
.filter-name > .filter-name-line2 > .filter-name-facts > * { margin-left: 0; }
.filter-name-versions { min-width: 0; }
.filter-name-versions:not(:has(> *)) { display: none; }
/* Short of room, the influences give up their words and keep their icons, so the switches stay on
   one line: a label with no room wraps under the icon, out of the chip's one line. */
.filter-name-chips:has(> .filter-name-influence):not(:has(> :nth-child(4))) { flex-wrap: nowrap; min-width: 0; }
.filter-name-chips:has(> .filter-name-influence) > * { flex: none; }
.filter-name-chips > .filter-name-influence { display: flex; flex: 0 1 auto; min-width: calc(30px * var(--w-text-scale, 1)); }
.filter-name-influence > button {
  width: 100%;
  height: calc(24px * var(--w-text-scale, 1));
  flex-wrap: wrap;
  align-content: flex-start;
  justify-content: center;
  overflow: hidden;
}
.filter-name-influence > button > * { height: calc(22px * var(--w-text-scale, 1)); object-fit: contain; line-height: calc(22px * var(--w-text-scale, 1)); }
/* Two influences never fit with their words: icons only, no wider than they need. */
.filter-name-chips > .filter-name-influence:has(~ .filter-name-influence),
.filter-name-influence ~ .filter-name-influence { flex: none; }
.filter-name-influence:has(~ .filter-name-influence) > button > span,
.filter-name-influence ~ .filter-name-influence > button > span { display: none; }
/* Three small tiles joined in a strip, right against the Links box. */
.filter-name-colours { display: flex; flex: none; margin-left: auto; }
.filter-name-colours > .filter-name-scol + .filter-name-scol { margin-left: -1px; }
.filter-name-colours + .filter-name-build { margin-left: 0; }
/* The name needs the room: no base, and the numbers do without their arrows (wheel, drag and typing still work). */
.filter-name-line1:has(> .filter-name-colours) { gap: 6px; }
.filter-name-line1:has(> .filter-name-colours) :is(.filter-name-base, [data-build-fit-word]) { display: none; }
#price-window .filter-name-line1:has(> .filter-name-colours) ~ .filter-name-tiles .w-poe-arr,
#price-window .filter-name-line1 > .filter-name-colours .w-poe-arr { display: none; }
#price-window .filter-name-line1 > .filter-name-colours [data-own-wheel] { padding: 0 4px; gap: 2px; border-radius: 0; }
#price-window .filter-name-line1 > .filter-name-colours input[type="number"] { min-width: 0; width: 1.2ch !important; padding: 0; }
.filter-name-title {
  display: flex;
  flex: 0 1 auto;
  max-width: 100%;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
  white-space: nowrap;
}
.filter-name-label {
  overflow: hidden;
  text-overflow: ellipsis;
  font-size: calc(18px * var(--w-text-scale, 1));
  line-height: calc(24px * var(--w-text-scale, 1));
}
.filter-name-cycle { cursor: pointer; text-align: left; min-width: 0; }
.filter-name-cycle:hover { text-decoration: underline dotted; text-underline-offset: 4px; }
/* The swap mark says the name is a switch; it lights with the name on hover. */
.filter-name-swap {
  margin-left: 6px;
  font-size: calc(10px * var(--w-text-scale, 1));
  vertical-align: middle;
  color: var(--w-faint);
}
.filter-name-cycle:hover .filter-name-swap { color: var(--w-dim); }
/* The remembered start's pin: small, beside the name. */
.filter-name-pin {
  flex: none;
  align-self: center;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: calc(22px * var(--w-text-scale, 1));
  height: calc(22px * var(--w-text-scale, 1));
  border: 1px solid var(--w-line-soft);
  border-radius: var(--w-radius-sm);
  color: var(--w-accent);
  font-size: calc(10px * var(--w-text-scale, 1));
  cursor: pointer;
}
.filter-name-pin:hover { color: var(--w-fg); }
/* Short of room, the base gives way before the name, whole: it wraps to a second line that
   isn't drawn (it is on the name's hover). Shrinking both cut the name for a stub of the base. */
.filter-name-title:has(> .filter-name-base) {
  flex-wrap: wrap;
  align-content: flex-start;
  max-height: calc(24px * var(--w-text-scale, 1));
  overflow: hidden;
}
.filter-name-title:has(> .filter-name-base) > .filter-name-label { max-width: 100%; }
.filter-name-base {
  flex: 0 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  font-size: calc(12px * var(--w-text-scale, 1));
  color: var(--w-dim);
}
/* Wraps inside when the row is short of room; the facts follow it. */
.filter-name-chips {
  display: flex;
  flex: 0 1 auto;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}
.filter-name-chips:empty { display: none; }
/* The caption over a chip (data-caption): small, quiet, centred above it (Guy's pick D+A, 16 Dec).
   It sits in the chip's own grid, in a row with no height drawn above the border, so the chip
   is at least as wide as its caption: "Corrupted" over a short "Not" ran into "Rarity". */
/* The room goes on the whole line, so the number tiles stay level with the chips. */
.filter-name-line2:has(> .filter-name-chips > [data-caption]) { padding-top: calc(11px * var(--w-text-scale, 1)); }
.filter-name-chips:has(> [data-caption]) { row-gap: calc(15px * var(--w-text-scale, 1)); }
.filter-name-chips > [data-caption] {
  display: inline-grid;
  /* The orb and the label keep to the middle when the caption is the wider. */
  grid-template-columns: 1fr auto auto 1fr;
  grid-template-rows: 0 auto;
  align-items: center;
  column-gap: 0;
  row-gap: 0;
}
.filter-name-chips > [data-caption] > :first-child { grid-area: 2 / 2; }
.filter-name-chips > [data-caption] > :nth-child(2) { grid-area: 2 / 3; margin-left: 5px; }
.filter-name-chips > [data-caption]::before {
  content: attr(data-caption);
  grid-area: 1 / 1 / 2 / -1;
  align-self: start;
  justify-self: center;
  height: 0;
  /* It may use the chip's padding, and sits over the border with a 2px gap. */
  margin: 0 -7px;
  transform: translateY(calc(-1em - 3px));
  font-size: calc(10px * var(--w-text-scale, 1));
  line-height: 1;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: var(--w-faint);
  white-space: nowrap;
  pointer-events: none;
}
.filter-name-corrupted {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-height: calc(24px * var(--w-text-scale, 1));
  padding: 0 8px;
  border: 1px solid var(--w-line-soft);
  border-radius: var(--w-radius-sm);
  color: var(--w-dim);
  font-size: calc(13px * var(--w-text-scale, 1));
  white-space: nowrap;
}
/* The chip's own title shows over the orb too. */
.filter-name-corrupted img { pointer-events: none; }
.filter-name-corrupted-labels { display: inline-grid; justify-items: center; }
.filter-name-corrupted-labels > span { grid-area: 1 / 1; visibility: hidden; }
.filter-name-corrupted-labels > span.shown { visibility: visible; }
.filter-name-corrupted:hover { color: var(--w-fg); }
/* A chip that narrows the search is lit, one that doesn't is dim (Guy, 14 Dec):
   Corr is red, every other narrowing chip lit like a toggle. The game look is in ui/controls.css. */
.filter-name-chips > .filter-name-corrupted:not(.on) { color: var(--w-faint); }
.filter-name-chips > .filter-name-corrupted:not(.on):hover { color: var(--w-fg); }
.filter-name-corrupted.on {
  background: var(--w-accent-soft);
  border-color: var(--w-line-strong);
  color: var(--w-fg);
}
.filter-name-corrupted.on[data-search="corrupted"] {
  border-color: var(--w-down);
  color: var(--w-down);
}
.filter-name-links, .filter-name-scol { display: inline-flex; }
.filter-name-links { position: relative; }
.filter-name-dots { position: absolute; top: 50%; left: 6px; transform: translateY(-50%); display: flex; gap: 1px; pointer-events: none; }
#price-window .filter-name-tiles > .filter-name-links:has(> .filter-name-dots) > [data-own-wheel] { padding-left: 21px; }
.filter-name-dots i { width: 3px; height: 3px; border-radius: 50%; }
.filter-name-dots .r { background: #e0645c; }
.filter-name-dots .g { background: #7fc94f; }
.filter-name-dots .b { background: #6f9cf0; }
/* The colour tiles' letters in their socket colour. */
.filter-name-scol.r :is(.w-poe-nlab, [class*="label"]) { color: #e0645c; }
.filter-name-scol.g :is(.w-poe-nlab, [class*="label"]) { color: #7fc94f; }
.filter-name-scol.b :is(.w-poe-nlab, [class*="label"]) { color: #6f9cf0; }
#price-window.w-poe .filter-name-scol.r .w-poe-nlab { color: #e0645c; }
#price-window.w-poe .filter-name-scol.g .w-poe-nlab { color: #7fc94f; }
#price-window.w-poe .filter-name-scol.b .w-poe-nlab { color: #6f9cf0; }
.filter-name-tiles {
  grid-column: 2;
  grid-row: 1 / span 2;
  display: grid;
  grid-auto-flow: column;
  grid-template-rows: auto auto;
  /* One or two keep the switches' size: the first level with the name, the second with the switches (Guy, 23 Dec). */
  align-content: space-between;
  gap: 2px 4px;
  min-width: 0;
}
.filter-name-tiles:not(:has(> :nth-child(2))) { grid-template-rows: auto; align-content: end; }
.filter-name-tiles > span { display: flex; }
.filter-name-tiles :is([data-numeric-chip], [data-own-wheel]) { flex: 1 1 auto; justify-content: space-between; }
/* No switches or facts: the numbers sit beside the name alone. */
.filter-name:not(:has(> .filter-name-line2 > :not(:empty))) > .filter-name-tiles { grid-row: 1; align-content: center; }
.filter-name:not(:has(> .filter-name-line2 > :not(:empty))) > .filter-name-tiles:not(:has(> :nth-child(3))) { grid-template-rows: auto; }
/* Three fill the height of the two lines; a fourth starts a second column. Slim, so they fit
   (FilterBtnNumeric's own chip is 24px). Both classes are named so these beat poe-mode.css's
   chip, which loads later. */
.filter-name-tiles:has(> :nth-child(3)) { grid-template-rows: repeat(3, 1fr); align-content: stretch; align-items: stretch; }
#price-window .filter-name > .filter-name-tiles:has(> :nth-child(3)) :is([data-numeric-chip], [data-own-wheel]) {
  height: auto;
  min-height: calc(17px * var(--w-text-scale, 1));
  font-size: calc(12px * var(--w-text-scale, 1));
}
#price-window .filter-name > .filter-name-tiles:has(> :nth-child(3)) [data-own-wheel] > * { font-size: inherit; line-height: calc(15px * var(--w-text-scale, 1)); }
#price-window .filter-name > .filter-name-tiles:has(> :nth-child(3)) input[type="number"],
#price-window .filter-name > .filter-name-tiles:has(> :nth-child(3)) .w-poe-arr {
  height: calc(15px * var(--w-text-scale, 1));
  font-size: calc(12px * var(--w-text-scale, 1));
  line-height: 1;
}
/* The level chip's ⇄: quiet until pointed at, like the one on the name. */
#price-window .filter-name-level .w-num-swap {
  flex: none;
  padding: 0 3px;
  color: var(--w-faint);
}
/* On the icon: three boxes set the size of everything in them. */
#price-window .filter-name-level .w-num-swap i { font-size: calc(9px * var(--w-text-scale, 1)); }
#price-window .filter-name-level .w-num-swap:hover { color: var(--w-gold-hi); }
/* poe.ninja's mark in the title bar: the bar's button padding would squash it. */
#price-window [data-pc-title-ninja] button {
  width: calc(20px * var(--w-text-scale, 1));
  height: calc(20px * var(--w-text-scale, 1));
  padding: 0;
}
#price-window [data-pc-title-ninja] button:hover { background: var(--w-panel-3); }
.filter-name-tiles .w-num-sign { font-family: Inter, system-ui, sans-serif; letter-spacing: 0; }
.filter-name-tiles:empty { display: none; }

/* woke: the title is the top of the window, in the game's rarity colours. */
:root:not([data-woke-theme="classic"]) .filter-name-label { color: var(--w-fg); }
:root:not([data-woke-theme="classic"]) .filter-name-label[data-rarity="Normal"] { color: var(--w-r-normal); }
:root:not([data-woke-theme="classic"]) .filter-name-label[data-rarity="Magic"] { color: var(--w-r-magic); }
:root:not([data-woke-theme="classic"]) .filter-name-label[data-rarity="Rare"] { color: var(--w-r-rare); }
:root:not([data-woke-theme="classic"]) .filter-name-label[data-rarity="Unique"] { color: #d98a4a; }
</style>
