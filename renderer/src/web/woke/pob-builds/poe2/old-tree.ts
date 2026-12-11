// A PoE 2 build saved on an older passive tree than the one Woke draws.
// 1.0 kept most passive ids, but some went or changed: such a build draws
// with those passives missing until PoB 2 opens it and updates it.
import type { PobTreeSpec } from '../widget'

// "0_5" -> 0.5, "1.0.0 preview" -> 1; null when unsaid.
export function treeVersionNumber (v: string | undefined): number | null {
  const m = /^(\d+)[._](\d+)/.exec(v ?? '')
  return m ? Number(m[1]) + Number(m[2]) / (m[2].length > 1 ? 100 : 10) : null
}

// [major, minor] compared as numbers, so "0_10" is newer than "0_5".
function versionParts (v: string | undefined): [number, number] | null {
  const m = /^(\d+)[._](\d+)/.exec(v ?? '')
  return m ? [Number(m[1]), Number(m[2])] : null
}

// The line to show, or null when the build is on the tree Woke has (or
// newer, or says no version).
export function oldTreeNote (spec: Pick<PobTreeSpec, 'treeVersion' | 'nodes'> | null | undefined, tree: { version: string, nodes: ReadonlyArray<{ id: number }> }): string | null {
  const theirs = versionParts(spec?.treeVersion)
  const ours = versionParts(tree.version)
  if (!spec || !theirs || !ours || theirs[0] > ours[0] || (theirs[0] === ours[0] && theirs[1] >= ours[1])) return null
  const ids = new Set(tree.nodes.map(n => n.id))
  const gone = (spec.nodes ?? []).filter(id => !ids.has(id)).length
  const was = spec.treeVersion!.replace('_', '.')
  const now = `${ours[0]}.${ours[1]}`
  const what = gone ? `${gone} ${gone === 1 ? 'passive isn\'t' : 'passives aren\'t'} on the ${now} tree` : `PoE 2 is on the ${now} tree now`
  return `Made on PoB's ${was} tree: ${what}. Open it in PoB to update it.`
}
