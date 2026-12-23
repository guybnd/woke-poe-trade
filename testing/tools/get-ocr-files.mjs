// Unpacks the app's own OCR files (main/ocr-files) into testing/.cache/cv-ocr.
// The fake app copies them into its user data folder, one of the two places
// the real app reads them from (apt-data/cv-ocr).
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { unpackOcr } from '../../main/build/unpack-ocr.mjs'

const out = path.join(path.dirname(fileURLToPath(import.meta.url)), '../.cache/cv-ocr')
const written = unpackOcr(out)
// testing/ is an ES module package; these UMD files must load as CommonJS,
// as they do in the app's own data folder.
fs.writeFileSync(path.join(out, 'package.json'), '{ "type": "commonjs" }\n')
console.log(written.length ? `OCR files unpacked: ${written.join(', ')}` : 'OCR files already there')
