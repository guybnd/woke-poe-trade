// The price check's league name sits centred on its bar, whatever the sides take.
// When the divine rate at the left would run into the league's plaque (a long
// name, a four-digit rate, the button back to the side of the screen), the rate
// first drops its leading orb and "=", then steps aside (data-rate-fit on the bar,
// DivRateChip.vue). Each check starts from the full chip, so it never gets stuck.

// PoE 2's plaque ends in thin leaves: only this much of each end must stay clear.
const CREST_END = 30

export function fitTitleBar (bar: HTMLElement) {
  delete bar.dataset.rateFit
  const title = bar.querySelector<HTMLElement>('[data-price-title-text]')
  const chip = bar.querySelector<HTMLElement>('[data-testid="price-window-div-rate"]')
  if (!title || !chip || !bar.offsetWidth) return
  const art = document.documentElement.dataset.wokeArt != null
  const zoom = bar.getBoundingClientRect().width / bar.offsetWidth
  const cap = art ? Math.min(parseFloat(getComputedStyle(bar).getPropertyValue('--w-crest-cap')) || 0, CREST_END) : 0
  const edge = title.getBoundingClientRect().left - cap * zoom
  for (const fit of ['short', 'none']) {
    if (chip.getBoundingClientRect().right <= edge) return
    bar.dataset.rateFit = fit
  }
}

/** Fits the bar now and whenever its size, league, rate or buttons change; returns the stop. */
export function watchTitleBar (bar: HTMLElement): () => void {
  const sizes = new ResizeObserver(() => fitTitleBar(bar))
  sizes.observe(bar)
  const texts = new MutationObserver(() => fitTitleBar(bar))
  texts.observe(bar, { childList: true, characterData: true, subtree: true })
  const look = new MutationObserver(() => fitTitleBar(bar))
  look.observe(document.documentElement, { attributes: true, attributeFilter: ['data-woke-art', 'data-woke-theme'] })
  document.fonts?.ready.then(() => fitTitleBar(bar))
  fitTitleBar(bar)
  return () => { sizes.disconnect(); texts.disconnect(); look.disconnect() }
}
