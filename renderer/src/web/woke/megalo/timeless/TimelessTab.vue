<template>
  <div :class="$style.wrap" data-qa="timeless">
    <JewelLoad v-if="!ready" qa="timeless-data" :failed="failed ? 'Couldn\'t read the Timeless jewel data.' : null" :rows="8" @retry="load" />
    <template v-else>
      <div :class="$style.controls">
        <WDropChip v-item-tip="{ name: item }" :class="[$style.pick, $style.jewel]" :model-value="jewel" :options="jewelOptions" title="Timeless jewel" data-item-tip data-qa="timeless-jewel" :data-value="jewel" @update:model-value="pickJewel($event as JewelId)" />
        <WDropChip v-if="lords.length > 1" v-mod-tip="lordTip" :class="$style.pick" :model-value="conqueror" :options="lordOptions" title="Conqueror's keystone" data-qa="timeless-conqueror" :data-value="conqueror" @update:model-value="state.conqueror = $event" />
        <WDropChip :class="$style.pick" :model-value="String(socket)" :options="socketOptions" title="Jewel socket, named after what's in its ring" data-qa="timeless-socket" :data-value="socket" @update:model-value="state.socket = Number($event)" />
        <WSegmented v-if="ascendancy" :model-value="state.keepAsc ? 'keep' : 'any'" :options="KEEP" data-qa="timeless-keep" @update:model-value="state.keepAsc = $event === 'keep'" />
        <WSegmented v-else-if="!walks" :model-value="whole ? 'whole' : 'taken'" :options="scopeOptions" data-qa="timeless-scope" @update:model-value="state.whole = $event === 'whole'" />
      </div>

      <div :class="$style.cols">
        <!-- The ring, and what the seed under the mouse gives each passive -->
        <div :class="$style.side">
          <RingView :nodes="tree!" :socket="socket" :taken="lit" :centre="view" :reach="view.reach" :ring="ringed ? RING : null" :hits="circles" :label="`The passives around ${socketName(socket)}`" :tip-of="passiveTip" />
          <div :class="$style.key" class="w-scroll" :style="{ height: `${keyRows * 1.7}em` }" data-qa="timeless-key">
            <div v-if="!wants.length" :class="$style.dim">Pick the stats you want to see which seeds give them.</div>
            <div v-for="k in key" :key="k.id" :class="$style.keyRow" :style="{ '--c': k.colour }"><StatIcon v-if="k.art" :src="k.art" :colour="k.colour" /><PassiveIcon v-else-if="k.node" :node="k.node" :size="16" :class="$style.ringed" /><i v-else :class="$style.dot" /><span><b :class="$style.passive">{{ k.name }}</b> {{ k.text }}</span></div>
          </div>
        </div>

        <div :class="$style.main">
          <!-- Stats you want -->
          <div :class="$style.head">
            <span>Stats you want</span>
            <span :class="$style.headNote">worth</span>
          </div>
          <div v-for="(w, i) in wants" :key="w.key" :class="$style.want" :style="{ '--c': COLOURS[i] }" data-qa="timeless-want">
            <button type="button" :class="$style.box" role="checkbox" :aria-checked="w.must ? 'true' : 'false'" :aria-label="`Must have ${plain(w.key)}`"
              :title="w.must ? 'Every seed listed has it. Click to make it optional.' : 'Click so every seed listed has it'" data-qa="timeless-must" @click="change(i, { must: !w.must })">
              <i v-if="w.must" class="fas fa-lock" :class="$style.lock" aria-hidden="true" />
            </button>
            <StatIcon :src="statArt(w.key)" />
            <span v-mod-tip="statTip(w.key)" :class="$style.line">{{ plain(w.key) }}</span>
            <input :class="$style.num" type="number" min="0" step="5" :value="w.weight" :aria-label="`Worth of ${plain(w.key)}`" title="What one passive with this stat is worth. A lower roll counts for less." data-qa="timeless-weight"
              @keydown.stop @change="setWeight(i, $event)">
            <button type="button" :class="$style.drop" :aria-label="`Remove ${plain(w.key)}`" title="Remove" data-qa="timeless-remove" @click="state.wants = { ...state.wants, [jewel]: wants.filter((_, n) => n !== i) }"><i class="fas fa-times" aria-hidden="true" /></button>
          </div>
          <div v-if="wants.length < COLOURS.length" ref="addBox" :class="$style.add" @focusout="onAddLeave">
            <WSearchField v-model="query" things="stats" placeholder="Add a stat: double damage, life, strength…" data-qa="timeless-add" @focusin="adding = true" @click="adding = true" @keydown="onAddKey" />
            <div v-if="adding" tabindex="-1" :class="$style.options" class="w-scroll" data-qa="timeless-options">
              <button v-for="(o, n) in matches" :key="o.key" type="button" :class="$style.option" :data-first="n === 0 && query.trim() !== '' || undefined" data-qa="timeless-option" @click="add(o)">
                <StatIcon :src="artOf(o.icon)" /><span>{{ o.lines.join(', ') }}</span><span v-if="o.name" :class="$style.dim">{{ o.name }}</span>
              </button>
              <div v-if="!matches.length" :class="$style.dim">Nothing {{ item }} gives has those words.</div>
            </div>
          </div>

          <!-- Seeds -->
          <template v-if="wants.length">
            <div v-if="walks && !path" :class="$style.note" data-qa="timeless-empty">
              {{ item }} changes the passives between its socket and your class's start. {{ !taken.size ? 'Pick a build above to see them.' : taken.has(socket) ? 'The passives you take don\'t join this socket to it.' : 'Your build doesn\'t reach this socket: pick one marked taken.' }}
            </div>
            <div v-else-if="!scope.length" :class="$style.note" data-qa="timeless-empty">
              Your build takes no passives this jewel changes here.
              <WButton v-if="!walks" size="sm" @click="state.whole = true">{{ wholeLabel }}</WButton>
            </div>
            <WSkeleton v-else-if="!found" :rows="8" data-qa="timeless-busy" />
            <div v-else-if="!ranked.seeds.length" :class="$style.note" data-qa="timeless-empty">
              No seed gives {{ wants.some(w => w.must) ? 'every locked stat' : 'any of these' }} here.
            </div>
            <table v-else :class="[$style.table, { [$style.old]: busy }]" data-qa="timeless-seeds">
              <thead>
                <tr>
                  <th>Seed</th>
                  <th title="Each passive's worth, added up">Score</th>
                  <th v-for="(w, i) in wants" :key="w.key" :style="{ '--c': COLOURS[i] }" :title="plain(w.key)"><StatIcon :src="statArt(w.key)" :colour="COLOURS[i]" /> {{ short(w.key) }}</th>
                  <th v-if="ascendancy" title="The ascendancy notable the seed changes. Red: your build takes it.">Changes</th>
                  <th :class="$style.right">Price</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="s in rows" :key="s.seed" :class="{ [$style.on]: s.seed === current?.seed }" tabindex="0" data-qa="timeless-seed" @mouseenter="hovered = s.seed" @focus="hovered = s.seed">
                  <td :class="$style.seed">{{ s.seed }}</td>
                  <td :class="$style.n">{{ s.score }}</td>
                  <td v-for="(w, i) in wants" :key="w.key" :style="{ '--c': COLOURS[i] }"><SeedDots :count="count(s, i)" /></td>
                  <td v-if="ascendancy"><SeedPick :node="pickOf(s.seed)" :src="notableArt.get(pickOf(s.seed)?.id ?? 0)" :taken="taken" :tip="pickTip(s.seed)" /></td>
                  <td :class="$style.right">
                    <button type="button" :class="$style.price" :title="priceTitle(s.seed)" data-qa="timeless-price" @click="open([s.seed])">
                      <template v-if="priceOf(s.seed)?.state === 'listed'"><WPrice v-if="chaosOf(priceOf(s.seed) as Listed) != null" :chaos="chaosOf(priceOf(s.seed) as Listed)" :divine="divine" /><template v-else>{{ rawPrice(priceOf(s.seed) as Listed) }}</template></template>
                      <span v-else :class="$style.dim">{{ priceWord(priceOf(s.seed)) }}</span>
                    </button>
                  </td>
                </tr>
              </tbody>
              <tfoot v-if="worn && ranked.mine">
                <tr :class="[$style.mine, { [$style.on]: current?.seed === worn }]" tabindex="0" data-qa="timeless-mine" @mouseenter="hovered = worn" @focus="hovered = worn">
                  <td :class="$style.seed">{{ worn }}</td>
                  <td :class="$style.n">{{ ranked.mine!.seed.score }}</td>
                  <td v-for="(w, i) in wants" :key="w.key" :style="{ '--c': COLOURS[i] }"><SeedDots :count="count(ranked.mine!.seed, i)" /></td>
                  <td v-if="ascendancy"><SeedPick :node="pickOf(worn)" :src="notableArt.get(pickOf(worn)?.id ?? 0)" :taken="taken" :tip="pickTip(worn)" /></td>
                  <td :class="[$style.right, $style.dim]">yours</td>
                </tr>
              </tfoot>
            </table>
            <div v-if="walk?.tie" :class="$style.dim" data-qa="timeless-tie">Your build has two equally short ways from this socket to the start. The seeds count the one lit up beside the list; the game may use the other.</div>
            <div v-if="found && ranked.seeds.length" :class="$style.under">
              <span :class="$style.dim" data-qa="timeless-standing">{{ standing }}</span>
              <WButton v-if="ranked.seeds.length > rows.length" size="sm" variant="ghost" data-qa="timeless-more" @click="shownRows += ROWS">Show {{ Math.min(ROWS, ranked.seeds.length - rows.length) }} more</WButton>
            </div>
          </template>
        </div>
      </div>

      <JewelFoot qa="timeless" :tip="footTip" :max-div="state.maxDiv" :clearable="wants.length > 0" :can-search="toPrice.length > 0" :search-label="priceLabel" :search-tip="priceTip"
        :warn="priceError" :get-link="saveLink" :suggest-name="() => `${item}: ${wants.map(w => short(w.key)).join(', ')}`"
        @update:max-div="state.maxDiv = $event" @clear="state.wants = { ...state.wants, [jewel]: [] }" @search="price">
        <template #extra>
          <WButton size="sm" variant="ghost" icon="fas fa-up-right-from-square" :disabled="!rows.length" :title="`Open the trade site with the top ${batch.length} seeds`" aria-label="Open on the trade site" data-qa="timeless-trade" @click="open(batch)" />
        </template>
      </JewelFoot>
    </template>
  </div>
