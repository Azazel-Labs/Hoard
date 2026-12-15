// A model's import options: what its author set for it in a file beside it (Kiwicat's `crate.glb.import`), which the
// server sends as `meta.import_options`. Its `scale` is the size the model is used at, so the viewers draw it so.
import type { Asset } from './api'
import { formatNumber } from './i18n'

type Options = Record<string, unknown>

const optionsOf = (a: Asset): Options | null => {
  const o = a.meta?.import_options
  return o && typeof o === 'object' && !Array.isArray(o) ? (o as Options) : null
}

/** How much bigger the model is used than its file has it, along X, Y and Z; null for no scale (or one that isn't
 *  a positive number, or three), as the server reads it. */
export function importScale(a: Asset): [number, number, number] | null {
  const s = optionsOf(a)?.scale
  const ok = (n: unknown): n is number => typeof n === 'number' && Number.isFinite(n) && n > 0
  if (Array.isArray(s) && s.length === 3 && s.every(ok)) return [s[0], s[1], s[2]]
  return ok(s) ? [s, s, s] : null
}

/** The options as one line, by Kiwicat's own names (`scale 0.75, origin source, lod0.ratio 1`); null for none. */
export function importOptionsText(a: Asset): string | null {
  const o = optionsOf(a)
  if (!o) return null
  const parts: string[] = []
  const add = (key: string, v: unknown) => {
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      for (const [k, w] of Object.entries(v)) add(`${key}.${k}`, w)
    } else if (Array.isArray(v)) {
      parts.push(`${key} ${v.map((w) => (typeof w === 'number' ? formatNumber(w) : String(w))).join(' × ')}`)
    } else {
      parts.push(`${key} ${typeof v === 'number' ? formatNumber(v) : String(v)}`)
    }
  }
  // Kiwicat's usual options first, as an author sets them; anything else after, as the file has it.
  const first = ['scale', 'origin', 'doubleSided', 'lod0']
  for (const k of first) if (k in o) add(k, o[k])
  for (const [k, v] of Object.entries(o)) if (!first.includes(k)) add(k, v)
  return parts.length ? parts.join(', ') : null
}
