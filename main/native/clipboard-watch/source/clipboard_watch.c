// Says when what is on the clipboard changed, and nothing about it: Windows
// tells a window that asked, so one hidden window waits on a thread of its own.
// It never opens the clipboard, so it can't be in the way of the game's copy.
#include <windows.h>
#include <node_api.h>

static napi_threadsafe_function on_change = NULL;
// The app is ending: on_change may be gone. Only the watching thread uses this.
static BOOL closed = FALSE;

struct answer {
  HANDLE given;
  BOOL listens;
};

static LRESULT CALLBACK on_message(HWND window, UINT message, WPARAM wparam, LPARAM lparam) {
  if (message == WM_CLIPBOARDUPDATE) {
    if (!closed && napi_call_threadsafe_function(on_change, NULL, napi_tsfn_nonblocking) == napi_closing) {
      closed = TRUE;
      PostQuitMessage(0);
    }
    return 0;
  }
  return DefWindowProcW(window, message, wparam, lparam);
}

static DWORD WINAPI watch(LPVOID param) {
  // start() waits for it, and then it is gone.
  struct answer* answer = param;
  WNDCLASSW cls = {0};
  cls.lpfnWndProc = on_message;
  cls.hInstance = GetModuleHandleW(NULL);
  cls.lpszClassName = L"WokeClipboardWatch";
  RegisterClassW(&cls);

  HWND window = CreateWindowExW(0, cls.lpszClassName, L"", 0, 0, 0, 0, 0, HWND_MESSAGE, NULL, cls.hInstance, NULL);
  BOOL listens = window != NULL && AddClipboardFormatListener(window);
  answer->listens = listens;
  SetEvent(answer->given);
  if (!listens) {
    if (window != NULL) DestroyWindow(window);
    return 1;
  }

  MSG message;
  while (GetMessageW(&message, NULL, 0, 0) > 0) DispatchMessageW(&message);
  RemoveClipboardFormatListener(window);
  DestroyWindow(window);
  return 0;
}

// start(callback): whether it watches from now on. Once per process.
static napi_value start(napi_env env, napi_callback_info info) {
  napi_value callback, name, result;
  size_t count = 1;
  BOOL works = FALSE;

  napi_get_cb_info(env, info, &count, &callback, NULL, NULL);
  if (on_change == NULL && count == 1) {
    napi_create_string_utf8(env, "clipboard-watch", NAPI_AUTO_LENGTH, &name);
    if (napi_create_threadsafe_function(env, callback, NULL, name, 0, 1, NULL, NULL, NULL, NULL, &on_change) == napi_ok) {
      // It doesn't keep the app from ending.
      napi_unref_threadsafe_function(env, on_change);

      struct answer answer = { CreateEventW(NULL, TRUE, FALSE, NULL), FALSE };
      HANDLE thread = answer.given != NULL ? CreateThread(NULL, 0, watch, &answer, 0, NULL) : NULL;
      if (thread != NULL) {
        // Or the thread ended without an answer: then it doesn't watch.
        HANDLE either[2] = { answer.given, thread };
        WaitForMultipleObjects(2, either, FALSE, INFINITE);
        works = answer.listens;
        CloseHandle(thread);
      }
      if (answer.given != NULL) CloseHandle(answer.given);
    }
  }

  napi_get_boolean(env, works, &result);
  return result;
}

NAPI_MODULE_INIT() {
  napi_value fn;
  napi_create_function(env, "start", NAPI_AUTO_LENGTH, start, NULL, &fn);
  napi_set_named_property(env, exports, "start", fn);
  return exports;
}
