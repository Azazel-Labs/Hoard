// Songs: music that comes in several files (an intro, a loop, an instrumental version, its drums alone), as one asset
// beside them. The part that stands for a song is its lead, which is what plays for it.
import type { Asset, SongPart, SongSection } from './types/library'
import { formatDuration } from './format'
import { t } from './i18n'

/** Every section a part can be, as they play. */
export const SONG_SECTIONS: readonly SongSection[] = ['intro', 'loop', 'part', 'transition', 'ending', 'outro', 'stinger']

export function isSongAsset(a: Asset): boolean {
  return a.ext === 'dynamicmusic' && typeof a.meta.song_parts === 'number'
}

/** A section's name, as a person reads it; none is the whole song. */
export function sectionName(section: SongSection | null): string {
  switch (section) {
    case 'intro': return t('song-section-intro')
    case 'loop': return t('song-section-loop')
    case 'part': return t('song-section-part')
    case 'transition': return t('song-section-transition')
    case 'ending': return t('song-section-ending')
    case 'outro': return t('song-section-outro')
    case 'stinger': return t('song-section-stinger')
    default: return t('song-section-whole')
  }
}

export const capital = (s: string) => s.charAt(0).toLocaleUpperCase() + s.slice(1)

/** Which part of its song a file is: "Loop 2 · Instrumental", "Drums", "Whole song". */
export function partLabel(p: Pick<SongPart, 'section' | 'number' | 'version' | 'layer'>): string {
  const words = [p.version, p.layer].filter((w): w is string => !!w).map(capital)
  if (p.section || !words.length) words.unshift(sectionName(p.section))
  if (p.number != null) words[0] += ` ${p.number}`
  return words.join(' · ')
}

/** "4 parts · 2:31" for a tile. */
export function songSummary(a: Asset): string {
  const parts = t('tile-parts', { count: Number(a.meta.song_parts) || 0 })
  return typeof a.meta.duration_secs === 'number' ? `${parts} · ${formatDuration(a.meta.duration_secs)}` : parts
}

/** The files an asset comes to, by id, with their sizes: its parts for a song, whose own file only lists them. */
const filesOf = (a: Asset) => (isSongAsset(a) && a.meta.song_files ? Object.entries(a.meta.song_files as Record<string, number>) : [[a.id, a.size] as const])
/** What assets' files come to, a part picked together with its song counted once. */
export const assetBytes = (...assets: Asset[]) => [...new Map(assets.flatMap(filesOf)).values()].reduce((n, size) => n + size, 0)
