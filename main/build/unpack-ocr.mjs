// Unpacks our own copies of the OCR files (ocr-files/, Brotli) as plain files,
// each checked against the manifest. Run by itself it fills build/cv-ocr,
// which electron-builder ships with the installer.
// @ts-check
import { createHash } from 'crypto'
import fs from 'fs'
import path from 'path'
import { brotliDecompressSync } from 'zlib'
import { fileURLToPath } from 'url'

const here = path.dirname(fileURLToPath(import.meta.url))
export const PACKED_DIR = path.join(here, '../ocr-files')

/** @param {Uint8Array} data */
export const sha256 = data => createHash('sha256').update(data).digest('hex')

/** @returns {Array<{ name: string, needed: boolean, bytes: number, sha256: string }>} */
export const ocrManifest = () => JSON.parse(fs.readFileSync(path.join(PACKED_DIR, 'manifest.json'), 'utf8')).files

// Writes the files that `dir` lacks or has in another version, and returns
// their names. Other files in `dir` are left alone.
/** @param {string} dir */
export function unpackOcr (dir) {
  fs.mkdirSync(dir, { recursive: true })
  const written = []
  for (const file of ocrManifest()) {
    const target = path.join(dir, file.name)
    if (fs.existsSync(target) && sha256(fs.readFileSync(target)) === file.sha256) continue
    const plain = brotliDecompressSync(fs.readFileSync(path.join(PACKED_DIR, `${file.name}.br`)))
    if (sha256(plain) !== file.sha256) throw new Error(`ocr-files/${file.name}.br doesn't match the manifest`)
    fs.writeFileSync(target, plain)
    written.push(file.name)
  }
  return written
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const written = unpackOcr(path.join(here, 'cv-ocr'))
  console.info(written.length ? `cv-ocr: unpacked ${written.join(', ')}` : 'cv-ocr: up to date')
}
