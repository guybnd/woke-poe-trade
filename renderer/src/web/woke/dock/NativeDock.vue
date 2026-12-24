<script setup lang="ts">
// In the native app this stands in for the dock: it tells the app what each
// icon shows, lays out the cards that are open there, and passes clicks on.
// The page isn't on screen while you play: no animation frames here.
import { computed, defineComponent, inject, nextTick, onMounted, onUnmounted, shallowReactive, shallowRef, watch } from 'vue'
import type { PropType } from 'vue'
import { Host } from '@/web/background/IPC'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { dockArt, dockEntries, dockIcon, ensureDockConfig, holdOpen, runDismissals } from './dock'
import type { DockEntry, DockMenuAction } from './dock'
import { useZone } from '../shared/zone'
import { useHotkeyHealth } from '../switchboard/hotkey-health'
import { HOTKEY_PROBLEMS, healthProblems } from './health'
import { MAIN_KEY } from './shelf'
import { clockEvery, nativeActs, onClocks, runClocks } from './native'
import { isTextBox, numberOf, pictureOf } from './native-card'
import type { CardPicture } from './native-card'
import { uiArt, WOKE_LOOKS } from '../ui/ui-art'
import { clampUiSize, uiSize } from '../ui/ui-size'
import { peekKey } from '../shared/key-peek'
import { searchRequest } from '../search/widget'

ensureDockConfig()
useZone()
onUnmounted(runDismissals())
const hotkeys = useHotkeyHealth()

const every = shallowRef(clockEvery())
onClocks(() => { every.value = clockEvery() })

// Cards open in the app, or pinned there.
const open = shallowReactive(new Map<string, DockEntry>())
// Which of them are pins: as wide as what's in them, with the cards inside them.
const pinned = shallowReactive(new Set<string>())
const hostOf = (id: string) => { const h = byId(id)?.props.into; return h && pinned.has(id) && pinned.has(h) && open.has(h) ? h : id }
const pinHosts = computed(() => [...open].filter(([id]) => pinned.has(id) && hostOf(id) === id).map(([id]) => ({ id, cards: [...open].filter(([o]) => hostOf(o) === id).sort(([o]) => o === id ? -1 : 1) })))
const single = computed(() => [...open].filter(([id]) => !pinned.has(id)))
const pictures = shallowReactive(new Map<string, CardPicture>())
const hits = new Map<string, HTMLElement[]>()
const byId = (id: string) => dockEntries.value.find(e => e.props.id === id)

function setOpen (id: string, on: boolean) {
  const was = open.get(id)
  const now = on ? byId(id) : undefined
  if (was === now) return
  if (was) { open.delete(id); pictures.delete(id); hits.delete(id); holdOpen(was, false) }
  if (now) { holdOpen(now, true); open.set(id, now) }
}
// A widget that was made again has another entry under the same name.
watch(dockEntries, () => { for (const [id, e] of open) if (byId(id) !== e) { setOpen(id, false); setOpen(id, true) } })

const menuOf = (menu?: DockMenuAction[]) => menu?.map((a, i) => ({ label: a.label, icon: a.icon, act: 'menu', arg: String(i), checked: a.checked === true, disabled: a.disabled === true }))
const rem = (width?: string) => !width ? undefined : width.endsWith('rem') ? parseFloat(width) * 16 : parseFloat(width)

function said (e: DockEntry) {
  const p = e.props
  const card = pictures.get(p.id)
  if (!p.show) return { id: p.id, title: p.title, show: false, into: p.into }
  return {
    id: p.id,
    title: p.title,
    show: true,
    art: dockArt(p),
    icon: dockIcon(p),
    badge: p.badge == null || p.badge === '' ? undefined : String(p.badge),
    tone: p.tone,
    led: p.led ?? undefined,
    into: p.into,
    wmId: p.wmId,
    gameClick: p.gameClick != null || undefined,
    cardWidth: rem(p.cardWidth),
    progress: p.progress ?? undefined,
    glow: p.glow || undefined,
    pinnable: p.pinnable || undefined,
    readouts: p.readouts?.map(r => ({ text: r.text, tone: r.tone, minCh: r.minCh ?? 0 })),
    stack: p.stack ?? undefined,
    steady: p.steady ? { text: p.steady.text, sub: p.steady.sub, menu: p.steady.menu?.map((a, i) => ({ label: a.label, icon: a.icon, act: 'steady', arg: String(i) })) ?? [] } : undefined,
    menu: menuOf(p.menu),
    head: p.headAction ? { label: p.headAction.label, icon: p.headAction.icon, act: 'head' } : undefined,
    wheel: p.wheel != null || undefined,
    wake: p.wake,
    // Icons with nothing in their card.
    bare: e.slots.card == null || undefined,
    lines: e.messages.map(m => ({ key: m.key ?? MAIN_KEY, text: m.text, at: m.at, until: Number.isFinite(m.until) ? m.until : undefined, ms: Number.isFinite(m.ms) ? m.ms : undefined })),
    card
  }
}
// ---- A window you pinned (Craft) ----

