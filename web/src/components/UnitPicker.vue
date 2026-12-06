<script setup lang="ts">
// "Add to unit" button with a small menu: the role it goes in as (with a label for a skin or variant), then an
// existing unit, or a new one by name. Picking a unit it's already in changes its role there.
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import type { Unit, UnitRef, UnitRole } from '../api'
import { t } from '../i18n'
import { LABELED, UNIT_ROLES, roleName } from '../units'

const props = defineProps<{
  units: Unit[]
  /** Units the asset is already in, shown checked with its role. */
  current?: UnitRef[]
  /** The role picked to start with. */
  role?: UnitRole
  label?: string
  busy?: boolean
  /** Open upward (for the selection bar at the bottom of the screen). */
  up?: boolean
}>()
const emit = defineEmits<{
  add: [id: string, role: UnitRole, label: string | null]
  create: [name: string, role: UnitRole, label: string | null]
}>()

const open = ref(false)
const draft = ref('')
const role = ref<UnitRole>(props.role ?? 'part')
const skin = ref('')
const root = ref<HTMLElement | null>(null)
const input = ref<HTMLInputElement | null>(null)
const query = computed(() => draft.value.trim().toLowerCase())
const shown = computed(() =>
  query.value ? props.units.filter((u) => u.name.toLowerCase().includes(query.value)) : props.units,
)
const exact = computed(() => props.units.some((u) => u.name.toLowerCase() === query.value))
const labeled = computed(() => LABELED.includes(role.value))
const skinLabel = () => (labeled.value ? skin.value.trim().toLowerCase() || null : null)
const inUnit = (u: Unit) => props.current?.find((c) => c.id === u.id)

function toggle() {
  open.value = !open.value
  if (open.value) {
    role.value = props.role ?? role.value
    nextTick(() => input.value?.focus())
  }
}
function pick(u: Unit) {
  emit('add', u.id, role.value, skinLabel())
  open.value = false
}
function create() {
  const name = draft.value.trim()
  if (!name) return
  const existing = props.units.find((u) => u.name.toLowerCase() === name.toLowerCase())
  if (existing) emit('add', existing.id, role.value, skinLabel())
  else emit('create', name, role.value, skinLabel())
  draft.value = ''
  open.value = false
}

function onDoc(e: MouseEvent) {
  if (root.value && !root.value.contains(e.target as Node)) open.value = false
}
function onEsc(e: KeyboardEvent) {
  if (e.key === 'Escape' && open.value) {
    e.stopPropagation()
    open.value = false
  }
}
watch(open, (o) => {
  if (o) {
    document.addEventListener('click', onDoc)
    document.addEventListener('keydown', onEsc, true)
  } else {
    document.removeEventListener('click', onDoc)
    document.removeEventListener('keydown', onEsc, true)
  }
})
onBeforeUnmount(() => {
  document.removeEventListener('click', onDoc)
  document.removeEventListener('keydown', onEsc, true)
})
</script>

<template>
  <div ref="root" class="picker">
    <button type="button" class="btn" :aria-expanded="open" :disabled="busy" @click="toggle">
      {{ label ?? t('units-add') }}
    </button>
    <Transition name="pop">
    <div v-if="open" class="menu" :class="{ up }" role="dialog" :aria-label="t('units-menu')">
      <div class="as">
        <label>
          <span>{{ t('units-role-label') }}</span>
          <select v-model="role" class="field">
            <option v-for="r in UNIT_ROLES" :key="r" :value="r">{{ roleName(r) }}</option>
          </select>
        </label>
        <label v-if="labeled">
          <span class="visually-hidden">{{ t('units-skin-label') }}</span>
          <input v-model="skin" class="field" :placeholder="t('units-skin-placeholder')" autocomplete="off" maxlength="60" />
        </label>
      </div>
      <form class="new" @submit.prevent="create">
        <label class="visually-hidden" for="unit-name">{{ t('units-find-label') }}</label>
        <input
          id="unit-name"
          ref="input"
          v-model="draft"
          class="field"
          :placeholder="t('units-find-placeholder')"
          autocomplete="off"
        />
        <button v-if="query && !exact" class="btn primary" type="submit">{{ t('units-create') }}</button>
      </form>
      <ul v-if="shown.length">
        <li v-for="u in shown" :key="u.id">
          <button type="button" role="menuitem" @click="pick(u)">
            <span class="tick" aria-hidden="true">{{ inUnit(u) ? '✓' : '' }}</span>
            <span class="cname">{{ u.name }}</span>
            <span v-if="inUnit(u)" class="n">{{ roleName(inUnit(u)!.role) }}</span>
            <span v-else class="n mono">{{ u.member_count }}</span>
          </button>
        </li>
      </ul>
      <p v-else-if="!query" class="empty">{{ t('units-empty') }}</p>
    </div>
    </Transition>
  </div>
</template>

<style scoped>
.picker { position: relative; display: inline-block; }
.menu {
  position: absolute; left: 0; top: calc(100% + 4px); z-index: 40; width: 18rem; padding: 0.4rem;
  background: var(--raised); border: 1px solid var(--line); border-radius: var(--r-tile);
  box-shadow: var(--elev-3); transform-origin: top left;
}
.menu.up { top: auto; bottom: calc(100% + 6px); transform-origin: bottom left; }
.as { display: flex; gap: 0.35rem; margin-bottom: 0.35rem; }
.as label { display: flex; align-items: center; gap: 0.35rem; flex: 1; min-width: 0; font-size: var(--step--1); color: var(--muted); }
.as .field, .new .field { padding: 0.35em 0.55em; font-size: var(--step--1); min-width: 0; }
.new { display: flex; gap: 0.35rem; }
ul { list-style: none; margin: 0.35rem 0 0; padding: 0; max-height: 15rem; overflow-y: auto; }
li button {
  display: grid; grid-template-columns: 1rem 1fr auto; gap: 0.4rem; align-items: center; width: 100%;
  padding: 0.4rem 0.45rem; border: 0; border-radius: var(--r-chip); background: none; cursor: pointer;
  text-align: left; font-size: var(--step--1); transition: background-color var(--dur-1);
}
li button:hover { background: var(--panel); }
.tick { color: var(--ok); font-weight: 700; }
.cname { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.n { color: var(--faint); font-size: 0.75rem; }
.empty { margin: 0.5rem 0.25rem 0.2rem; font-size: 0.78rem; color: var(--faint); }
</style>
