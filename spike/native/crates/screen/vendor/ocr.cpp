// The one door from Rust to Tesseract: an engine from the model's bytes, and
// the text of a one-line picture.
#include <tesseract/baseapi.h>

extern "C" {

void *woke_ocr_new(const char *model, int size, const char *letters) {
  auto *api = new tesseract::TessBaseAPI();
  if (api->Init(model, size, "poe", tesseract::OEM_DEFAULT, nullptr, 0, nullptr, nullptr, false, nullptr) != 0) {
    delete api;
    return nullptr;
  }
  api->SetPageSegMode(tesseract::PSM_SINGLE_LINE);
  api->SetVariable("tessedit_char_whitelist", letters);
  return api;
}

// One byte a pixel. The text is freed with woke_ocr_free.
char *woke_ocr_line(void *engine, const unsigned char *pixels, int width, int height) {
  auto *api = static_cast<tesseract::TessBaseAPI *>(engine);
  api->SetImage(pixels, width, height, 1, width);
  if (api->Recognize(nullptr) != 0) {
    return nullptr;
  }
  return api->GetUTF8Text();
}

void woke_ocr_free(char *text) { delete[] text; }

void woke_ocr_drop(void *engine) { delete static_cast<tesseract::TessBaseAPI *>(engine); }
}
