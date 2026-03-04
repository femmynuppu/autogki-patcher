<template>
  <!-- LANG POPUP -->
  <div class="popup lang-popup" :class="{ 'open': isOpen }" id="l-pop">
    <div 
      v-for="lang in langs" 
      :key="lang.id"
      class="pop-item" 
      :class="{ 'active': activeLang === lang.id }"
      @click="setLang(lang)"
    >
      {{ lang.label }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { inject, ref, Ref } from 'vue';
import { useI18n } from 'vue-i18n';

const { t, locale } = useI18n();
const isOpen = inject<Ref<boolean>>('showLang', ref(false));
const showToast = inject<any>('showToast');
const changeLang = inject<(lang: string) => void>('changeLang');

const activeLang = ref(locale.value);
const langs = [
  { id: 'id', label: '🇮🇩 Indonesia' },
  { id: 'en', label: '🇺🇸 English' },
  { id: 'zh', label: '🇨🇳 中文' },
  { id: 'es', label: '🇪🇸 Español' }
];

const setLang = (lang: any) => {
  activeLang.value = lang.id;
  if (changeLang) changeLang(lang.id);
  if(showToast) {
    showToast(t('langChange', { lang: lang.label.split(' ')[1] }));
  }
  isOpen.value = false;
};
</script>