</template>

<script setup lang="ts">
// The Timeless jewel seed finder (Guy's picks, WOKEPOET-1138): pick a jewel, a
// socket and the stats you want, and it goes through every seed and lists the
// best ones beside the ring they change, with prices a click away. PoE 1 only.
import { computed, onBeforeUnmount, shallowRef, watch } from 'vue'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { WButton, WDropChip, WPrice, WSegmented, WSkeleton, toast, vItemTip } from '../../ui'
import { itemArt } from '../../ui/game-icons'
import WSearchField from '../../ui/WSearchField.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { dataFileUrl, onSharedDataChange } from '../../app/live-data'
import { useActiveBuild } from '../../pob-builds/active'
import { loadoutOf } from '../../pob-builds/build-model'
import { character } from '../../pob-builds/character'
import PassiveIcon from '../../pob-builds/PassiveIcon.vue'
import { loadPassiveTree, passiveTreeJewelSlots } from '../../pob-builds/passive-tree'
import type { TreeNode } from '../../pob-builds/passive-tree'
import { JEWEL_RADIUS, nodesInRadius } from '../../pob-builds/tree-jewels'
import type { PobDetails, PobItem } from '../../pob-builds/widget'
import { ABYSS, TIMELESS } from '../../related-family/conquest'
import type { Conqueror } from '../../related-family/conquest'
import { tradeUrl } from '../../search/search'
import { priceCheckTradeStatus } from '../../shared/trade-status'
import JewelFoot from '../JewelFoot.vue'
import JewelLoad from '../JewelLoad.vue'
import type { MegaloWidget, TimelessWant } from '../widget'
import { JEWELS, JEWEL_IDS, Timeless } from './engine'
import type { JewelId, PassiveType, TimelessFile } from './engine'
import { rank, rolledLines, scan, seededTypes, statOptions } from './find'
import type { Ranked, Scan, Seed, StatOption } from './find'
import { priceSeeds, seedPrice, siteQuery } from './prices'
import type { PriceScope } from './prices'
import { readSeed, seedsPerSearch } from './query'
import type { Listed, SeedPrice } from './query'
import RingView from './RingView.vue'
import SeedDots from './SeedDots.vue'
import SeedPick from './SeedPick.vue'
import StatIcon from './StatIcon.vue'

