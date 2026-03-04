<template>
  <!-- FASTBOOT TOOLS -->
  <div class="card c-teal">
    <div class="card-hdr">
      <div class="c-ico">🚀</div>
      <span class="c-title">{{ t('cardFastboot') }}</span>
    </div>
    <div class="c-div"></div>
    <div class="btn-stack" style="gap:4px">
      <button class="sbtn" @click="runFb('fastboot_reboot')"><span class="s-ico">📱</span> {{ t('fbRebootSys', 'System') }}</button>
      <button class="sbtn" @click="runFb('fastboot_reboot_bootloader')"><span class="s-ico">🔄</span> {{ t('fbRebootBootloader', 'Bootloader') }}</button>
      <button class="sbtn" @click="runFb('fastboot_reboot_recovery')"><span class="s-ico">⛑️</span> {{ t('fbRebootRecovery', 'Recovery') }}</button>
      <button class="sbtn" @click="runFb('fastboot_reboot_fastbootd')"><span class="s-ico">⚡</span> {{ t('fbRebootFastboot', 'FastbootD') }}</button>
    </div>
    <button class="sbtn danger mt-1" @click="triggerFrp">
      <span class="s-ico">⚠️</span> {{ t('fbEraseFrp', 'Erase FRP') }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { inject } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';

const { t } = useI18n();
const showToast = inject<any>('showToast');
const openConfirm = inject<any>('openConfirm');

const runFb = async (cmdName: string) => {
  if(showToast) showToast('🚀 ' + t('cardFastboot') + '...');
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

const triggerFrp = async () => {
  if (openConfirm) {
    const ok = await openConfirm('frp', '');
    if (ok) {
       runFb('fastboot_erase_frp');
    }
  }
};
</script>
