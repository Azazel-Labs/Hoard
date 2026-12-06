<script setup lang="ts">
// What agents and people learned about an asset while using it (an agent writes them over MCP with add_observation):
// per key and scope, the latest value and how many said the same or otherwise, and under it every observation with
// who wrote it, its note and evidence. Someone who edits can retract a wrong one, or make one the asset's own field.
// Shown only when there are any.
import { computed, ref, watch } from 'vue'
import { api, type Asset, type Observation, type ObservationSummary } from '../api'
import { formatDate, t } from '../i18n'
import { showError, showOk } from '../ui'

const props = defineProps<{ asset: Asset; editor: boolean }>()
const emit = defineEmits<{ updated: [Asset] }>()

const summary = ref<ObservationSummary[]>([])
const observations = ref<Observation[]>([])
const busy = ref<number | null>(null)

async function load() {
  const id = props.asset.id
  try {
    const got = await api.observations(id)
    if (props.asset.id !== id) return
    summary.value = got.summary
    observations.value = got.observations
  } catch (e) {
    showError(t('observations-load-failed', { error: (e as Error).message }))
  }
}
watch(
  () => props.asset.id,
  () => {
    summary.value = []
    observations.value = []
    void load()
  },
  { immediate: true },
)

const shown = computed(() => observations.value.length > 0)

/** A value as a line of text: text as it is, anything else as its JSON. */
const text = (v: unknown) => (typeof v === 'string' ? v : JSON.stringify(v))

function byWhom(o: Observation): string {
  if (!o.who) return t('history-by-someone')
  if (o.source === 'app') return t('history-by-app', { who: o.who })
  if (o.source === 'mcp') return t('history-by-assistant', { who: o.who })
  return o.who
}
function when(at: string): string {
  const d = new Date(at)
  return Number.isNaN(d.getTime()) ? at : formatDate(d, { dateStyle: 'medium', timeStyle: 'short' })
}

async function retract(o: Observation) {
  busy.value = o.id
  try {
    await api.retractObservation(props.asset.id, o.id)
    await load()
  } catch (e) {
    showError(t('observations-failed', { error: (e as Error).message }))
  } finally {
    busy.value = null
  }
}
async function promote(o: Observation) {
  busy.value = o.id
  try {
    emit('updated', await api.promoteObservation(props.asset.id, o.id))
    showOk(t('observations-promoted', { key: o.key, value: text(o.value) }))
  } catch (e) {
    showError(t('observations-failed', { error: (e as Error).message }))
  } finally {
    busy.value = null
  }
}
</script>

<template>
  <section v-if="shown" class="observations">
    <h3>{{ t('observations-heading') }}</h3>
    <p class="note">{{ t('observations-what') }}</p>
    <dl class="known">
      <template v-for="s in summary" :key="`${s.key}\u0000${s.scope}`">
        <dt>
          <span class="mono">{{ s.key }}</span>
          <span class="scope">{{ s.scope || t('observations-everywhere') }}</span>
        </dt>
        <dd>
          <span class="value mono">{{ text(s.value) }}</span>
          <span class="count">{{ t('observations-agree', { count: s.agree }) }}</span>
          <span v-if="s.disagree" class="count against">{{ t('observations-disagree', { count: s.disagree }) }}</span>
          <span v-if="s.others?.length" class="others">
            {{ t('observations-others', { values: s.others.map((o) => text(o.value)).join(', ') }) }}
          </span>
        </dd>
      </template>
    </dl>
    <details>
      <summary>{{ t('observations-all', { count: observations.length }) }}</summary>
      <ol class="list">
        <li v-for="o in observations" :key="o.id" :class="{ retracted: o.retracted_at }">
          <p class="by">
            <span class="who">{{ byWhom(o) }}</span>
            <time :datetime="o.at">{{ when(o.at) }}</time>
            <span v-if="o.retracted_at" class="tag">{{ t('observations-retracted') }}</span>
          </p>
          <p class="said">
            <span class="mono">{{ o.key }}</span>
            <span v-if="o.scope" class="scope">{{ o.scope }}</span>
            <span class="mono value">{{ text(o.value) }}</span>
          </p>
          <p v-if="o.note" class="text">{{ o.note }}</p>
          <p v-if="o.evidence" class="text evidence"><span>{{ t('observations-evidence') }}</span> {{ o.evidence }}</p>
          <p v-if="editor && !o.retracted_at" class="acts">
            <button
              type="button"
              class="linkish small"
              :disabled="busy !== null"
              :title="t('observations-promote-title', { key: o.key })"
              @click="promote(o)"
            >{{ t('observations-promote') }}</button>
            <button
              type="button"
              class="linkish small"
              :disabled="busy !== null"
              :title="t('observations-retract-title')"
              @click="retract(o)"
            >{{ t('observations-retract') }}</button>
          </p>
        </li>
      </ol>
    </details>
  </section>
</template>

<style scoped src="./detailSection.css"></style>
<style scoped>
.note { margin: 0 0 0.5rem; color: var(--faint); font-size: var(--step--1); }
.known { display: grid; grid-template-columns: max-content 1fr; gap: 0.3rem 0.8rem; margin: 0 0 0.5rem; font-size: var(--step--1); }
.known dt { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.4rem; }
.known dd { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.2rem 0.6rem; margin: 0; min-width: 0; }
.value { overflow-wrap: anywhere; color: var(--text); }
.scope { padding: 0 0.35rem; border: 1px solid var(--line); border-radius: 999px; color: var(--muted); font-size: 0.9em; }
.count { color: var(--muted); }
.against, .others { color: var(--faint); }
summary { cursor: pointer; color: var(--muted); font-size: var(--step--1); }
.list { display: grid; gap: 0.6rem; max-height: 24rem; overflow-y: auto; margin: 0.5rem 0 0; padding: 0; list-style: none; font-size: var(--step--1); }
.list li { padding-left: 0.7rem; border-left: 2px solid var(--line); }
.list p { margin: 0; }
.retracted .said, .retracted .text { color: var(--faint); text-decoration: line-through; }
.by { display: flex; flex-wrap: wrap; gap: 0.2rem 0.6rem; color: var(--muted); }
.who { font-weight: 600; color: var(--text); }
time { color: var(--faint); font-variant-numeric: tabular-nums; }
.said { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.4rem; }
.text { overflow-wrap: anywhere; color: var(--muted); }
.evidence span { color: var(--faint); }
.acts { display: flex; gap: 0.8rem; }
.tag { color: var(--faint); }
</style>