const props = defineProps<{
  config: MegaloWidget
  shown: boolean
  anchor: () => Element | undefined
  // The PoB build in the strip, 'character' for the one read, 'none' without a build.
  build: { details: PobDetails, inUse: boolean } | 'character' | 'none' | null
}>()
const state = props.config.timeless
const leagues = useLeagues()
const ninja = usePoeninja()
const active = useActiveBuild()

// One per stat, so there's a limit to how many can be told apart.
const COLOURS = ['#ffe2a0', '#e0605a', '#7fb8ff', '#8fd18a', '#c79bff', '#ff9b52', '#5fd0c5', '#f08fc0']
const RING = JEWEL_RADIUS.Large
const ROWS = 30

// ---- the data: read when the tab first opens ----
const tree = shallowRef<Map<number, TreeNode> | null>(null)
// The game's own passive pictures, by their place in the file's list.
const art = shallowRef<string[]>([])
const keystoneArt = shallowRef<Record<string, number>>({})
function artOf (n: number | undefined): string | undefined { return n != null && art.value[n] ? `/images/timeless/${art.value[n]}.png` : undefined }
function passiveArt (n: TreeNode | undefined): string | undefined {
  const name = n?.icon.split('/').pop()!.replace(/\.\w+$/, '').toLowerCase()
  return name ? artOf(art.value.indexOf(name)) : undefined
}
// Ascendancy notables' pictures: the tree's own data has none.
const notableArt = shallowRef(new Map<number, string | undefined>())
const engine = shallowRef<Timeless | null>(null)
const failed = shallowRef(false)
const ready = computed(() => tree.value != null && engine.value != null && sockets.value.length > 0)
let reads = 0
async function load () {
  const mine = ++reads
  failed.value = false
  try {
    const [t, file] = await Promise.all([
      loadPassiveTree(),
      fetch(dataFileUrl('tree/timeless.json')).then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json() as Promise<TimelessFile> })
    ])
    if (mine !== reads) return
    engine.value = new Timeless(file)
    art.value = file.art ?? []
    keystoneArt.value = file.keystones ?? {}
    notableArt.value = new Map((file.asc ?? []).flatMap(([, , , ids, art]) => ids.map((id, i) => [id, artOf(art?.[i])] as const)))
    tree.value = t
  } catch { if (mine === reads) failed.value = true }
}
watch(() => props.shown, open => { if (open && !ready.value) load() }, { immediate: true })
onBeforeUnmount(onSharedDataChange(() => { if (props.shown) load(); else { reads++; tree.value = null; engine.value = null } }))

