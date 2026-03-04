<template>
  <div class="t-drawer" :class="{ 'open': isOpen }">
    <div class="t-hdr" @click="isOpen = !isOpen">
      <div class="t-hdr-left">
        <div class="c-ico">💻</div>
        <span class="c-title">Live Terminal Logs</span>
      </div>
      <div class="t-hdr-right">
        <button class="t-btn" @click.stop="clearLogs">Clear</button>
        <div class="t-toggle">{{ isOpen ? '▼' : '▲' }}</div>
      </div>
    </div>
    
    <div v-if="isOpen" class="term-content">
      <div class="c-div"></div>
      <div class="term-wrap" ref="terminalRef">
        <div v-for="(log, idx) in logs" :key="idx" class="t-line" :class="log.type">
          <span class="t-ts">[{{ log.time }}]</span>
          <span class="t-src">{{ log.src }}:</span>
          <span class="t-txt">{{ log.msg }}</span>
        </div>
        <div v-if="logs.length === 0" class="t-empty">Waiting for logs...</div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick } from 'vue';
import { listen } from '@tauri-apps/api/event';

const isOpen = ref(false);

interface Log {
  time: string;
  src: string;
  type: 'stdout' | 'stderr' | 'info';
  msg: string;
}

const logs = ref<Log[]>([]);
const terminalRef = ref<HTMLElement | null>(null);

const addLog = (src: string, payload: any) => {
  const log: Log = {
    time: new Date().toLocaleTimeString(),
    src,
    type: payload.type || 'info',
    msg: (payload && typeof payload === 'object') 
         ? (payload.line ?? payload.msg ?? JSON.stringify(payload))
         : String(payload)
  };

  if (!log.msg || log.msg.trim() === '') return;
  
  logs.value.push(log);
  if (logs.value.length > 500) logs.value.shift();
  
  nextTick(() => {
    if (terminalRef.value) {
      terminalRef.value.scrollTop = terminalRef.value.scrollHeight;
    }
  });
};

const clearLogs = () => {
  logs.value = [];
};

const unlisteners = ref<any[]>([]);

onMounted(async () => {
  const events = [
    { name: 'patch-log', src: 'PATCH' },
    { name: 'flash-log', src: 'FLASH' },
    { name: 'apk-log',   src: 'APK' },
    { name: 'adb-tool-log', src: 'ADB' },
    { name: 'fastboot-tool-log', src: 'FASTBOOT' },
    { name: 'terminal-log', src: 'SYSTEM' }
  ];

  for (const e of events) {
    const un = await listen(e.name, (event) => addLog(e.src, event.payload));
    unlisteners.value.push(un);
  }
  
  addLog('SYSTEM', { msg: 'Terminal ready. Multi-logger active.' });
});

onUnmounted(() => {
  unlisteners.value.forEach(u => u());
  unlisteners.value = [];
});
</script>

<style scoped>
.t-drawer {
  position: fixed;
  bottom: 0;
  left: 0;
  right: 0;
  background: var(--bg2);
  border-top: 1px solid var(--border);
  z-index: 100;
  transition: transform 0.3s var(--ease-out);
  display: flex;
  flex-direction: column;
  box-shadow: 0 -10px 30px rgba(0,0,0,0.5);
}

.t-drawer:not(.open) {
  transform: translateY(calc(100% - 36px));
}

.t-hdr {
  height: 36px;
  padding: 0 15px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  cursor: pointer;
  user-select: none;
}

.t-hdr:hover {
  background: rgba(255,255,255,0.03);
}

.t-hdr-left, .t-hdr-right {
  display: flex;
  align-items: center;
  gap: 8px;
}

.t-toggle {
  font-size: 10px;
  opacity: 0.5;
  margin-left: 10px;
}

.term-content {
  height: 200px;
  display: flex;
  flex-direction: column;
  padding: 0 15px 10px;
}

.term-wrap {
  flex: 1;
  background: rgba(0,0,0,0.3);
  border-radius: 8px;
  padding: 8px 12px;
  font-family: var(--mono);
  font-size: 10px;
  overflow-y: auto;
  gap: 2px;
  display: flex;
  flex-direction: column;
}

.t-line {
  display: flex;
  gap: 6px;
}

.t-ts { color: var(--text-3); flex-shrink: 0; }
.t-src { color: var(--violet); font-weight: 700; flex-shrink: 0; width: 45px; }

.stderr .t-txt { color: var(--red); }
.stdout .t-txt { color: var(--text-2); }
.info .t-txt { color: var(--blue); }

.t-empty {
  color: var(--text-3);
  text-align: center;
  margin: auto;
}

.t-btn {
  background: var(--violet-dim);
  border: 1px solid var(--border);
  color: var(--text-2);
  font-size: 9px;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  padding: 2px 8px;
  border-radius: 4px;
  cursor: pointer;
}
</style>
