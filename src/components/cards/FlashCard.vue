<template>
  <!-- FLASH BOOT -->
  <div class="card c-indigo">
    <div class="card-hdr">
      <div class="c-ico">⚡</div>
      <span class="c-title">{{ t('cardFlash', 'Flash Boot') }}</span>
    </div>
    <div class="c-div"></div>
    
    <div class="dz" style="flex:1" @click.stop="pickFile">
      <span class="dz-ico">⬆</span>
      <span class="dz-txt" :class="{'filled': !!bootPath}">{{ bootLabel }}</span>
    </div>
    
    <div class="prog-wrap" :class="{ 'show': isFlashing }" id="pf">
      <div class="prog-bar prog-v"></div>
    </div>
    
    <button class="btn btn-v" @click="showModal">
      ⚡ {{ t('flashBtn', 'Flash Sekarang') }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, inject } from 'vue';
import { open } from '@tauri-apps/plugin-dialog';
import { useI18n } from 'vue-i18n';

const { t } = useI18n();

const bootPath = ref('');
const isFlashing = ref(false);

const openConfirm = inject<any>('openConfirm');

const bootLabel = computed(() => bootPath.value ? formatFileName(bootPath.value) : t('dropzoneEmpty'));

const formatFileName = (path: string) => {
  if (!path) return '';
  const parts = path.split(/[/\\]/);
  return parts[parts.length - 1];
};

const pickFile = async () => {
  try {
    const selected = await open({
      title: t('openImgTitle'),
      multiple: false,
      filters: [{ name: 'Image', extensions: ['img'] }]
    });
    
    if (selected && typeof selected === 'string') {
      bootPath.value = selected;
    }
  } catch (err) {
    console.error("Failed to open dialog:", err);
  }
};

const showModal = () => {
  if (!bootPath.value) return;
  if (openConfirm) {
    // Pass the full path so ConfirmSheet can invoke it
    openConfirm('flash', bootPath.value);
  }
};
</script>
