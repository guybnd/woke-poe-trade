// While Ctrl is held over the overlay, <html> carries `w-ctrl` (WOKEPOET-1039),
// so CSS can show what a Ctrl+click would do: the price check's mod lines show
// a lens, as Ctrl+click searches that mod alone. Dropped on release, on blur and
// when a click arrives without Ctrl (the key went up over another window).

export const CTRL_CLASS = 'w-ctrl'

export function installCtrlHeld (root: HTMLElement = document.documentElement) {
  const set = (on: boolean) => root.classList.toggle(CTRL_CLASS, on)
  window.addEventListener('keydown', (e) => { if (e.key === 'Control') set(true) })
  window.addEventListener('keyup', (e) => { if (e.key === 'Control') set(false) })
  window.addEventListener('blur', () => set(false))
  window.addEventListener('pointermove', (e) => { if (root.classList.contains(CTRL_CLASS) !== e.ctrlKey) set(e.ctrlKey) }, { passive: true })
}