// While you play it can only be looked at, today too: the app draws a picture
// of it in its place, made anew when something in it changes.
const wm = inject<WidgetManager>('wm')!
const keptWanted = computed(() => !wm.active.value && wm.widgets.value.some(w => w.wmType === 'woke-craft' && w.wmWants === 'show' && (w as { pinned?: boolean }).pinned === true))
const kept = shallowRef<{ id: string, r: number[], card: CardPicture } | null>(null)
let keptDue = false
function lookAtKept () {
  keptDue = false
  const el = keptWanted.value ? document.querySelector<HTMLElement>('[data-craft]') : null
  if (!el) { kept.value = null; return }
  const r = el.getBoundingClientRect()
  const { picture } = pictureOf(el)
  // Nothing in it takes the mouse.
  picture.parts = picture.parts.filter(p => p.k !== 'hit')
  const now = { id: 'craft', r: [r.left, r.top, r.width, r.height].map(Math.round), card: picture }
  if (JSON.stringify(now) !== JSON.stringify(kept.value)) kept.value = now
}
const keptSoon = () => { if (!keptDue) { keptDue = true; queueMicrotask(lookAtKept) } }
const keptChanges = new MutationObserver(keptSoon)
watch(keptWanted, (on) => {
  keptChanges.disconnect()
  if (on) {
    const el = document.querySelector('[data-craft]')
    if (el) keptChanges.observe(el, { subtree: true, childList: true, attributes: true, characterData: true })
  }
  nextTick(lookAtKept).catch(() => {})
}, { immediate: true, flush: 'post' })
onUnmounted(() => { keptChanges.disconnect() })

const all = computed(() => JSON.stringify({
  // The toolbar's own pop-up over there picks them too.
  look: { art: uiArt.value, size: uiSize.value },
  kept: kept.value,
  icons: dockEntries.value.map(said),
  problems: [...(hotkeys.summary.value ? [{ key: HOTKEY_PROBLEMS, text: hotkeys.summary.value }] : []), ...[...healthProblems].map(([key, text]) => ({ key, text }))],
  every: every.value
}))
function send () { Host.sendEvent({ name: 'OVERLAY->MAIN::woke-dock', payload: JSON.parse(all.value) }) }
watch(all, send, { flush: 'post' })

// ---- The cards ----

const SlotOut = defineComponent({
  props: { entry: { type: Object as PropType<DockEntry>, required: true } },
  setup (p) { return () => p.entry.slots.card?.() ?? null }
})
const root = shallowRef<HTMLElement | null>(null)
let due = false
function measure () {
  due = false
  // Off screen a lazy picture never loads, and its stand-in never comes.
  for (const img of root.value?.querySelectorAll<HTMLImageElement>('img[loading="lazy"]') ?? []) img.loading = 'eager'
  for (const el of root.value?.querySelectorAll<HTMLElement>('[data-native-card]') ?? []) {
    const id = el.dataset.nativeCard!
    const { picture, hits: found } = pictureOf(el)
    // How wide it came out, where that wasn't given.
    if (el.dataset.nativePin != null) picture.w = Math.round(el.getBoundingClientRect().width * 10) / 10
    hits.set(id, found)
    if (JSON.stringify(picture) !== JSON.stringify(pictures.get(id))) pictures.set(id, picture)
  }
}
// Once for all changes of one turn; a timer would wait on a page off screen.
const soon = () => { if (!due) { due = true; queueMicrotask(measure) } }
const changes = new MutationObserver(soon)
onMounted(() => {
  changes.observe(root.value!, { subtree: true, childList: true, attributes: true, characterData: true })
  root.value!.addEventListener('load', soon, true)
  document.fonts.addEventListener('loadingdone', soon)
  send()
})
onUnmounted(() => {
  changes.disconnect()
  document.fonts.removeEventListener('loadingdone', soon)
  for (const id of [...open.keys()]) setOpen(id, false)
})

// ---- What the app says ----

