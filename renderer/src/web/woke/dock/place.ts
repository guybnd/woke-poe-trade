// The icon row's spot, kept whole on screen like a pin (PinFrame.vue): a row
// saved near the right or bottom edge, one that grew more icons, stood on its
// side, or a smaller window, pulls it back in.
// Sizes are real screen px; the row is zoomed by the UI scale, and so are the px
// in its style, so they're divided by it.
// `middle`: x is the row's middle, for a row this wide. It stays centred as icons
// come and go.
export function dockSpot (x: number, y: number, size: { w: number, h: number }, middle: number | null = null): { left: string, top: string } {
  const px = (n: number) => `${n}px / var(--w-ui-scale, 1)`
  return {
    left: middle != null
      ? `max(0px, min(calc(${x}% - ${px(middle / 2)}), calc(100% - ${px(size.w)})))`
      : `min(${x}%, calc(100% - ${px(size.w)}))`,
    top: `min(${y}%, calc(100% - ${px(size.h)}))`
  }
}
