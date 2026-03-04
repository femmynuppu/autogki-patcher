<template>
  <!-- APK INSTALLER -->
  <div class="card c-pink">
    <div class="card-hdr">
      <div class="c-ico">📦</div>
      <span class="c-title">{{ t('cardApk', 'APK Installer') }}</span>
    </div>
    <div class="c-div"></div>
    <div class="dz" style="flex:1" @click.stop="pickApk">
      <span class="dz-ico">📲</span>
      <span class="dz-txt" :class="{'filled': !!apkPath}">{{ apkLabel }}</span>
    </div>
    <button class="btn btn-o" @click="installApk">
      🚀 {{ t('apkInstallBtn', 'Install Sekarang') }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, inject, onMounted, onUnmounted } from 'vue';
import { open } from '@tauri-apps/plugin-dialog';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';

const { t } = useI18n();

const apkPath = ref('');
const showToast = inject<any>('showToast');
const isInstalling = ref(false);

const apkLabel = computed(() => apkPath.value ? formatFileName(apkPath.value) : t('apkDropzone', 'Drop APK/APKS/XAPK'));

const formatFileName = (path: string) => {
  if (!path) return '';
  const parts = path.split(/[/\\]/);
  return parts[parts.length - 1];
};

const pickApk = async () => {
  try {
    const selected = await open({
      multiple: false,
      filters: [{ name: 'Apps', extensions: ['apk', 'apks', 'xapk'] }]
    });
    
    if (selected && typeof selected === 'string') {
      apkPath.value = selected;
    }
  } catch(e) { console.error(e); }
};

const installApk = async () => {
  if(!apkPath.value || isInstalling.value) return;
  isInstalling.value = true;
  if(showToast) showToast('🚀 ' + t('cardApk') + '...');

  try {
    // First detect type
    const det: any = await invoke('detect_apk_type', { path: apkPath.value });
    if (!det.detected) {
       if(showToast) showToast('❌ Unknown format');
       isInstalling.value = false;
       return;
    }


    const res: any = await invoke('install_apk', { 
        path: apkPath.value,
        apkType: det.apk_type
    });

    if (res.success) {
      if(showToast) showToast('✅ Success!');
      apkPath.value = '';
    } else {
      if(showToast) showToast('❌ Error: ' + res.error);
    }
  } catch (e) {
    if(showToast) showToast('❌ Failed: ' + e);
  } finally {
    isInstalling.value = false;
  }
};

let unlistenApk: any;
let unlistenDrop: any;

onMounted(async () => {
  // Listen to APK backend logs
  unlistenApk = await listen('apk-log', (event: any) => {
    // We can also route this to a global event if we want, 
    // but TerminalCard already listens to adb-log which adb uses.
    console.log('APK LOG:', event.payload);
  });

  // Handle Drag & Drop using global window listen
  unlistenDrop = await getCurrentWindow().listen('tauri://drag-drop', (event: any) => {
    // Tauri 2 payload can be { paths: [] } or just [] depending on exact version/setup
    const paths = event.payload?.paths || (Array.isArray(event.payload) ? event.payload : null);
    
    if (paths && Array.isArray(paths) && paths.length > 0) {
      const path = paths[0];
      const ext = path.split('.').pop()?.toLowerCase();
      if (['apk', 'apks', 'xapk'].includes(ext || '')) {
        apkPath.value = path;
        if(showToast) showToast('📦 File dropped: ' + formatFileName(path));
      }
    }
  });
});

onUnmounted(() => {
  if (unlistenApk) unlistenApk();
  if (unlistenDrop) unlistenDrop();
});
</script>
