<template>
  <!-- HISTORY LOG -->
  <div class="card c-green">
    <div class="card-hdr">
      <div class="c-ico">🕒</div>
      <span class="c-title">{{ t('cardHistory') }}</span>
    </div>
    <div class="c-div"></div>
    
    <div class="h-list">
      <div class="h-item" v-for="(item, index) in history" :key="item.id || index">
        <div class="hi-info">
          <div class="hi-name">{{ item.name }}</div>
          <div class="hi-meta">{{ item.timestamp }} · {{ item.kernel_version }}</div>
        </div>
        
        <span v-if="item.status === 'patched'" class="badge b-g">PATCHED</span>
        <span v-if="item.status === 'flashed'" class="badge b-v">FLASHED</span>
        
        <button v-if="item.status === 'flashed' || item.status === 'patched'" class="hi-fb" @click="reflashAction(item)">{{ t('flashReplay', 'Flash Ulang') }}</button>
        <button class="hi-del" :title="t('delete', 'Hapus')" @click="removeEntry(item.id)">✕</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, inject, onMounted, onUnmounted } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';

const { t } = useI18n();

const openConfirm = inject<any>('openConfirm');

const history = ref<any[]>([]);

const loadHistory = async () => {
  try {
    history.value = await invoke('get_history');
  } catch (e) {
    console.error('Failed to load history:', e);
  }
};

const removeEntry = async (id: string) => {
  try {
    const ok = await invoke('delete_history_entry', { id });
    if (ok) {
      history.value = history.value.filter(e => e.id !== id);
    }
  } catch (e) {
    console.error('Delete failed:', e);
  }
};

const reflashAction = async (item: any) => {
  if (openConfirm) {
    const ok = await openConfirm('flash', item.path);
    if (ok) {
       // Confirmation handled by ConfirmSheet which triggers flash_boot_img
    }
  }
};

let interval: any;

onMounted(() => {
  loadHistory();
  // Poll history every 5 seconds
  interval = setInterval(loadHistory, 5000);
});

onUnmounted(() => {
  if (interval) clearInterval(interval);
});
</script>
