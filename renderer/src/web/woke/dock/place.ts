// The icon row's spot, kept whole on screen like a pin (PinFrame.vue): a row
// saved near the right or bottom edge, one that grew more icons, stood on its
// side, or a smaller window, pulls it back in.
export function dockSpot (x: number, y: number, size: { w: number, h: number }, centred = false): { left: string, top: string } {
  // Centred, x is the row's middle, so it stays centred as icons come and go.
  const left = `min(${x}%, calc(100% - ${size.w}px))`
  return {
    left: centred ? `max(0px, min(calc(${x}% - ${size.w / 2}px), calc(100% - ${size.w}px)))` : left,
    top: `min(${y}%, calc(100% - ${size.h}px))`
  }
}
