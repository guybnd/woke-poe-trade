// The frame a passive's tooltip gets, as the game frames its kind: keystones
// as uniques, notables, sockets, wormholes and named ascendancy passives as
// rares. For the build trees and the atlas tree alike.
export function passiveFrame (node: { kind: string, name?: string }): 'unique' | 'rare' | 'normal' {
  switch (node.kind) {
    case 'key':
    case 'keystone': return 'unique'
    case 'notable':
    case 'jewel':
    case 'wormhole': return 'rare'
    case 'asc': return node.name ? 'rare' : 'normal'
    default: return 'normal'
  }
}