// ---- the build: its passives, and the jewel in each socket ----
interface BuildTree { nodes: number[], jewels: Map<number, PobItem>, classId?: number }
const mine = computed<BuildTree>(() => {
  const b = props.build
  if (b === 'character' && character.value && tree.value) {
    const slots = passiveTreeJewelSlots()
    const t = character.value.tree
    return { nodes: t.nodes, classId: t.classId, jewels: new Map(t.jewels.filter(j => slots[j.x] != null).map(j => [slots[j.x], j.item])) }
  }
  if (!b || typeof b === 'string') return { nodes: [], jewels: new Map() }
  const d = b.details
  const spec = b.inUse
    ? loadoutOf(d, active.level.value, active.act.value, active.loadout.value).tree
    : d.trees.find(t => t.isActive && !t.divider) ?? d.trees.find(t => !t.divider)
  return { nodes: spec?.nodes ?? [], jewels: new Map((spec?.sockets ?? []).map(s => [s.node, s.item])) }
})
const taken = computed<ReadonlySet<number>>(() => new Set(mine.value.nodes))
const jewelIn = (item: PobItem | undefined) => item && JEWEL_IDS.find(id => JEWELS[id].item === item.name)
// The first Timeless jewel your tree has socketed.
const own = computed(() => {
  for (const [node, item] of mine.value.jewels) {
    const id = taken.value.has(node) ? jewelIn(item) : undefined
    if (id) return { node, id, item }
  }
  return null
})

// ---- what you picked, or your build's ----
const jewel = computed<JewelId>(() => JEWEL_IDS.find(id => id === state.jewel) ?? own.value?.id ?? 'karui')
const item = computed(() => JEWELS[jewel.value].item)
const spreads = computed(() => JEWELS[jewel.value].spreads === true)
// Zorath's jewel changes the passives between its socket and your class's start.
const walks = computed(() => JEWELS[jewel.value].path === true)
const ringed = computed(() => !spreads.value && !walks.value)
const jewelOptions = JEWEL_IDS.map(id => ({ value: id, label: JEWELS[id].item, img: itemArt({ name: JEWELS[id].item }) ?? undefined }))
function pickJewel (id: JewelId) { state.jewel = id }

const lords = computed<Conqueror[]>(() => TIMELESS[item.value] ?? ABYSS.filter(a => a.jewel === item.value))
const lordOptions = computed(() => [
  { value: 'any', label: 'Any conqueror', icon: 'fas fa-users' },
  ...lords.value.map(l => ({ value: l.id, label: l.keystone ? `${l.keystone.name} (${l.name})` : l.name, short: l.keystone?.name ?? l.name, img: artOf(l.keystone ? keystoneArt.value[l.keystone.name] : undefined) }))
])
const lordTip = computed<ModLine>(() => {
  const k = lords.value.find(l => l.id === conqueror.value)?.keystone
  const notes = ["The conqueror sets the keystone. It doesn't change which seeds are good."]
  return k ? { head: k.name, text: k.stats, notes } : { head: 'Any conqueror', text: `${lords.value.map(l => l.name).join(', ')}`, notes }
})
const conqueror = computed(() => {
  if (state.conqueror === 'any' || lords.value.some(l => l.id === state.conqueror)) return state.conqueror!
  const worn = own.value?.id === jewel.value ? own.value.item.mods.join(' ') : ''
  return lords.value.find(l => worn.includes(l.name))?.id ?? 'any'
})

// The tree's own sockets: a cluster jewel's have no name, and its passives can't be changed.
const sockets = computed(() => tree.value ? passiveTreeJewelSlots().filter(id => { const n = tree.value!.get(id); return n?.kind === 'jewel' && n.name }) : [])
function ringOf (id: number): TreeNode[] {
  return tree.value ? nodesInRadius(tree.value, { node: id, item: {} as PobItem, radius: RING, changes: true }).filter(n => n.id < 0x10000) : []
}
// Every socket is called "Basic Jewel Socket": its keystones tell them apart, or the nearest notable.
const names = computed(() => new Map(sockets.value.map(id => {
  const ring = ringOf(id)
  const at = tree.value!.get(id)!
  const far = (n: TreeNode) => (n.x - at.x) ** 2 + (n.y - at.y) ** 2
  const keys = ring.filter(n => n.kind === 'key')
  const by = keys.length ? keys : ring.filter(n => n.kind === 'notable').sort((a, b) => far(a) - far(b)).slice(0, 1)
  return [id, { name: `${keys.length ? '' : 'Near '}${by.map(n => n.name).join(', ')}`, by: by[0] as TreeNode | undefined }]
})))
function socketName (id: number): string { return names.value.get(id)?.name || 'Jewel socket' }
const socketOptions = computed(() => sockets.value
  .map(id => ({ id, has: taken.value.has(id), own: jewelIn(mine.value.jewels.get(id)) === jewel.value }))
  .sort((a, b) => Number(b.has) - Number(a.has) || socketName(a.id).localeCompare(socketName(b.id)))
  .map(s => ({ value: String(s.id), label: `${socketName(s.id)}${s.has ? s.own ? ' (yours)' : ' (taken)' : ''}`, img: passiveArt(names.value.get(s.id)?.by) })))
const socket = computed(() => {
  if (state.socket != null && sockets.value.includes(state.socket)) return state.socket
  const held = own.value && sockets.value.includes(own.value.node) ? own.value.node : null
  return held ?? Number(socketOptions.value[0]?.value ?? 0)
})
// The seed of the jewel you have in this socket, when it's this kind.
const worn = computed(() => {
  const j = mine.value.jewels.get(socket.value)
  return j && taken.value.has(socket.value) && jewelIn(j) === jewel.value ? readSeed(j.mods, jewel.value) : null
})

