// A file of many takes has each as an animation of its own, kept beside it as `<file>@<take>.glb`. Browsing shows
// them as the first one, which stands for them all; searching words finds each.
import type { Asset } from './types/library'
import { filters } from './filters'
import { prefs } from './prefs'

/** The name of the file a take is from (`Clips/Rover@Run.glb` is `Rover`), if it's one of several. */
export function takeFile(a: Asset): string | null {
  if ((a.takes ?? 0) < 2) return null
  const file = a.path.slice(a.path.lastIndexOf('/') + 1)
  const at = file.lastIndexOf('@')
  return at > 0 ? file.slice(0, at) : null
}

/** Whether this take stands for its file's others in the grid: browsing, with supporting files hidden. */
export function standsForTakes(a: Asset): boolean {
  return takeFile(a) !== null && !prefs.showSupporting && !filters.q.trim()
}
