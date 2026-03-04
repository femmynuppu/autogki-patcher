<template>
  <!-- ADB TOOLS -->
  <div class="card c-purple">
    <div class="card-hdr">
      <div class="c-ico">🔌</div>
      <span class="c-title">{{ t('cardAdb') }}</span>
    </div>
    <div class="c-div"></div>
    <div class="btn-stack">
      <button class="sbtn" @click="runAdb('adb_reboot')">
        <span class="s-ico">📱</span> {{ t('fbRebootSys', 'Reboot System') }}
      </button>
      <button class="sbtn" @click="runAdb('adb_reboot_recovery')">
        <span class="s-ico">⛑️</span> {{ t('adbRebootRecovery', 'Reboot Recovery') }}
      </button>
      <button class="sbtn" @click="runAdb('adb_reboot_fastbootd')">
        <span class="s-ico">⚡</span> {{ t('adbRebootFastboot', 'Reboot Fastbootd') }}
      </button>
      <button class="sbtn" @click="runAdb('adb_reboot_bootloader')">
        <span class="s-ico">🔌</span> {{ t('adbRebootBootloader', 'Reboot Bootloader') }}
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { inject } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';

const { t } = useI18n();
const showToast = inject<any>('showToast');

const runAdb = async (cmdName: string) => {
  if(showToast) showToast('🔌 ' + t('cardAdb') + '...');
  try {
    const res: any = await invoke(cmdName);
    if (res.success) {
      if(showToast) showToast('✅ Success');
    } else {
      if(showToast) showToast('❌ Error: ' + res.error);
    }
  } catch (e) {
    if(showToast) showToast('❌ Command failed: ' + e);
  }
};
</script>
