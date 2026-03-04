<template>
  <!-- SETTINGS POPUP -->
  <div class="popup settings-popup" :class="{ 'open': isOpen }" id="s-pop">
    <div class="pop-item" @click="pickFolder">📁 {{ t('setOutDir', 'Ganti Folder Output') }}</div>
    <div class="pop-sep"></div>
    <div class="pop-item" @click="showAbout">ℹ️ {{ t('setAbout', 'Tentang Aplikasi') }}</div>
    <div class="pop-item" @click="checkUpdate">🔄 {{ t('setUpdate', 'Cek Update') }}</div>
    <div class="pop-sep"></div>
    <div class="pop-item pointer-events-none" style="font-size:10.5px;color:var(--text-3);cursor:default;">
      v1.0.0 · @feemi2
    </div>
  </div>
</template>

<script setup lang="ts">
import { inject, ref, Ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';

const { t } = useI18n();
const isOpen = inject<Ref<boolean>>('showSettings', ref(false));
const showToast = inject<any>('showToast');

const pickFolder = async () => {
  try {
    const selected = await invoke('pick_output_folder');
    if (selected && typeof selected === 'string') {
      const settings: any = await invoke('get_settings');
      settings.output_folder = selected;
      await invoke('save_settings', { settings });
      if(showToast) showToast('📂 Output folder updated');
    }
  } catch (e) {
    console.error(e);
  }
};

const checkUpdate = () => {
  if(showToast) showToast('🔄 No updates found');
};

const showAbout = () => {
  if(showToast) showToast('⚙️ AutoGKI Patcher v1.0.0');
}
</script>

<style scoped>
.pop-item {
  cursor: pointer;
}
.pop-item:hover {
  background: var(--surface-2);
}
</style>
