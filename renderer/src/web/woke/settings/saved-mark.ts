// Settings: the tick beside a row just saved, and the row's name for Undo
// (settings polish pick A). The tick sits in the page's right margin
// (.w-saved in theme.css), so nothing moves.
const TICK_MS = 1200
const timers = new WeakMap<Element, ReturnType<typeof setTimeout>>()

export function markSaved (row: Element) {
  clearTimeout(timers.get(row))
  row.classList.remove('w-saved')
  row.getBoundingClientRect()
  row.classList.add('w-saved')
  timers.set(row, setTimeout(() => row.classList.remove('w-saved'), TICK_MS))
}

export function rowLabelOf (row: Element): string {
  const el = row as HTMLElement
  const label = el.dataset.setting || el.dataset.hotkeyLabel || el.textContent || ''
  const one = label.replace(/\s+/g, ' ').trim()
  return one.length > 48 ? `${one.slice(0, 47)}…` : one || 'the last change'
}
