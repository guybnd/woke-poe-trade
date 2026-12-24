# The text reader's own source

Compiled into the program by `../build.rs`; nothing here is ours except `ocr.cpp`.

| Folder | What | Licence | From | sha256 of the archive |
|---|---|---|---|---|
| `tesseract/` | Tesseract 5.1.0 | Apache-2.0 (`tesseract/LICENSE`) | github.com/tesseract-ocr/tesseract, tag 5.1.0 | `fdec8528d5a0ecc28ab5fff985e0b8ced60726f6ef33f54126f2868e323d4bd2` |
| `leptonica/` | Leptonica 1.82.0 | BSD-2 (`leptonica/leptonica-license.txt`) | github.com/DanBloomberg/leptonica, tag 1.82.0 | `40fa9ac1e815b91e0fa73f0737e60c9eec433a95fa123f95f2573dd3127dd669` |

Changed from the archives:

- Only the sources the reader needs. Leptonica's files that nothing here names, however far down, are left out. Linux drops unused code before it looks for missing names and Windows doesn't, so check a cut with a Windows build.
- `tesseract/include/tesseract/version.h` and `leptonica/src/endianness.h` are written by hand; their own builds generate them.
- `tprintf.cpp` prints nothing.
- `ccutil/helpers.h`: the seed of its noise is cut to 32 bits. The reader fills the edges of a picture with noise, and with a 64-bit seed it's other noise than in today's browser build: 38 of our test lines then read differently. With it, none do.
- `build.rs` leaves out the old engine, the graphics and every picture format.
