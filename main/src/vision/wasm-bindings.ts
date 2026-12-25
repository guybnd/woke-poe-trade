import fs from 'fs/promises'
import path from 'path'
import { pathToFileURL } from 'url'
import { withStartMemory } from './wasm-memory'

let tessModule: any
export let tessApi: any

// Enough to load the model and read with it; more is added when a read needs it.
const START_MEMORY = 32 * 1024 * 1024

const langMap = new Map([['en', 'eng']])

// `anyPlatform`: the OCR bench (ocr-bench/) runs this on Linux with images
// it converts to BGRA itself.
export async function init (binDir: string, anyPlatform = false) {
  if (process.platform !== 'win32' && !anyPlatform) {
    // so far only tested on Windows with BGRA images
    throw new Error('Unsupported platform')
  }

  const tessInstantiate = (await import(pathToFileURL(path.join(binDir, 'tesseract-core-simd.js')).href)).default
  const wasm = await fs.readFile(path.join(binDir, 'tesseract-core-simd.wasm'))
  tessModule = await tessInstantiate({ wasmBinary: withStartMemory(wasm, START_MEMORY) })
  tessApi = new tessModule.TessBaseAPI()
}

export async function changeLanguage (lang: string, binDir: string) {
  if (!langMap.has(lang)) {
    throw new Error('Unsupported language')
  }
  lang = langMap.get(lang)!
  const langData = await fs.readFile(binDir + `/${lang}.traineddata`)
  tessModule.FS.writeFile(`${lang}.traineddata`, langData)
  if (tessApi.Init(null, lang, tessModule.OEM_DEFAULT)) {
    throw new Error('Could not initialize tesseract.')
  }
  tessModule.FS.unlink(`${lang}.traineddata`)
}

// Loads a traineddata model of our own (not one of the languages above),
// e.g. the one trained on the game's tooltip font.
export function loadModelData (data: Uint8Array, name: string) {
  tessModule.FS.writeFile(`${name}.traineddata`, data)
  try {
    if (tessApi.Init(null, name, tessModule.OEM_DEFAULT)) {
      throw new Error(`Could not load OCR model ${name}.`)
    }
  } finally {
    tessModule.FS.unlink(`${name}.traineddata`)
  }
}

export function ocrSetImage (data: Uint8Array, width: number, height: number, bpp: number) {
  const imgPtr = tessModule._malloc(data.byteLength)
  if (!imgPtr) throw new Error('Not enough memory to read the picture.')
  tessModule.HEAPU8.set(data, imgPtr)
  if (bpp === 0) {
    tessApi.SetImage(imgPtr, width, height, 0, Math.ceil(width / 8))
  } else {
    tessApi.SetImage(imgPtr, width, height, bpp, width * bpp)
  }
  tessModule._free(imgPtr)
}
