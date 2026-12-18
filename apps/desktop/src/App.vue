<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { strings } from "@/i18n";

type AppInfo = {
  product: string;
  version: string;
  platform: string;
  arch: string;
};

const info = ref<AppInfo | null>(null);
const failure = ref("");
const text = strings;

function onKey(event: KeyboardEvent) {
  if (event.key === "Escape") {
    void getCurrentWindow().hide();
  }
}

onMounted(async () => {
  window.addEventListener("keydown", onKey);
  try {
    info.value = await invoke<AppInfo>("app_info");
  } catch (err) {
    failure.value = String(err);
  }
});

onUnmounted(() => {
  window.removeEventListener("keydown", onKey);
});
</script>

<template>
  <div class="bar">
    <span class="dot" />
    <span class="name">{{ text.app.name }}</span>
    <span v-if="info" class="meta">{{ info.version }} · {{ info.platform }} / {{ info.arch }}</span>
    <span v-else-if="failure" class="meta err" :title="failure">{{ text.bar.failed }}</span>
    <span v-else class="meta">{{ text.bar.connecting }}</span>
  </div>
</template>

<style>
:root {
  --bg: #14171c;
  --fg: #e7ecf2;
  --muted: #8b95a4;
  --brand: #2fb27c;
}

html,
body,
#app {
  height: 100%;
  margin: 0;
}

body {
  background: transparent;
  font-family:
    system-ui,
    -apple-system,
    "Segoe UI",
    "Microsoft YaHei",
    sans-serif;
  -webkit-user-select: none;
  user-select: none;
  cursor: default;
}
</style>

<style scoped>
.bar {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 40px;
  margin: 8px;
  padding: 0 14px;
  border-radius: 20px;
  background: rgba(20, 23, 28, 0.86);
  backdrop-filter: blur(16px) saturate(1.4);
  color: var(--fg);
  font-size: 13px;
}

.dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--brand);
  box-shadow: 0 0 8px var(--brand);
}

.name {
  font-weight: 600;
  letter-spacing: 0.02em;
}

.meta {
  color: var(--muted);
  font-size: 12px;
}

.err {
  color: #e06c6c;
}
</style>
