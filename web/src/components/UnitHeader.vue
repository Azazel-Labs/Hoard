<script setup lang="ts">
// Above the results while one unit is browsed: the unit's own page. Its name and what sort of thing it is, and its
// members by role, a skin's or variant's under its label; the results below are the same members, to work with as
// any others. Someone who edits can rename it, take a member out, or delete it (its members stay in the library).
import { computed, nextTick, ref, watch } from 'vue'
import { api, thumbUrl, type Unit, type UnitMember, type UnitRole } from '../api'
import { mayEdit } from '../auth'
import { t } from '../i18n'
import { confirmDialog, showError, showOk } from '../ui'
import { LABELED, UNIT_ROLES, roleName } from '../units'

const props = defineProps<{
  id: string
  /** Changes when its members may have: it's read again. */
  version: number
}>()
const emit = defineEmits<{ open: [id: string]; changed: []; renamed: [Unit]; gone: [] }>()

const editor = computed(() => mayEdit())
const unit = ref<Unit | null>(null)
async function load() {
  const id = props.id
  try {
    const got = await api.unit(id)
    if (props.id === id) unit.value = got
  } catch (e) {
    if (props.id === id) unit.value = null
    showError(t('unit-load-failed', { error: (e as Error).message }))
  }
}
watch(() => [props.id, props.version], load, { immediate: true })

/** The members by role, in role order; a skin's or variant's under its label. */
interface Group { key: string; role: UnitRole; label: string | null; members: UnitMember[] }
const groups = computed<Group[]>(() => {
  const out: Group[] = []
  for (const role of UNIT_ROLES) {
    const of = (unit.value?.members ?? []).filter((m) => m.role === role)
    if (!LABELED.includes(role)) {
      if (of.length) out.push({ key: role, role, label: null, members: of })
      continue
    }
    for (const label of [...new Set(of.map((m) => m.label))]) {
      out.push({ key: `${role}:${label ?? ''}`, role, label, members: of.filter((m) => m.label === label) })
    }
  }
  return out
})

const busy = ref(false)
async function remove(m: UnitMember) {
  const u = unit.value
  if (!u) return
  busy.value = true
  try {
    unit.value = await api.unitMembers(u.id, { remove: [m.asset_id] })
    showOk(t('unit-member-removed', { asset: m.name, name: u.name }), {
      label: t('asset-undo'),
      run: async () => {
        unit.value = await api.unitMembers(u.id, { add: [{ asset: m.asset_id, role: m.role, label: m.label }] })
        emit('changed')
      },
    })
    emit('changed')
  } catch (e) {
    showError(t('unit-change-failed', { error: (e as Error).message }))
  } finally {
    busy.value = false
  }
}

const renaming = ref(false)
const newName = ref('')
const nameBox = ref<HTMLInputElement | null>(null)
function startRename() {
  newName.value = unit.value?.name ?? ''
  renaming.value = true
  void nextTick(() => nameBox.value?.select())
}
async function rename() {
  const u = unit.value
  const name = newName.value.trim()
  if (!u || !name || name === u.name) {
    renaming.value = false
    return
  }
  busy.value = true
  try {
    unit.value = await api.updateUnit(u.id, { name })
    renaming.value = false
    emit('renamed', unit.value)
  } catch (e) {
    showError(t('unit-change-failed', { error: (e as Error).message }))
  } finally {
    busy.value = false
  }
}
function onNameKey(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    e.preventDefault()
    e.stopPropagation()
    renaming.value = false
  }
}

async function deleteUnit() {
  const u = unit.value
  if (!u) return
  const ok = await confirmDialog({
    title: t('unit-delete-title', { name: u.name }),
    body: t('unit-delete-body', { count: u.member_count }),
    confirm: t('unit-delete'),
    danger: true,
  })
  if (!ok) return
  try {
    await api.deleteUnit(u.id)
    showOk(t('unit-deleted', { name: u.name }))
    emit('gone')
  } catch (e) {
    showError(t('unit-change-failed', { error: (e as Error).message }))
  }
}
</script>

