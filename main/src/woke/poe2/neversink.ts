// NeverSink's PoE 2 filter straight from GitHub (NeverSink-Filter-for-PoE2),
// cached beside PoE 1's and never mixed with it. The download and cache code
// is ../neversink-source.ts, shared with PoE 1: only the repo, the file names
// and the styles differ.
import { neverSinkSource } from '../neversink-source'

// Styles as NeverSink names their folders; '' is the default look.
export const STYLES2 = ['', 'AURA', 'COBALT', 'CUSTOMSOUNDS', 'DARKMODE', 'MYTHIC', 'VAAL', 'ZEN']

const source = neverSinkSource({
  repo: 'NeverSinkDev/NeverSink-Filter-for-PoE2',
  fallbackRef: 'main',
  fileStem: "NeverSink's filter 2",
  styles: STYLES2,
  cacheDir: 'neversink-poe2',
  changelogMark: v => v,
  label: "NeverSink's PoE 2 filter"
})

export const remoteName2 = source.remoteName
export const latestNeverSink2 = source.latest
export const downloadNeverSink2 = source.download
export const readNeverSink2 = source.read
export const pruneNeverSink2 = source.prune

// Cached versions, newest first.
export async function cachedNeverSink2 (): Promise<string[]> {
  return (await source.cached()).map(c => c.version)
}
