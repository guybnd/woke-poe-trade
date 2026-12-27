---
title: Download
---

<script setup>
import { useData } from 'vitepress'

const { theme } = useData()
</script>

Download %NAME% from its <a :href="theme.github.releasesUrl">GitHub releases</a> only. Other mirrors are not
known to the developer, and downloading from them may be unsafe.

Take `Woke-PoE-Trade-Setup-….exe` from the <a :href="`${theme.github.releasesUrl}/latest`">latest release</a> and run it. It is for Windows 10 or 11, 64-bit, and updates itself after that. The other files there are for the updates.

It is made for **PoE 1: 3.30 · PoE 2: 1.0**, the leagues of today.

Already have the app? It updates by itself, and your settings come along. There is no portable version any more: if you used it, run the setup once.

The app isn't code-signed, so Windows SmartScreen may warn on first run: click **More info > Run anyway**.

---

### Requirements

- PoE display mode
  - ✔ Windowed Fullscreen, Windowed
  - ❌ Fullscreen
- PoE language
  - ✔ English
  - ❌ Any other: the app reads the game's English text only

- Windows 10 or 11, 64-bit

No Administrator rights required, but\
⚠ **If you run PoE client as Admin, OS security boundaries take effect.
In order for %NAME% to have access to the PoE window, it must be started with Administrator rights.**

❌ **Not compatible with "GeForce Now" or any other cloud gaming service that do not forward clipboard data.**