// Each class's start, with the passives beside it.
const starts = computed(() => {
  const out = new Map<number, Set<number>>()
  const all = [...tree.value?.values() ?? []]
  for (const n of all) if (n.kind === 'start') out.set(n.id, new Set(n.out))
  for (const n of all) for (const to of n.out) out.get(to)?.add(n.id)
  return out
})
// An ascendancy of each class, by the class's number in the game.
const CLASSES = ['Ascendant', 'Juggernaut', 'Deadeye', 'Elementalist', 'Slayer', 'Hierophant', 'Assassin']
const walk = computed(() => walks.value && engine.value ? engine.value.path(socket.value, taken.value, starts.value, engine.value.startOf(CLASSES[mine.value.classId ?? -1] ?? '')) : null)
const path = computed(() => walk.value?.way ?? null)
// Drawn as taken: the way the seeds count, or your whole build.
const lit = computed(() => path.value ? new Set([socket.value, ...path.value]) : taken.value)
// Yours, one notable of which a Zorath seed changes too.
const ascendancy = computed(() => {
  const name = walks.value ? engine.value?.ascendancy(taken.value) : null
  return name && engine.value!.hasPicks(name) ? name : null
})
const KEEP = [
  { value: 'any', label: 'Any seed', title: 'Lists seeds that change an ascendancy notable you take, too' },
  { value: 'keep', label: 'Keep my ascendancy', title: 'Only seeds that leave the ascendancy notables you take as they are' }
]
function pickedBy (seed: number): number | null { return ascendancy.value ? engine.value!.ascendancyPick(ascendancy.value, seed) : null }
function pickOf (seed: number): TreeNode | undefined { return tree.value?.get(pickedBy(seed) ?? 0) }
function pickTip (seed: number): ModLine | null { const n = pickOf(seed); return n ? changeTip(n, seed) : null }

const wholeLabel = computed(() => spreads.value ? 'Every passive' : 'Whole ring')
const whole = computed(() => state.whole || !taken.value.size)
const scopeOptions = computed(() => [
  { value: 'taken', label: 'Taken passives', title: taken.value.size ? 'Only the passives your build takes count' : 'Needs a build: pick one above' },
  { value: 'whole', label: wholeLabel.value, title: spreads.value ? 'Every passive the seed reaches counts' : 'Every passive in the ring counts' }
])
// The passives that count. An Abyss jewel's seed picks its own, so all of them are up for it.
const scope = computed(() => {
  if (!engine.value || !tree.value) return []
  const kinds = new Set<PassiveType>(seededTypes(engine.value, jewel.value))
  if (walks.value) {
    // Of your ascendancy only the notables you take count.
    return path.value ? [...path.value, ...taken.value].filter((id, i, a) => a.indexOf(id) === i && kinds.has(engine.value!.typeFor(jewel.value, id)!) && (engine.value!.typeFor(jewel.value, id) === 5 || path.value!.includes(id))) : []
  }
  const all = spreads.value ? [...engine.value.types.keys()] : ringOf(socket.value).map(n => n.id)
  return all.filter(id => kinds.has(engine.value!.types.get(id)!) && (whole.value || taken.value.has(id)))
})

// ---- the stats ----
const options = computed(() => engine.value ? statOptions(engine.value, jewel.value) : [])
const optionOf = computed(() => new Map(options.value.map(o => [o.key, o])))
// A stat saved before the game changed it is skipped.
const wants = computed<TimelessWant[]>(() => (state.wants[jewel.value] ?? []).filter(w => optionOf.value.has(w.key)).slice(0, COLOURS.length))
function statArt (key: string): string | undefined { return artOf(optionOf.value.get(key)?.icon) }
function plain (key: string): string { return optionOf.value.get(key)?.lines.join(', ') ?? '' }
// "5% chance to deal Double Damage" as a column's head: "Double Damage".
function short (key: string): string {
  const o = optionOf.value.get(key)
  return o?.name || (o?.lines[0] ?? '').replace(/[+-]?\(?\d[\d.\-)]*%?\s*/g, '').replace(/^(chance to (deal |gain |avoid )?|increased |reduced |to |additional )+/i, '').replace(/^./, c => c.toUpperCase())
}
const WHERE: Record<PassiveType, string> = { 1: 'small attribute passives', 2: 'small passives', 3: 'notables', 4: 'keystones', 5: 'one ascendancy notable' }
function statTip (key: string): ModLine | null {
  const o = optionOf.value.get(key)
  return o ? { head: o.name || item.value, text: o.lines, notes: [`${item.value} puts it on ${o.types.map(t => WHERE[t]).join(', ')}`] } : null
}
function put (list: TimelessWant[]) { state.wants = { ...state.wants, [jewel.value]: list } }
function change (i: number, by: Partial<TimelessWant>) { put(wants.value.map((w, n) => n === i ? { ...w, ...by } : w)) }
function setWeight (i: number, e: Event) {
  const box = e.target as HTMLInputElement
  const v = Number(box.value)
  if (box.value.trim() !== '' && v >= 0) change(i, { weight: v })
  else box.value = String(wants.value[i].weight)
}
const query = shallowRef('')
const adding = shallowRef(false)
const matches = computed(() => {
  const words = query.value.toLowerCase().split(/\s+/).filter(Boolean)
  const on = new Set(wants.value.map(w => w.key))
  return options.value.filter(o => !on.has(o.key) && words.every(w => `${o.lines.join(' ')} ${o.name}`.toLowerCase().includes(w)))
})
function add (o: StatOption) {
  put([...wants.value, { key: o.key, weight: 100 }])
  query.value = ''
  adding.value = false
}
function onAddKey (e: KeyboardEvent) {
  if (e.key !== 'Enter') { adding.value = true; return }
  if (query.value.trim() && matches.value.length) add(matches.value[0])
}
const addBox = shallowRef<HTMLElement | null>(null)
function onAddLeave (e: FocusEvent) { if (!addBox.value?.contains(e.relatedTarget as Node | null)) adding.value = false }

