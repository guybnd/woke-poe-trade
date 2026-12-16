// An Alt+F card's one-key fixes (1-5, G): keys reach the overlay only while
// it has focus, so they never drink a flask. Game-neutral: PoE 1's card
// (SampleCard.vue) and PoE 2's (poe2/Loot2Card.vue) both use it.
import { onMounted, onUnmounted, ref } from 'vue'

export interface CardKey {
  key: string
  label: string
  title: string
  disabled: boolean
  // An icon shown in place of the label while the key can't act (the bar shrinks it).
  arrow?: string
  run: () => void
}

// The card is on screen: its widget wants it shown (`flag`) and it has a box.
// A card hidden behind another window (an exclusive one, or the overlay's
// hide UI: v-show keeps it mounted) takes no keys.
export function cardShown (el: Element | null | undefined, flag = true): boolean {
  return flag && !!el && el.getClientRects().length > 0
}

// `el`: the card. `onKey`: a plain key pressed on the card; true when it was
// the card's (it then never falls through to typing a search). `shown`: the
// widget wants the card on screen.
export function useCardKeys (el: () => HTMLElement | null | undefined, onKey: (key: string) => boolean, shown: () => boolean = () => true) {
  const focused = ref(document.hasFocus())
  const onFocus = () => { focused.value = true }
  // The last click landed in another overlay window: keys are for that one now.
  let clickedAway = false
  // A chip's menu (StateChip) is drawn outside the card but belongs to it.
  const onPointer = (e: PointerEvent) => { clickedAway = !el()?.contains(e.target as Node) && !(e.target as Element | null)?.closest?.('[data-state-chip-menu]') }
  const onBlur = () => { focused.value = false }

  function onKeyDown (e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey || e.repeat) return
    if (!cardShown(el(), shown())) return
    const t = e.target as HTMLElement | null
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return
    // Only for this card: a key pressed in another overlay window mustn't edit
    // and save the filter for an item you looked at earlier.
    if (clickedAway || (t && t !== document.body && t !== document.documentElement && !el()?.contains(t))) return
    if (onKey(e.key)) e.preventDefault()
  }
  onMounted(() => {
    window.addEventListener('keydown', onKeyDown)
    window.addEventListener('focus', onFocus)
    window.addEventListener('blur', onBlur)
    window.addEventListener('pointerdown', onPointer, true)
  })
  onUnmounted(() => {
    window.removeEventListener('keydown', onKeyDown)
    window.removeEventListener('focus', onFocus)
    window.removeEventListener('blur', onBlur)
    window.removeEventListener('pointerdown', onPointer, true)
  })
  return { focused }
}

// A key from the card's list: run it unless greyed out. A greyed-out key is
// still the card's: true either way.
export function runCardKey (keys: CardKey[], key: string): boolean {
  const q = keys.find(x => x.key === key)
  if (!q) return false
  if (!q.disabled) q.run()
  return true
}
