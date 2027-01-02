<script setup lang="ts">
defineProps<{ name: string }>();
const paths: Record<string, string> = {
  "info": "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 11v6m0-10h.01",
  "stop": "M6 6h12v12H6z",
  "gateway": "M3 3h7v7H3zM14 14h7v7h-7zM10 6.5h7.5V14M6.5 10v7.5H14",
  "box": "m12 3 9 5-9 5-9-5 9-5zm-9 5v9l9 5 9-5V8m-9 5v9",
  "activity": "M3 12h4l3-7 4 14 3-7h4",
  "network": "M4 3h5v5H4zM15 16h5v5h-5zM4 16h5v5H4zM6.5 8v4h11v4M6.5 12v4",
  "settings": "M4 7h16M4 17h16M8 4v6m8 4v6",
  "shield": "M12 3 4 6v6c0 5 4 8 8 10 4-2 8-5 8-10V6zM8 12l3 3 5-5",
  "storage": "M4 5c0-3 16-3 16 0s-16 3-16 0v14c0 3 16 3 16 0V5M4 12c0 3 16 3 16 0",
  "layers": "m12 3 10 5-10 5L2 8zm10 10-10 5-10-5m20 5-10 5-10-5",
  "refresh": "M20 11a8 8 0 0 0-14-5L3 9m0-5v5h5m-4 4a8 8 0 0 0 14 5l3-3m0 5v-5h-5",
  "console": "M3 5h18v14H3zM7 9l3 3-3 3m5 0h5",
  "version": "M12 2v20M5 8l7-6 7 6M5 16h14",
  "play": "M8 5v14l12-7z",
  "key": "M14 10a5 5 0 1 0-4 4l-6 6H2v-3l7-7m5-2h.01",
  "dashboard": "M3 3h8v8H3zM13 3h8v5h-8zM13 10h8v11h-8zM3 13h8v8H3z"
};
</script>
<template>
  <svg aria-hidden="true" class="plugin-icon" width="16" height="16" style="width:16px!important;height:16px!important;flex:none!important;display:inline-block!important;vertical-align:middle" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path :d="paths[name] || paths.settings" /></svg>
</template>
<style scoped>
.plugin-icon { display: inline-block; width: 16px; height: 16px; flex: none; vertical-align: middle; }
</style>