// ---- the seeds ----
// Going through them takes a second or two, only again when the jewel, the
// socket or the stats change. A new number only sorts them again.
const found = shallowRef<{ asked: string, engine: Timeless, jewel: JewelId, keys: string[], scan: Scan } | null>(null)
const busy = shallowRef(false)
const question = computed(() => JSON.stringify([jewel.value, socket.value, wants.value.map(w => w.key), scope.value, ascendancy.value]))
let asked = 0
watch([question, engine, () => props.shown], async ([q, e, shown]) => {
  // Hidden: a scan under way stops, and starts again when the window's back.
  const id = ++asked
  if (!shown || !e) return
  if (found.value?.asked === q && found.value.engine === e) { busy.value = false; return }
  const [j, at, keys, nodes, asc] = JSON.parse(q) as [JewelId, number, string[], number[], string | null]
  // The old list stays, dimmed, only while it's the same jewel and stats.
  if (found.value?.jewel !== j || found.value.keys.join() !== keys.join()) found.value = null
  if (!keys.length || !nodes.length) { found.value = null; busy.value = false; return }
  busy.value = true
  const got = await scan(e, { jewel: j, socket: at, nodes, keys, ascendancy: asc }, () => id === asked)
  if (id !== asked) return
  busy.value = false
  if (got) { found.value = { asked: q, engine: e, jewel: j, keys, scan: got }; shownRows.value = ROWS; hovered.value = null }
}, { immediate: true })
onBeforeUnmount(() => { asked++ })

function keeps (seed: number): boolean { return !taken.value.has(pickedBy(seed) ?? 0) }
const NOTHING: Ranked = { seeds: [], mine: null }
const ranked = computed(() => found.value && found.value.jewel === jewel.value && found.value.keys.join() === wants.value.map(w => w.key).join()
  ? rank(jewel.value, found.value.scan, wants.value, worn.value, walks.value && state.keepAsc ? keeps : undefined)
  : NOTHING)
const shownRows = shallowRef(ROWS)
const rows = computed(() => ranked.value.seeds.slice(0, shownRows.value))
function count (s: Seed, want: number): number { return s.hits.filter(h => h.want === want).length }
const standing = computed(() => {
  const total = `${ranked.value.seeds.length.toLocaleString('en-US')} seeds`
  if (!worn.value) return `${total} give at least one`
  return ranked.value.mine?.rank ? `Your ${worn.value} is ${nth(ranked.value.mine.rank)} of ${total}` : `Your ${worn.value} isn't one of these ${total}`
})
function nth (n: number): string {
  const end = n % 100 >= 11 && n % 100 <= 13 ? 'th' : ['th', 'st', 'nd', 'rd'][n % 10] ?? 'th'
  return n.toLocaleString('en-US') + end
}

// ---- the ring: the seed last under the mouse, or the best one ----
const hovered = shallowRef<number | null>(null)
const current = computed<Seed | null>(() => {
  if (hovered.value === worn.value && ranked.value.mine) return ranked.value.mine.seed
  return rows.value.find(s => s.seed === hovered.value) ?? rows.value[0] ?? null
})
// An ascendancy notable isn't in the picture.
const circles = computed(() => (current.value?.hits ?? []).filter(h => engine.value?.typeFor(jewel.value, h.node) !== 5).map(h => ({ node: h.node, colour: COLOURS[h.want] })))
const key = computed(() => [...(current.value?.hits ?? [])].sort((a, b) => a.want - b.want).map(h => ({
  id: `${h.node}|${h.want}`, colour: COLOURS[h.want], node: tree.value?.get(h.node), art: notableArt.value.get(h.node), name: tree.value?.get(h.node)?.name ?? '', text: h.lines.join(', ')
})))
// Every seed whose passives can be looked at: the rows and yours.
const lookable = computed(() => ranked.value.mine ? [...rows.value, ranked.value.mine.seed] : rows.value)
// Room for the longest list any of them has, and past that it scrolls, so
// moving over them never moves anything.
const keyRows = computed(() => Math.min(14, 2 * Math.max(1, ...lookable.value.map(s => s.hits.length))))
// What the picture shows: the ring, or everything the seeds listed reach.
const view = computed(() => {
  const at = tree.value!.get(socket.value) ?? { x: 0, y: 0 }
  if (ringed.value) return { x: at.x, y: at.y, reach: RING }
  const all = [at, ...walks.value ? path.value?.flatMap(id => tree.value!.get(id) ?? []) ?? [] : lookable.value.flatMap(s => s.hits.flatMap(h => tree.value!.get(h.node) ?? []))]
  const [x0, x1] = [Math.min(...all.map(n => n.x)), Math.max(...all.map(n => n.x))]
  const [y0, y1] = [Math.min(...all.map(n => n.y)), Math.max(...all.map(n => n.y))]
  return { x: (x0 + x1) / 2, y: (y0 + y1) / 2, reach: Math.max(RING, (x1 - x0) / 2, (y1 - y0) / 2) }
})
const reached = computed(() => walks.value ? new Set([...path.value ?? [], ...current.value ? [pickedBy(current.value.seed) ?? 0] : []]) : spreads.value && engine.value && current.value ? new Set(engine.value.spread(socket.value, current.value.seed)) : null)
const inRing = computed(() => new Set(ringOf(socket.value).map(n => n.id)))
function passiveTip (n: TreeNode): ModLine | null {
  if (!n.name) return null
  const seed = current.value?.seed
  return changeTip(n, seed != null && (reached.value ?? inRing.value).has(n.id) ? seed : null)
}
// A passive, and what a seed makes of it when it reaches it.
function changeTip (n: TreeNode, seed: number | null): ModLine {
  const hit = seed != null ? engine.value?.result(jewel.value, n.id, seed) : null
  const adds = hit?.adds.flatMap(rolledLines) ?? []
  const notes = [taken.value.has(n.id) && 'Your build takes it']
  // The conqueror sets the keystones in a ring, whatever the seed.
  if (n.kind === 'key' && ringed.value && inRing.value.has(n.id)) {
    const k = lords.value.find(l => l.id === conqueror.value)?.keystone
    return k
      ? { head: `${n.name} becomes ${k.name}`, text: k.stats, notes }
      : { head: n.name, text: n.stats, notes: ["Becomes the conqueror's keystone", ...notes] }
  }
  if (!hit) return { head: n.name, text: n.stats.length ? n.stats : n.name, notes }
  return hit.skill
    ? { head: `${n.name} becomes ${hit.skill.row.name ?? 'another passive'}`, text: [...rolledLines(hit.skill), ...adds], notes: [`With seed ${seed}`, ...notes] }
    : { head: n.name, text: [...n.stats, ...adds], notes: [`Seed ${seed} adds ${adds.join(', ')}`, ...notes] }
}

