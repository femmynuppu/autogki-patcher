<template>
  <!-- PATCH GKI -->
  <div class="card c-violet">
    <div class="card-hdr">
      <div class="c-ico">🔧</div>
      <span class="c-title">{{ $t('cardPatcher') }}</span>
    </div>
    <div class="c-div"></div>
    
    <div class="dz" @click.stop="pickFile('boot')">
      <span class="dz-ico">⬆</span>
      <span class="dz-txt" :class="{'filled': !!bootImgPath}">{{ bootLabel }}</span>
    </div>
    
    <div class="dz" @click.stop="pickFile('zip')">
      <span class="dz-ico">📦</span>
      <span class="dz-txt" :class="{'filled': !!zipPath}">{{ zipLabel }}</span>
    </div>
    
    <label class="chk-row" @click="autoFlash = !autoFlash">
      <div class="chk-box" :class="{ 'on': autoFlash }"></div>
      <span class="chk-label">{{ $t('optAutoFlash') }}</span>
    </label>
    
    <label class="chk-row" @click="autoReboot = !autoReboot" :class="{ 'opacity-50 pointer-events-none': !autoFlash }">
      <div class="chk-box" :class="{ 'on': autoReboot }"></div>
      <span class="chk-label">{{ $t('optAutoReboot') }}</span>
    </label>
    
    <div class="prog-wrap" :class="{ 'show': isPatching }" id="pp">
      <div class="prog-bar prog-v" :style="{ width: patchProgress + '%' }"></div>
    </div>
    
    <button class="btn" :class="isPatching ? 'btn-off' : 'btn-v'" @click="startPatch">
      <span v-if="!isPatching">⚡ {{ $t('patchBtn') }}</span>
      <span v-else>⏳ Processing...</span>
    </button>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, inject, onMounted, onUnmounted } from 'vue';
import { open } from '@tauri-apps/plugin-dialog';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

const { t } = useI18n();

const bootImgPath = ref('');
const zipPath = ref('');
const autoFlash = ref(true);
const autoReboot = ref(true);
const isPatching = ref(false);
const patchProgress = ref(0);

const bootLabel = computed(() => bootImgPath.value ? formatFileName(bootImgPath.value) : t('dropzoneEmpty'));
const zipLabel = computed(() => zipPath.value ? formatFileName(zipPath.value) : t('dropzoneEmpty'));

const showToast = inject<any>('showToast');

const formatFileName = (path: string) => {
  if (!path) return '';
  const parts = path.split(/[/\\]/);
  return parts[parts.length - 1];
};

const pickFile = async (type: 'boot' | 'zip') => {
  try {
    const selected = await open({
      title: type === 'boot' ? t('openImgTitle') : 'Select AnyKernel Zip',
      multiple: false,
      filters: type === 'boot' 
        ? [{ name: 'Image', extensions: ['img'] }] 
        : [{ name: 'Zip', extensions: ['zip'] }]
    });
    
    if (selected && typeof selected === 'string') {
      if (type === 'boot') bootImgPath.value = selected;
      if (type === 'zip') zipPath.value = selected;
    }
  } catch (err) {
    console.error("Failed to open dialog:", err);
  }
};

const startPatch = async () => {
  if(isPatching.value || !bootImgPath.value) return;
  isPatching.value = true;
  patchProgress.value = 0;
  
  if(showToast) showToast('🔧 ' + t('cardPatcher') + '...');

  try {
    const res: any = await invoke('patch_boot_img', { 
        options: {
            boot_img_path: bootImgPath.value,
            anykernel_path: zipPath.value || "", // Rust expects anykernel_path in PatchOptions
            auto_flash: autoFlash.value,
            auto_reboot: autoReboot.value
        }
    });

    if (res.success) {
      if(showToast) showToast('✅ Success! ' + res.output_name);
      bootImgPath.value = '';
      zipPath.value = '';
    } else {
      if(showToast) showToast('❌ Error: ' + res.error);
    }
  } catch (e) {
    if(showToast) showToast('❌ Patch failed: ' + e);
  } finally {
    isPatching.value = false;
  }
};

let unlistenPatch: any;
let unlistenProg: any;

onMounted(async () => {
  unlistenPatch = await listen('patch-log', (event) => {
    console.log('PATCH LOG:', event.payload);
  });
  unlistenProg = await listen('patch-progress', (event: any) => {
     patchProgress.value = event.payload.pct;
  });
});

onUnmounted(() => {
  if (unlistenPatch) unlistenPatch();
  if (unlistenProg) unlistenProg();
});
</script>
