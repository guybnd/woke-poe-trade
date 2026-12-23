// OpenCV (finding things in a picture) and tesseract (reading text), both as
// WebAssembly. They run in the picture worker (link-worker.ts), are far too big
// to bundle, and come from the OCR folder (woke/ocr-dir.ts).
import { promises as fs } from 'fs'
import path from 'path'
import { pathToFileURL } from 'url'
import type { ImageData } from './utils'

/* eslint-disable @typescript-eslint/no-explicit-any -- neither library has types */
let tessModule: any
export let tessApi: any
export let cv: any
/* eslint-enable @typescript-eslint/no-explicit-any */

// Each language's file name in the OCR folder.
const LANGUAGE_FILES = new Map([['en', 'eng']])

async function load (binDir: string, file: string) {
  return (await import(pathToFileURL(path.join(binDir, file)).href)).default
}

// `anyPlatform`: the OCR bench (ocr-bench/) runs this on Linux with images
// it converts to BGRA itself.
export async function init (binDir: string, anyPlatform = false) {
  // Screenshots are BGRA on Windows only, and everything here counts on that.
  if (process.platform !== 'win32' && !anyPlatform) {
    throw new Error('Unsupported platform')
  }
  const startTesseract = await load(binDir, 'tesseract-core-simd.js')
  tessModule = await startTesseract()
  tessApi = new tessModule.TessBaseAPI()
  // This one exports a promise of itself.
  cv = await load(binDir, 'opencv.js')
}

// Tesseract reads its models from a file system of its own, in memory. False
// when it refuses the model.
function initFrom (file: string, model: string, data: Uint8Array): boolean {
  tessModule.FS.writeFile(file, data)
  return !tessApi.Init(null, model, tessModule.OEM_DEFAULT)
}

export async function changeLanguage (lang: string, binDir: string) {
  const model = LANGUAGE_FILES.get(lang)
  if (!model) throw new Error('Unsupported language')
  const file = `${model}.traineddata`
  if (!initFrom(file, model, await fs.readFile(path.join(binDir, file)))) {
    throw new Error('Could not initialize tesseract.')
  }
  tessModule.FS.unlink(file)
}

// Loads a traineddata model of our own (not one of the languages above),
// e.g. the one trained on the game's tooltip font.
export function loadModelData (data: Uint8Array, name: string) {
  const file = `${name}.traineddata`
  try {
    if (!initFrom(file, name, data)) throw new Error(`Could not load OCR model ${name}.`)
  } finally {
    tessModule.FS.unlink(file)
  }
}

// The picture tesseract reads next: rows from the top, `bpp` bytes a pixel, no gaps.
export function ocrSetImage (data: Uint8Array, width: number, height: number, bpp: number) {
  const at = tessModule._malloc(data.length)
  tessModule.HEAPU8.set(data, at)
  // It keeps a copy of its own.
  tessApi.SetImage(at, width, height, bpp, width * bpp)
  tessModule._free(at)
}

// The caller deletes it: this memory isn't JavaScript's to clean up.
export function cvMatFromImage (img: ImageData) {
  const mat = new cv.Mat(img.height, img.width, cv.CV_8UC4)
  mat.data.set(img.data)
  return mat
}
