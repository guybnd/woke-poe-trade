<template>
  <div id="app" class="text-sm font-poe-sc">
    <SetupWizard v-if="isSetupWindow" />
    <OverlayWindow v-else />
  </div>
</template>

<script setup lang="ts">
import { defineAsyncComponent } from 'vue'
import OverlayWindow from './overlay/OverlayWindow.vue'
// The setup window's own page: kept out of the overlay's startup JS (perf budget).
const SetupWizard = defineAsyncComponent(() => import('./woke/setup/SetupWizard.vue'))
// woke: the first-run setup window (main/src/woke/setup.ts) loads index.html#setup.
const isSetupWindow = window.location.hash === '#setup'
</script>

<style lang="postcss">
@import url('@fortawesome/fontawesome-free/css/all.min.css');
@import url('../assets/font.css');
@tailwind base;
@tailwind components;
@tailwind utilities;

/* The page: as high as the window, nothing scrolls out of it. */
#app {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  height: 100vh;
  overflow: hidden;
}
#app :focus { outline: 0; }

::-webkit-scrollbar { width: 0.875rem; }
::-webkit-scrollbar-track { box-shadow: inset 0 0 0.375rem rgba(0, 0, 0, 0.3); }
::-webkit-scrollbar-thumb { box-shadow: inset 0 0 0.375rem rgba(0, 0, 0, 0.5); }

/* Number boxes step by the mouse wheel, so they have no arrows. */
input[type=number]::-webkit-inner-spin-button,
input[type=number]::-webkit-outer-spin-button { -webkit-appearance: none; }

/* Styles the price check's parts share. */
.layout-column {
  display: flex;
  flex-direction: column;
  height: 100%;
}
.table-stripped tbody tr:nth-child(odd) { background: #353f52; }
.btn { @apply px-2 py-1 rounded bg-gray-700 text-gray-400 leading-none; }
.btn-icon { @apply text-xs text-gray-600; }

/* A quick shake that dies away, on an icon that was just switched on. */
.faa-ring {
  animation: ring 2s ease;
}
@keyframes ring {
  0% { transform: rotate(-15deg); }
  2% { transform: rotate(15deg); }
  4%, 12% { transform: rotate(-18deg); }
  6%, 14% { transform: rotate(18deg); }
  8% { transform: rotate(-22deg); }
  10% { transform: rotate(22deg); }
  16% { transform: rotate(-12deg); }
  18% { transform: rotate(12deg); }
  20% { transform: none; }
}
</style>
