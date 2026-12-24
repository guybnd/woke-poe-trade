# Memory and processor use, native against today's app, 25 December

Native at d44e74357, today's app 1.330 packaged. Same script, same tools, made-up folders, stand-in game. Private MB.

| | native PoE 1 | today PoE 1 | native PoE 2 | today PoE 2 |
|---|---|---|---|---|
| 75 s after launch | 239 | 233 | 221 | 251 |
| Map mods open, after the tools | 464 | 362 | 300 | 295 |
| 75 s after everything was closed | 424 | 355 | 292 | 288 |
| 6 min after | 416 | 350 | 285 | see file |

In memory-and-processor.txt native PoE 1 with "no front look" is WOKE_NO_FRONT_LOOK=1.
The heap files are a debug build of 898df6f07 with nothing opened. The app's jump of about 180 MB in their last lines comes after the first heap file was written, so it is probably the listing itself.
