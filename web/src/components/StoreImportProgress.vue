<script setup lang="ts">
import type { FabStatus, StoreStatus } from '../api'
import { formatNumber, t } from '../i18n'
defineProps<{ status: FabStatus | StoreStatus }>()
function phase(value: string) {
  switch (value) {
    case 'catalog': case 'manifest': return t('store-phase-catalog')
    case 'inspect': return t('store-phase-inspect')
    case 'extract': return t('store-phase-extract')
    default: return t('store-phase-download')
  }
}
</script>
<template>
  <div v-if="status.enabled || status.running" role="status" aria-live="polite">
    <p>{{ status.current ?? t('upload-waiting') }}</p>
    <progress :value="status.total ? status.done : undefined" :max="Math.max(status.total, 1)" :aria-label="t('store-wizard-import')" />
    <span>{{ formatNumber(status.done) }} / {{ formatNumber(status.total) }}</span>
    <template v-if="status.progress && status.running">
      <p>{{ phase(status.progress.phase) }}</p>
      <p class="file">{{ status.progress.file }}</p>
      <p>{{ t('store-wizard-progress', { bytes: formatNumber(Math.floor(status.progress.bytes / 1024)), seconds: status.progress.elapsed, files: status.progress.files_done, total: status.progress.files_total }) }}</p>
    </template>
  </div>
  <p>{{ t('fab-counts', { imported: status.imported, skipped: status.skipped, failed: status.failed }) }}</p>
  <ul v-if="status.results?.some(r => r.state === 'failed')"><li v-for="item in status.results.filter(r => r.state === 'failed')" :key="item.id">{{ item.title }} — {{ t('store-wizard-failed') }}</li></ul>
</template>
<style scoped>
progress { width: min(25rem, 80%); margin-right: .6rem; }
.file { overflow-wrap: anywhere; opacity: .75; }
ul { max-height: 12rem; overflow: auto; }
</style>
