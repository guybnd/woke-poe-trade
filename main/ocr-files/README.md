# OCR files

The screen reader's own files, one Brotli file each. `manifest.json` has each
one's plain size and SHA-256. They came from Awakened PoE Trade's
`cv-ocr.zip` (release v3.20.10007), byte for byte.

| File | What it is |
| --- | --- |
| `opencv.js`, `opencv_js.wasm` | OpenCV 4.7.0 built for the web. Only app versions up to 1.330.47 load it, so it stays here for them and out of the installer (`retired` in the manifest); the scans have their own image code since (`../src/vision/text-masks.ts`) |
| `tesseract-core-simd.js`, `.wasm` | Tesseract 5.1.0 built for the web |
| `eng.traineddata` | Tesseract's English data (tessdata_fast 4.1.0), read with when our own model does not load |
| `heist-lock.bmp` | Nothing reads it today; the installer has always shipped it |

OpenCV, Tesseract and Tesseract's trained data are under the Apache License
2.0: `../build/notices/texts/apache-2.0.txt`. Only the compression is ours.

- The installer build unpacks them: `../build/unpack-ocr.mjs`.
- An installed app that lost its copy downloads them from here, from its own
  release tag first and then master (`../src/woke/ocr-dir.ts`). Keep this
  folder and the file names where they are.
- To change a file: `node build/unpack-ocr.mjs --retired <folder>` writes them
  all plain, change it there, then `node ocr-files/pack.mjs <folder>`.