<template>
  <header v-if="unit" class="unitpage">
    <div class="titlerow">
      <form v-if="renaming" class="rename" @submit.prevent="rename">
        <label class="visually-hidden" for="unit-rename">{{ t('unit-rename-label') }}</label>
        <input id="unit-rename" ref="nameBox" v-model="newName" class="field" autocomplete="off" maxlength="80" @keydown="onNameKey" />
        <button class="btn primary small" type="submit" :disabled="busy">{{ t('asset-save') }}</button>
        <button class="btn ghost small" type="button" @click="renaming = false">{{ t('asset-cancel') }}</button>
      </form>
      <template v-else>
        <h2 class="name">{{ unit.name }}</h2>
        <span v-if="unit.kind" class="kind">{{ unit.kind }}</span>
        <span class="count">{{ t('unit-count', { count: unit.member_count }) }}</span>
        <button v-if="editor" type="button" class="linkbtn small" @click="startRename">{{ t('unit-rename') }}</button>
        <button v-if="editor" type="button" class="linkbtn small danger" @click="deleteUnit">{{ t('unit-delete') }}</button>
      </template>
    </div>
    <p v-if="unit.description" class="desc">{{ unit.description }}</p>
    <p v-if="!groups.length" class="hint">{{ t('unit-empty') }}</p>
    <div v-for="g in groups" :key="g.key" class="group">
      <h3>{{ roleName(g.role) }}<span v-if="g.label" class="label">{{ g.label }}</span></h3>
      <ul>
        <li v-for="m in g.members" :key="m.asset_id" :class="{ archived: m.archived }" :title="m.archived ? t('unit-member-archived') : undefined">
          <button type="button" class="member" @click="emit('open', m.asset_id)">
            <img v-if="m.has_thumb" :src="thumbUrl({ id: m.asset_id })" alt="" loading="lazy" />
            <span v-else class="noimg" aria-hidden="true" />
            <span class="mname">{{ m.name }}</span>
          </button>
          <button
            v-if="editor"
            type="button"
            class="x"
            :disabled="busy"
            :title="t('unit-member-remove', { asset: m.name, name: unit.name })"
            :aria-label="t('unit-member-remove', { asset: m.name, name: unit.name })"
            @click="remove(m)"
          >×</button>
        </li>
      </ul>
    </div>
  </header>
</template>

<style scoped>
.unitpage {
  display: grid; gap: 0.55rem;
  margin: 0 0 0.9rem; padding: 0.75rem 0.9rem;
  border: 1px solid var(--line); border-radius: 10px; background: var(--panel);
}
.titlerow { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.3rem 0.75rem; }
.name { margin: 0; font-size: var(--step-1, 1.15rem); font-weight: 600; overflow-wrap: anywhere; }
.kind { color: var(--muted); font-size: var(--step--1); }
.count { color: var(--muted); font-variant-numeric: tabular-nums; font-size: var(--step--1); }
.rename { display: flex; flex-wrap: wrap; gap: 0.4rem; align-items: center; }
.rename .field { width: auto; flex: 1 1 12rem; max-width: 22rem; }
.small { font-size: var(--step--1); }
.danger:hover { color: var(--danger, var(--accent)); }
.desc { margin: 0; line-height: 1.5; white-space: pre-line; }
.hint { margin: 0; color: var(--faint); font-size: var(--step--1); }
.group h3 {
  display: flex; align-items: baseline; gap: 0.45rem; margin: 0 0 0.3rem;
  font-size: var(--step--1); font-weight: 600; color: var(--muted); text-transform: none;
}
.label { padding: 0 0.4rem; border-radius: var(--r-chip); background: var(--raised); color: var(--text); font-weight: 500; }
.group ul { display: flex; flex-wrap: wrap; gap: 0.4rem; margin: 0; padding: 0; list-style: none; }
.group li { display: inline-flex; align-items: center; gap: 0.1rem; max-width: 16rem; }
.group li.archived { opacity: 0.5; }
.member {
  display: inline-flex; align-items: center; gap: 0.4rem; min-width: 0; padding: 0.2rem 0.5rem 0.2rem 0.2rem;
  border: 1px solid var(--line); border-radius: 8px; background: var(--raised); cursor: pointer; font: inherit;
  font-size: var(--step--1); color: var(--text);
}
.member:hover { border-color: var(--accent); }
.member img, .noimg { flex: none; width: 32px; height: 32px; border-radius: 5px; object-fit: cover; background: var(--panel); }
.mname { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.x {
  padding: 0 0.25rem; border: 0; border-radius: 4px; background: none; color: var(--faint); font: inherit; line-height: 1; cursor: pointer;
}
.x:hover { color: var(--danger, var(--accent)); background: color-mix(in srgb, var(--text) 6%, transparent); }
</style>
