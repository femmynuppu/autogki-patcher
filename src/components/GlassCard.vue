<template>
  <div class="glass-card rounded-glass bg-card border border-white/10 backdrop-blur-xl shadow-glass transition-all duration-300">
    <slot></slot>
  </div>
</template>

<style scoped>
.glass-card {
  backdrop-filter: blur(20px) saturate(180%);
}
.glass-card:hover {
  transform: scale(1.01);
  border-color: rgba(255, 255, 255, 0.20);
}
</style>

<script setup lang="ts">
// Props not strictly needed for base styled card anymore,
// but keeping script setup for standard component structure.
</script>
