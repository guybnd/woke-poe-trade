// Refreshes the app's spare copy of NeverSink's PoE 2 filter, every style and
// level of the latest release in one Brotli file. Used only when a first
// download fails (main/src/woke/poe2/neversink.ts). Run now and then:
//   npm run spare-filter2
// @ts-check
import fs from 'fs'
import path from 'path'
import { brotliCompressSync, constants } from 'zlib'
import { fileURLToPath } from 'url'

const REPO = 'NeverSinkDev/NeverSink-Filter-for-PoE2'
// As LEVELS in main/src/woke/neversink.ts and STYLES2 in poe2/neversink.ts.
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const STYLES = ['', 'AURA', 'COBALT', 'CUSTOMSOUNDS', 'DARKMODE', 'MYTHIC', 'VAAL', 'ZEN']
const OUT = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data/poe2/spare-filter.json.br')

/** @param {string} url */
async function get (url) {
  const res = await fetch(url, { signal: AbortSignal.timeout(60_000) })
  if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`)
  return res
}

const { tag_name: tag } = await (await get(`https://api.github.com/repos/${REPO}/releases/latest`)).json()
/** @type {Record<string, string[]>} */
const styles = {}
const versions = new Set()
for (const style of STYLES) {
  styles[style] = await Promise.all(LEVELS.map(async level => {
    const file = style ? `(STYLE) ${style}/NeverSink's filter 2 - ${level} (${style.toLowerCase()}) .filter` : `NeverSink's filter 2 - ${level}.filter`
    const text = await (await get(`https://raw.githubusercontent.com/${REPO}/${tag}/${file.split('/').map(encodeURIComponent).join('/')}`)).text()
    versions.add(/^#\s*VERSION:\s*(\S+)/m.exec(text)?.[1])
    return text
  }))
}
const [version] = versions
if (versions.size !== 1 || !version) throw new Error(`Mixed versions: ${[...versions].join(', ')}`)

// The files are near copies of each other: a window over all of them packs
// 16 MB into about 50 KB.
const json = Buffer.from(JSON.stringify({ version, styles }))
const packed = brotliCompressSync(json, {
  params: { [constants.BROTLI_PARAM_LGWIN]: constants.BROTLI_MAX_WINDOW_BITS, [constants.BROTLI_PARAM_SIZE_HINT]: json.length }
})
fs.writeFileSync(OUT, packed)
console.log(`Spare PoE 2 filter ${version}: ${Math.round(packed.length / 1024)} KB`)
