// One shared audio element for previewing sounds straight from the grid: starting a sound stops the previous
// one, like a sampler. Components read `player` reactively to show play state and progress.
import { reactive } from 'vue'
import { api, fileUrl, type Asset, type SongPart } from './api'
import { SongPlayback } from './songPlayback'

export const player = reactive({ id: '' as string, playing: false, progress: 0 })

let audio: HTMLAudioElement | null = null
let raf = 0
/** The song playing section by section, when it's one with no whole recording. */
let song: SongPlayback | null = null

function el(): HTMLAudioElement {
  if (audio) return audio
  audio = new Audio()
  audio.preload = 'none'
  audio.addEventListener('playing', () => (player.playing = true))
  audio.addEventListener('pause', () => (player.playing = false))
  audio.addEventListener('ended', () => {
    player.playing = false
    player.progress = 0
  })
  audio.addEventListener('error', () => stop())
  return audio
}

function tick() {
  if (song) {
    player.playing = song.state.playing
    player.progress = song.progress
  } else if (audio && audio.duration > 0) player.progress = audio.currentTime / audio.duration
  if (player.playing) raf = requestAnimationFrame(tick)
}

/** As much of an asset as it takes to play it. */
export type Playable = Pick<Asset, 'id' | 'kind' | 'ext' | 'meta'>

/** Play `asset`, or pause/resume it if it's the one already loaded. */
export function toggle(asset: Playable) {
  const a = el()
  if (player.id === asset.id) {
    if (song) {
      song.toggle()
      follow()
    } else if (asset.meta.song_lead && !a.src) {
      stop() // Still finding its sections.
    } else if (a.paused) void a.play().then(tick, () => stop())
    else a.pause()
    return
  }
  stop()
  player.id = asset.id
  if (asset.meta.song_lead) {
    a.removeAttribute('src')
    void toggleSong(asset)
  } else playFile(asset)
}

function follow() {
  cancelAnimationFrame(raf)
  tick()
}
function playFile(asset: Playable) {
  const a = el()
  a.src = playableUrl(asset) ?? fileUrl(asset)
  void a.play().then(follow, () => {
    // Another sound took its place: that one's playing.
    if (player.id === asset.id) stop()
  })
}
/** The whole song if there's a recording of it, or else its sections, once through. */
async function toggleSong(asset: Playable) {
  const parts = await api.asset(asset.id).then((a) => a.song?.parts ?? [], () => [])
  if (player.id !== asset.id || song || audio?.src) return
  if (!parts.length || parts.some((p) => !p.section)) return playFile(asset)
  song = new SongPlayback(parts, partUrl, () => stop(), false)
  song.toggle()
  follow()
}

export function stop() {
  audio?.pause()
  song?.dispose()
  song = null
  player.id = ''
  player.playing = false
  player.progress = 0
}

export const PLAYABLE = new Set(['wav', 'ogg', 'mp3', 'flac', 'opus', 'm4a', 'aac', 'webm'])

/** A source file recovered from inside the asset (the WAV in an Unreal SoundWave), if there is one. */
export const sourceExt = (a: Pick<Asset, 'meta'>) => (typeof a.meta.source_ext === 'string' ? a.meta.source_ext : null)
export const sourceUrl = (a: { id: string }, download = false) =>
  `/api/assets/${a.id}/derivative/source${download ? '?download=1' : ''}`

/** What the browser can play for this asset: the file itself, a rendering of it, or its recovered source. For a song,
 *  the part that stands for it. */
export function playableUrl(a: Playable): string | null {
  if (a.kind !== 'audio') return null
  const lead = a.meta.song_lead as { id: string; ext: string; preview?: string; source_ext?: string } | undefined
  if (lead) return playableUrl({ id: lead.id, kind: 'audio', ext: lead.ext, meta: { preview: lead.preview, source_ext: lead.source_ext } })
  if (PLAYABLE.has(a.ext)) return fileUrl(a)
  // MIDI and tracker modules: the server's rendering.
  if (a.meta.preview === 'mp3') return `/api/assets/${a.id}/derivative/preview`
  const src = sourceExt(a)
  return src && PLAYABLE.has(src) ? sourceUrl(a) : null
}
/** A part of a song, as the sound it is. */
export const partPlayable = (p: SongPart): Playable => ({ id: p.id, kind: 'audio', ext: p.ext, meta: { preview: p.preview, source_ext: p.source_ext } })
export const partUrl = (p: SongPart) => playableUrl(partPlayable(p))
export const canPreview = (a: Playable) => playableUrl(a) !== null