function heard ({ id, do: act, arg, on, key }: { id?: string, do: string, arg?: string, on?: boolean, key?: string }) {
  if (act === 'tick') { runClocks(); return }
  // The app started its part again: everything once more.
  if (act === 'all') { send(); return }
  if (!id) return
  const own = nativeActs.get(`${id}:${act}`)
  if (own) { own(arg ?? ''); return }
  const e = byId(id)
  if (!e) return
  const p = e.props
  switch (act) {
    case 'open':
      if (on === true && arg === 'pin') pinned.add(id)
      else pinned.delete(id)
      setOpen(id, on === true)
      break
    case 'menu': (p.menu?.[Number(arg)] ?? p.menu?.find(a => a.label === arg))?.action(); break
    case 'steady': p.steady?.menu?.[Number(arg)]?.action(); break
    case 'head': p.headAction?.action(); break
    case 'game-click': p.gameClick?.(); break
    case 'activate': e.onClick(); break
    case 'wheel': p.wheel?.(Number(arg) > 0 ? 1 : -1); break
    case 'click': {
      const el = hits.get(id)?.[Number(arg)]
      if (el && isTextBox(el)) el.focus()
      el?.click()
      // A box that opens takes the keyboard a turn later, and that changes nothing the page would hear of.
      nextTick().then(() => nextTick()).then(measure).catch(() => {})
      break
    }
    case 'type': case 'press': case 'blur': typed(id, act, Number(arg), key ?? ''); break
    case 'close': {
      const m = e.messages.find(m => (m.key ?? MAIN_KEY) === key)
      if (!m) return
      e.closed = [...e.closed, { key: m.key, text: m.text }].slice(-20)
      e.messages = e.messages.filter(x => x !== m)
    }
  }
}
// A box typed in over there: the same as typing here.
function typed (id: string, act: string, box: number, what: string) {
  const el = hits.get(id)?.find(e => isTextBox(e) && numberOf(e) === box) as HTMLInputElement | undefined
  if (!el) return
  if (act === 'type') {
    el.value = what
    el.dispatchEvent(new Event('input', { bubbles: true }))
  } else if (act === 'press') {
    el.dispatchEvent(new KeyboardEvent('keydown', { key: what, code: what, bubbles: true, cancelable: true }))
  } else {
    // A page nobody looks at says nothing when a box loses the keyboard.
    let said = false
    el.addEventListener('blur', () => { said = true }, { once: true })
    el.blur()
    if (!said) el.dispatchEvent(new FocusEvent('blur'))
  }
  nextTick(measure).catch(() => {})
}
// What the toolbar over there can't do itself.
const RAIL_ACTS: Record<string, (arg: string) => void> = {
  'search': (query) => { searchRequest.value = { query } },
  'key-peek': (id) => {
    const w = wm.widgets.value.find(w => w.wmId === Number(id))
    if (w) peekKey(w as unknown as Parameters<typeof peekKey>[0])
  },
  'art': (id) => { uiArt.value = WOKE_LOOKS.find(l => l.id === id)?.id ?? uiArt.value },
  'ui-size': (size) => { uiSize.value = clampUiSize(Number(size)) }
}
for (const [act, run] of Object.entries(RAIL_ACTS)) nativeActs.set(`rail:${act}`, run)
onUnmounted(() => { for (const act of Object.keys(RAIL_ACTS)) nativeActs.delete(`rail:${act}`) })
const ear = Host.onEvent('MAIN->OVERLAY::woke-dock', heard)
onUnmounted(() => { ear.abort() })
</script>

<template>
  <!-- Off to the side: laid out, never seen. -->
  <div ref="root" :class="$style.cards" aria-hidden="true">
    <div v-for="h in pinHosts" :key="`pin:${h.id}`" :class="$style.pin">
      <div v-for="[id, e] in h.cards" :key="e.key" :data-native-card="id" data-native-pin :class="$style.card"><SlotOut :entry="e" /></div>
    </div>
    <div v-for="[id, e] in single" :key="e.key" :data-native-card="id" :class="$style.card" :style="{ width: `${(rem(e.props.cardWidth) ?? 320) - 2}px` }">
      <SlotOut :entry="e" />
    </div>
  </div>
</template>

<style module>
.cards { position: fixed; left: -4000px; top: 0; pointer-events: none; }
.pin { display: flex; flex-direction: column; width: max-content; min-width: calc(12rem - 2px); max-width: calc(40rem - 2px); }
.card { color: var(--w-fg); font-size: var(--w-fs-md); }
/* The app draws at once what was laid out: nothing halfway. */
.cards * { transition: none !important; animation: none !important; }
</style>
