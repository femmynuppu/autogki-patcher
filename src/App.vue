<script setup lang="ts">
import { ref, provide } from 'vue';
import { useI18n } from 'vue-i18n';
import TitleBar from "./components/TitleBar.vue";
import PatchCard from "./components/cards/PatchCard.vue";
import FlashCard from "./components/cards/FlashCard.vue";
import HistoryCard from "./components/cards/HistoryCard.vue";
import AdbCard from "./components/cards/AdbCard.vue";
import FastbootCard from "./components/cards/FastbootCard.vue";
import ApkCard from "./components/cards/ApkCard.vue";
import TerminalCard from "./components/cards/TerminalCard.vue";
import ConfirmSheet from "./components/ConfirmSheet.vue";

const confirmSheetRef = ref<InstanceType<typeof ConfirmSheet> | null>(null);

const openConfirm = (type: string, filename: string) => {
  if (confirmSheetRef.value) {
    return (confirmSheetRef.value as any).open(type, filename);
  }
  return Promise.resolve(false);
};

provide('openConfirm', openConfirm);
const { t } = useI18n();
</script>

<template>
  <div class="ambient">
    <div class="blob b1"></div>
    <div class="blob b2"></div>
    <div class="blob b3"></div>
    <div class="blob b4"></div>
  </div>

  <div class="app">
    <TitleBar />
    
    <main class="grid">
      <PatchCard />
      <FlashCard />
      <HistoryCard />
      <AdbCard />
      <FastbootCard />
      <ApkCard />
    </main>

    <div class="footer">{{ t('title') }} v1.0 · {{ t('subtitle') }} · Tauri + C++ + Vue</div>
    
    <TerminalCard />
  </div>
  
  <ConfirmSheet ref="confirmSheetRef" />

  <!-- Global toast placeholder -->
  <div class="toast-wrap" id="toasts"></div>
</template>

<style>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease, transform 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
  transform: translateY(5px);
}
</style>