// ---- prices ----
const divine = computed(() => ninja.xchgRate.value || null)
const lordIds = computed(() => conqueror.value === 'any' ? lords.value.map(l => l.id) : [conqueror.value])
const priceScope = computed<PriceScope>(() => ({ league: leagues.selectedId.value ?? '', status: priceCheckTradeStatus().option, jewel: jewel.value, conquerors: lordIds.value, maxDiv: state.maxDiv }))
const perSearch = computed(() => seedsPerSearch(lordIds.value))
const batch = computed(() => rows.value.slice(0, perSearch.value).map(s => s.seed))
function priceOf (seed: number): SeedPrice | undefined { return seedPrice(priceScope.value, seed) }
// Then those the last search only found to be dearer than what it read.
const toPrice = computed(() => {
  const by = (states: Array<SeedPrice['state'] | undefined>) => rows.value.map(s => s.seed).filter(s => states.includes(priceOf(s)?.state)).slice(0, perSearch.value)
  const first = by([undefined, 'error'])
  return first.length ? first : by(['dear'])
})
const pricing = computed(() => rows.value.some(s => priceOf(s.seed)?.state === 'busy'))
const priceLabel = computed(() => pricing.value ? 'Pricing…' : !toPrice.value.length ? 'Priced' : rows.value.some(s => priceOf(s.seed) && priceOf(s.seed)!.state !== 'error') ? `Price next ${toPrice.value.length}` : `Price top ${toPrice.value.length}`)
const priceTip = computed(() => `One trade search for the cheapest listing of each${lordIds.value.length > 1 ? '. Pick a conqueror to look up 30 at once' : ''}`)
const priceError = computed(() => {
  for (const s of rows.value) { const p = priceOf(s.seed); if (p?.state === 'error') return `Couldn't get prices: ${p.error}` }
  return null
})
const PRICE_WORD: Record<SeedPrice['state'] | 'ask', string> = { ask: '·', busy: '…', none: 'none', dear: 'dearer', error: 'failed', listed: '' }
function priceWord (p: SeedPrice | undefined): string { return p?.state === 'none' && state.maxDiv ? 'over max' : PRICE_WORD[p?.state ?? 'ask'] }
function price () {
  if (!priceScope.value.league) { toast('Pick a league in the settings first', { anchor: props.anchor() }); return }
  if (!pricing.value && toPrice.value.length) priceSeeds(priceScope.value, toPrice.value)
}
function chaosOf (l: Listed): number | null {
  return l.currency === 'chaos' ? l.amount : l.currency === 'divine' && divine.value ? l.amount * divine.value : null
}
function rawPrice (l: Listed): string { return `${l.amount} ${l.currency === 'divine' ? 'div' : l.currency}` }
function priceTitle (seed: number): string {
  const p = priceOf(seed)
  const said = p?.state === 'none' ? state.maxDiv ? `No ${seed} for ${state.maxDiv} div or less. ` : `No ${seed} for sale. ` : p?.state === 'dear' ? `Costs more than ${p.over ? rawPrice(p.over) : 'the listings read'}. ` : p?.state === 'error' ? `${p.error}. ` : p?.state === 'listed' ? `Cheapest: ${rawPrice(p)}. ` : ''
  return `${said}Opens ${seed} on the trade site`
}
function link (seeds: number[]): string {
  const { league, status, ...search } = priceScope.value
  if (!league) { toast('Pick a league in the settings first', { anchor: props.anchor() }); return '' }
  return tradeUrl(league, { ...siteQuery({ ...search, seeds }), status: { option: status as 'securable' | 'available' } }, getTradeEndpoint())
}
function saveLink (): string { return batch.value.length ? link(batch.value) : '' }
function open (seeds: number[]) { const url = seeds.length ? link(seeds) : ''; if (url) window.open(url) }
const footTip = computed(() => wants.value.length ? `${item.value} seeds for ${wants.value.map(w => `${short(w.key)}${w.must ? ' (must)' : ''}`).join(', ')}` : 'Add a stat to list the seeds that give it.')
</script>

