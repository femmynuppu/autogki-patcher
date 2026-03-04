<template>
  <div class="m-overlay" :class="{'open': isOpen}">
    <div class="modal" v-if="modalType === 'flash'">
      <div class="m-ico flash">⚡</div>
      <div class="m-title">{{ t('cardFlash') }}</div>
      <span class="m-file">{{ modalFilename }}</span>
      <div class="m-desc">{{ t('flashDesc') }}</div>
      <div class="m-actions">
        <button class="mbtn m-cancel" @click="close">{{ t('cancel') }}</button>
        <button class="mbtn m-cv" @click="confirmAction">
          <span class="ripple"></span>
          {{ t('flashProceed') }}
        </button>
      </div>
    </div>

    <div class="modal" v-if="modalType === 'frp'">
      <div class="m-ico frp">⚠️</div>
      <div class="m-title">{{ t('frpTitle') }}</div>
      <div class="m-desc">{{ t('frpDesc') }}</div>
      <div class="m-actions">
        <button class="mbtn m-cancel" @click="close">{{ t('cancel') }}</button>
        <button class="mbtn m-cr" @click="confirmAction">
          <span class="ripple"></span>
          {{ t('erase') }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, inject, onMounted, onUnmounted } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

const { t } = useI18n();

const isOpen = ref(false);
const modalType = ref<'flash'|'frp'>('flash');
const modalFilename = ref(''); // This will hold the full path
const resolvePromise = ref<((value: boolean) => void) | null>(null);

const showToast = inject<any>('showToast');

const open = (type: 'flash'|'frp', filename: string = '') => {
  modalType.value = type;
  modalFilename.value = filename;
  isOpen.value = true;
  return new Promise<boolean>((resolve) => {
    resolvePromise.value = resolve;
  });
};

const close = () => {
  isOpen.value = false;
  if(resolvePromise.value) resolvePromise.value(false);
};

const confirmAction = async () => {
  isOpen.value = false;
  if(resolvePromise.value) resolvePromise.value(true);
  
  if(modalType.value === 'flash') {
    if(showToast) showToast('⚡ ' + t('cardFlash') + '...');
    try {
      const res: any = await invoke('flash_boot_img', { bootImgPath: modalFilename.value });
      if (res.success) {
        if(showToast) showToast('✅ Success!');
      } else {
        if(showToast) showToast('❌ Error: ' + (res.error || 'Unknown error'));
      }
    } catch (e) {
      if(showToast) showToast('❌ Flash failed: ' + e);
    }
  } else if (modalType.value === 'frp' && showToast) {
    // FRP currently handles its own invoke in FastbootCard after confirmation
    // but we can also handle it here if preferred. 
    // For now we just return true to the caller.
  }
};

let unlistenFlash: any;
let unlistenProg: any;

onMounted(async () => {
  unlistenFlash = await listen('flash-log', (event) => {
    console.log('FLASH LOG:', event.payload);
  });
  unlistenProg = await listen('flash-progress', (event: any) => {
     console.log('FLASH PROGRESS:', event.payload);
  });
});

onUnmounted(() => {
  if (unlistenFlash) unlistenFlash();
  if (unlistenProg) unlistenProg();
});

defineExpose({ open, close });
</script>
