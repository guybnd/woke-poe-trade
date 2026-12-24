// Unpacks our own copies of the OCR files (ocr-files/, Brotli) as plain files,
// each checked against the manifest. Run by itself it fills build/cv-ocr,
// which electron-builder ships with the installer; `--retired <folder>` fills
// a folder of your choice, with the files only older app versions load too.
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

/** @returns {Array<{ name: string, needed: boolean, retired?: boolean, bytes: number, sha256: string }>} */
export const ocrManifest = () => JSON.parse(fs.readFileSync(path.join(PACKED_DIR, 'manifest.json'), 'utf8')).files

// Writes the files that `dir` lacks or has in another version, and returns
// their names. Retired files (only older app versions load them) are taken out
// again, so a kept build folder never ships them, unless `retired` asks for
// them. Other files in `dir` are left alone.
/** @param {string} dir */
export function unpackOcr (dir, { retired = false } = {}) {
  fs.mkdirSync(dir, { recursive: true })
  const written = []
  for (const file of ocrManifest()) {
    const target = path.join(dir, file.name)
    if (file.retired && !retired) {
      fs.rmSync(target, { force: true })
      continue
    }
    if (fs.existsSync(target) && sha256(fs.readFileSync(target)) === file.sha256) continue
    const plain = brotliDecompressSync(fs.readFileSync(path.join(PACKED_DIR, `${file.name}.br`)))
    if (sha256(plain) !== file.sha256) throw new Error(`ocr-files/${file.name}.br doesn't match the manifest`)
    fs.writeFileSync(target, plain)
    written.push(file.name)
  }
  return written
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const retired = process.argv[2] === '--retired'
  if (retired && !process.argv[3]) throw new Error('Name the folder to fill')
  const written = unpackOcr(retired ? path.resolve(process.argv[3]) : path.join(here, 'cv-ocr'), { retired })
  console.info(written.length ? `cv-ocr: unpacked ${written.join(', ')}` : 'cv-ocr: up to date')
}
