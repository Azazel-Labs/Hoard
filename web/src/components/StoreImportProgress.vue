<script setup lang="ts">
import type { FabStatus, StoreStatus } from '../api'
import { t } from '../i18n'
import { humanBytes } from '../format'
defineProps<{ status: FabStatus | StoreStatus }>()
function phase(value: string) {
  switch (value) {
    case 'catalog': case 'manifest': return t('store-phase-catalog')
    case 'inspect': case 'checksum': return t('store-phase-inspect')
    case 'extract': return t('store-phase-extract')
    case 'handoff': return t('activity-queued')
    default: return t('store-phase-download')
  }
}
function elapsed(seconds: number) {
  if (seconds < 60) return t('activity-seconds', { s: seconds })
  if (seconds < 3600) return t('activity-minutes', { min: Math.floor(seconds / 60) })
  return t('activity-hours', { h: Math.floor(seconds / 3600), min: Math.floor(seconds % 3600 / 60) })
}
</script>
<template>
  <div v-if="status.enabled || status.running || status.progress?.stopping" role="status" aria-live="polite">
    <p>{{ status.current ?? t('upload-waiting') }}</p>
    <progress :value="status.total ? status.done : undefined" :max="Math.max(status.total, 1)" :aria-label="t('store-wizard-import')" />
    <span>{{ t('store-import-items', { done: status.done, total: status.total }) }}</span>
    <template v-if="status.progress && (status.running || status.progress.stopping)">
      <p>{{ status.progress.stopping ? t('maintenance-stopping') : phase(status.progress.phase) }}</p>
      <p class="file">{{ status.progress.file }}</p>
      <p>{{ t('store-wizard-progress', { bytes: humanBytes(status.progress.bytes), seconds: elapsed(status.progress.elapsed), done: status.progress.files_done, total: status.progress.files_total }) }}</p>
    </template>
  </div>
  <p>{{ t('fab-counts', { imported: status.imported, skipped: status.skipped, failed: status.failed }) }}</p>
  <ul v-if="status.results?.some(r => r.state === 'failed')"><li v-for="item in status.results.filter(r => r.state === 'failed')" :key="item.id">{{ item.title }} — {{ item.problem || t('store-wizard-failed') }}</li></ul>
</template>
<style scoped>
progress { width: min(25rem, 80%); margin-right: .6rem; }
.file { overflow-wrap: anywhere; opacity: .75; }
ul { max-height: 12rem; overflow: auto; }
</style>
