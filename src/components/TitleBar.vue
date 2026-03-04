<template>
  <!-- Titlebar -->
  <div class="titlebar" @mousedown="startDrag">
    <div class="tb-controls">
      <div class="tb-btn tb-min" @click="minimizeWindow"></div>
      <div class="tb-btn tb-max" @click="maximizeWindow"></div>
      <div class="tb-btn tb-close" @click="closeWindow"></div>
    </div>
  </div>

  <!-- Header -->
  <header class="header">
    <div class="header-left">
      <div class="app-icon">⚙</div>
      <div>
        <div class="app-title">{{ $t('title') }}</div>
        <div class="app-sub">{{ $t('subtitle') }}</div>
      </div>
    </div>
    <div class="header-right">
      <div class="device-pill">
        <div class="device-dot"></div>
        <span class="device-name">{{ deviceName }}</span>
        <span class="device-mode" v-if="deviceMode">{{ deviceMode }}</span>
      </div>
      <div class="hdr-btn" @click.stop="toggleLang" :title="$t('language')">🌐</div>
      <div class="hdr-btn" id="themeBtn" @click.stop="toggleTheme" :title="isDarkMode ? $t('themeDark') : $t('themeLight')">
        {{ isDarkMode ? '🌙' : '☀️' }}
      </div>
      <div class="hdr-btn" @click.stop="toggleSettings" :title="$t('settings')">⚙️</div>
    </div>
  </header>
  
  <SettingsPopup />
  <LangPopup />
</template>

<script setup lang="ts">
import { ref, provide, onMounted, onUnmounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useI18n } from 'vue-i18n';
import SettingsPopup from './SettingsPopup.vue';
import LangPopup from './LangPopup.vue';

// Popup state
const showSettings = ref(false);
const showLang = ref(false);

provide('showSettings', showSettings);
provide('showLang', showLang);

const toggleSettings = () => {
  showSettings.value = !showSettings.value;
  showLang.value = false;
};

const toggleLang = () => {
  showLang.value = !showLang.value;
  showSettings.value = false;
};

const isDarkMode = ref(true);

const toggleTheme = async () => {
  isDarkMode.value = !isDarkMode.value;
  const isDark = isDarkMode.value;
  
  applyTheme(isDark);
  
  // Save to backend
  try {
    const settings: any = await invoke('get_settings');
    settings.theme = isDark ? 'dark' : 'light';
    await invoke('save_settings', { settings });
  } catch (e) { console.error(e); }

  showToast(!isDark ? '☀️ Light mode' : '🌙 Dark mode');
};

const applyTheme = (isDark: boolean) => {
  const lightVars = {
    '--bg':'#f0eeff','--bg2':'#e8e4ff','--surface':'rgba(99,102,241,0.08)',
    '--surface-2':'rgba(99,102,241,0.13)','--border':'rgba(99,102,241,0.18)',
    '--border-hover':'rgba(99,102,241,0.4)','--text':'#1a1040',
    '--text-2':'rgba(26,16,64,0.65)','--text-3':'rgba(26,16,64,0.38)'
  };
  const darkVars = {
    '--bg':'#08070f','--bg2':'#0d0b18','--surface':'rgba(138,110,255,0.06)',
    '--surface-2':'rgba(138,110,255,0.1)','--border':'rgba(138,110,255,0.14)',
    '--border-hover':'rgba(138,110,255,0.32)','--text':'#EDE9FF',
    '--text-2':'rgba(237,233,255,0.6)','--text-3':'rgba(237,233,255,0.32)'
  };
  
  const vars = !isDark ? lightVars : darkVars;
  Object.entries(vars).forEach(([k,v]) => document.documentElement.style.setProperty(k, v));
  document.body.style.background = !isDark ? '#f0eeff' : '#08070f';
}

const { locale } = useI18n();

const changeLang = async (lang: string) => {
  locale.value = lang;
  try {
    const settings: any = await invoke('get_settings');
    settings.language = lang;
    await invoke('save_settings', { settings });
  } catch (e) { console.error(e); }
}

provide('changeLang', changeLang);

const showToast = (msg: string) => {
  const wrap = document.getElementById('toasts');
  if(!wrap) return;
  const t = document.createElement('div');
  t.className = 'toast';
  t.textContent = msg;
  wrap.appendChild(t);
  setTimeout(() => {
    t.classList.add('out');
    setTimeout(() => t.remove(), 350);
  }, 3000);
};

// Expose toast globally for other components to dispatch
provide('showToast', showToast);

import { getCurrentWindow } from '@tauri-apps/api/window';

// Window IPC
const startDrag = (e: MouseEvent) => {
  const target = e.target as HTMLElement;
  if (!target.closest('.tb-btn') && !target.closest('input')) {
    getCurrentWindow().startDragging().catch(console.error);
  }
};
const minimizeWindow = async () => await invoke('minimize_window').catch(console.error);
const maximizeWindow = async () => await invoke('toggle_maximize').catch(console.error);
const closeWindow = async () => await invoke('close_window').catch(console.error);

const clickOutsideHandler = (e: MouseEvent) => {
  const target = e.target as HTMLElement;
  if (!target.closest('.popup') && !target.closest('.hdr-btn')) {
    showSettings.value = false;
    showLang.value = false;
  }
};

const deviceName = ref('No Device');
const deviceMode = ref('');

let unlistenDeviceStatus: () => void;

const updateDeviceStatus = (status: any) => {
  if (status.adb_connected || status.fastboot_connected) {
    // If adb is connected and device_name is empty, fallback to serial or generic
    const name = status.device_name?.trim() || status.serial?.trim() || 'Unknown Device';
    deviceName.value = name;
    deviceMode.value = status.mode;
  } else {
    deviceName.value = 'No Device';
    deviceMode.value = '';
  }
};

onMounted(async () => {
  window.addEventListener('click', clickOutsideHandler);
  
  // Load initial settings
  try {
    const settings: any = await invoke('get_settings');
    locale.value = settings.language;
    isDarkMode.value = settings.theme === 'dark';
    applyTheme(isDarkMode.value);
  } catch (e) { console.error('Load settings failed:', e); }

  try {
    const status = await invoke('get_device_status');
    updateDeviceStatus(status);
  } catch (e) {
    console.error(e);
  }
  
  try {
    unlistenDeviceStatus = await listen('device-status', (event) => {
      updateDeviceStatus(event.payload);
    });
  } catch(e) { console.error(e); }
});

onUnmounted(() => {
  window.removeEventListener('click', clickOutsideHandler);
  if (unlistenDeviceStatus) unlistenDeviceStatus();
});
</script>
