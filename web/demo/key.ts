// What a recorded request is filed under, the same for the recorder (scripts/demo-site.mts) and the demo's service
// worker (sw.ts): its path and its query in order, without the parameters that change nothing that comes back.

/** Cache-busting (`v`, the thumbnail's revision), how long to wait, and whether to save as a file. */
const IGNORED = new Set(['v', 'wait', 'download', '_'])

export function requestKey(url: URL): string {
  const pairs = [...url.searchParams].filter(([k]) => !IGNORED.has(k))
  pairs.sort(([a, av], [b, bv]) => (a < b ? -1 : a > b ? 1 : av < bv ? -1 : av > bv ? 1 : 0))
  const q = new URLSearchParams(pairs).toString()
  return q ? `${url.pathname}?${q}` : url.pathname
}

/** A recorded response: the file in demo/f/ holding its body, its content type and its status. */
export interface Recorded {
  f: string
  t: string
  s: number
}

/** demo/index.json: the library as the search emulation needs it. */
export interface DemoIndex {
  /** Every asset as a search lists it. */
  assets: DemoAsset[]
  /** "More like this" for each asset, as the server answered it: the ids, most alike first. */
  similar: Record<string, string[]>
  /** Assets that only support another (glTF buffers, .mtl files), which "hide supporting files" leaves out. */
  supporting: string[]
  /** When it was recorded, and from which Hoard. */
  recorded: string
  version: string
}

/** The fields of an asset the search emulation looks at; the rest is passed through as recorded. */
export interface DemoAsset {
  id: string
  pack_id: string
  pack_name: string
  name: string
  path: string
  kind: string
  category: string | null
  description: string | null
  source_description: string | null
  ai_description: string | null
  size: number
  tags: { tag: string }[]
  created_at: string
  updated_at: string
  reviewed_at?: string | null
  rating?: number | null
  palette?: { hex: string; share: number }[]
  meta?: Record<string, unknown>
  /** A take: how many its file has (the file's first by path stands for them all, browsing). */
  takes?: number
}