<style module>
.wrap { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; font-size: var(--w-fs-sm); }
/* One line whatever the font: the lists give way, their open menu still shows it all. */
.controls { display: flex; align-items: center; gap: 6px; }
.controls > * { flex: 0 1 auto; min-width: 0; }
.controls > :last-child { flex: none; }
.controls .pick { flex: 0 1 auto; max-width: 15rem; }
.pick > span { overflow: hidden; text-overflow: ellipsis; }
.jewel > img { border-radius: 0; box-shadow: none; object-fit: contain; width: 1.5em; height: 1.5em; }
.cols { display: grid; grid-template-columns: minmax(0, 17rem) minmax(0, 1fr); gap: 12px; align-items: start; }
.side { display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; position: sticky; top: 0; }
.key { display: grid; align-content: start; gap: 5px; padding: 2px 0 2px 2px; overflow-y: auto; }
.keyRow { display: flex; gap: 6px; align-items: baseline; line-height: 1.35; }
.keyRow .ringed { align-self: flex-start; margin-top: 1px; box-shadow: 0 0 0 1.5px var(--c); }
.passive { font-weight: 400; color: var(--w-fg); }
.keyRow span { color: var(--w-r-magic, #8888ff); }
.dot { display: inline-block; flex: none; width: 0.65em; height: 0.65em; border-radius: 50%; background: var(--c); }
.main { display: grid; grid-template-columns: minmax(0, 1fr); gap: 4px; min-width: 0; }
.head { display: flex; justify-content: space-between; color: var(--w-label); font-family: var(--w-label-font, inherit); border-bottom: 1px solid var(--w-line); padding-bottom: 2px; }
.headNote { color: var(--w-dim); margin-right: 2.4em; }
.dim { color: var(--w-dim); }
.want { display: flex; align-items: center; gap: 8px; padding: 2px 0; border-bottom: 1px solid var(--w-line-soft); }
.line { flex: 1; min-width: 0; color: var(--w-r-magic, #8888ff); }
.box { width: calc(14px * var(--w-text-scale, 1)); height: calc(14px * var(--w-text-scale, 1)); flex: none; padding: 0; border: 0; border-radius: 2px; background: var(--c); display: grid; place-items: center; cursor: pointer; }
.box:focus-visible, .drop:focus-visible, .option:focus-visible, .price:focus-visible { outline: 1px solid var(--w-frame-hi, var(--w-accent)); }
.lock { font-size: 0.6em; color: var(--w-panel-solid-base, #0a0806); }
.num { width: 4em; background: var(--w-well); border: 1px solid var(--w-well-line); border-radius: 2px; color: var(--w-gold-hi); font: inherit; font-variant-numeric: tabular-nums; text-align: right; padding: 1px 4px; }
.drop { border: 0; background: none; color: var(--w-dim); cursor: pointer; padding: 0 4px; }
.drop:hover { color: var(--w-fg); }
.add { display: grid; grid-template-columns: minmax(0, 1fr); gap: 4px; }
.options { max-height: 13rem; overflow-y: auto; border: 1px solid var(--w-line); border-radius: 2px; background: var(--w-well); display: grid; align-content: start; }
.option { display: flex; align-items: center; gap: 8px; border: 0; background: none; font: inherit; color: var(--w-r-magic, #8888ff); text-align: left; padding: 3px 6px; cursor: pointer; }
.option > span:first-of-type { flex: 1; min-width: 0; }
.option:hover, .option:focus-visible, .option[data-first] { background: var(--w-hover, rgba(255, 255, 255, 0.06)); }
.note { display: flex; align-items: center; gap: 8px; color: var(--w-dim); padding: 8px 0; }
.table { width: 100%; border-collapse: collapse; margin-top: 4px; }
.table th { font-weight: 400; text-align: left; color: var(--w-label); padding: 2px 6px 2px 0; vertical-align: bottom; }
.table td { padding: 2px 6px 2px 0; border-top: 1px solid var(--w-line-soft); }
.table tbody tr:focus-visible, .mine:focus-visible { outline: 1px solid var(--w-frame-hi, var(--w-accent)); }
.old { opacity: 0.5; }
.table tbody .on td { background: var(--w-hover, rgba(255, 255, 255, 0.06)); }
.seed { color: var(--w-gold-hi); font-variant-numeric: tabular-nums; }
.table td.seed { padding-left: 4px; }
.n { font-variant-numeric: tabular-nums; }
.table .right { text-align: right; padding-right: 2px; white-space: nowrap; }
.price { border: 0; background: none; color: inherit; font: inherit; cursor: pointer; padding: 0 2px; min-width: 2em; text-align: right; }
.price:hover { text-decoration: underline; }
/* Yours stays in sight above the buttons (JewelFoot's own bar) while the list scrolls. */
.mine td { position: sticky; bottom: calc(var(--w-ctl-h) + 11px); z-index: 1; border-top: 1px solid var(--w-line-strong); background: var(--w-panel-solid-base, #13110f); }
.under { display: flex; justify-content: space-between; align-items: center; gap: 8px; padding: 2px 0; }
</style>
