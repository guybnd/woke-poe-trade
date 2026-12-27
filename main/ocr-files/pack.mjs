// Packs a folder of plain OCR files into this one, one Brotli file each, and
// writes their sizes and hashes to manifest.json. Only needed when a file
// changes: node ocr-files/pack.mjs <folder with the plain files>
// @ts-check
import fs from 'fs'
import path from 'path'
import { constants, brotliCompressSync } from 'zlib'
import { fileURLToPath } from 'url'
import { sha256 } from '../build/unpack-ocr.mjs'

const here = path.dirname(fileURLToPath(import.meta.url))
const from = process.argv[2]
if (!from) throw new Error('Name the folder with the plain files')

// What the OCR worker loads. The rest only ships with the installer.
const NEEDED = new Set(['tesseract-core-simd.js', 'tesseract-core-simd.wasm', 'eng.traineddata'])
// Only app versions up to 1.330.47 load these: kept here, not in the installer.
const RETIRED = new Set(['opencv.js', 'opencv_js.wasm'])

const missing = [...NEEDED, ...RETIRED].filter(name => !fs.existsSync(path.join(from, name)))
if (missing.length) throw new Error(`${from} lacks ${missing.join(', ')}: start from what "node build/unpack-ocr.mjs --retired <folder>" writes`)

const files = fs.readdirSync(from).sort().map(name => {
  const plain = fs.readFileSync(path.join(from, name))
  fs.writeFileSync(path.join(here, `${name}.br`), brotliCompressSync(plain, {
    params: {
      [constants.BROTLI_PARAM_QUALITY]: constants.BROTLI_MAX_QUALITY,
      [constants.BROTLI_PARAM_LGWIN]: constants.BROTLI_MAX_WINDOW_BITS,
      [constants.BROTLI_PARAM_SIZE_HINT]: plain.length
    }
  }))
  return { name, needed: NEEDED.has(name), ...(RETIRED.has(name) && { retired: true }), bytes: plain.length, sha256: sha256(plain) }
})
fs.writeFileSync(path.join(here, 'manifest.json'), JSON.stringify({ files }, null, 2) + '\n')
