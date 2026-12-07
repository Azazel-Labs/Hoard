// Playing a song from its parts: sections one after another with no gap (the intro, the loop for as long as it's
// wanted, the ending), and from one version to another without losing the place.
//
// Sections are decoded whole and put on the audio clock, so one starts on the very sample the last ended. Whole songs
// (and very long sections) stream instead: minutes of decoded sound take hundreds of megabytes, and nothing has to
// start right at their end.
import { reactive } from 'vue'
import type { SongPart } from './types/library'

/** Longest section decoded whole, in seconds. */
const DECODE_SECS = 240
/** Decoded sections kept at hand, in seconds of sound. */
const KEEP_SECS = 480
/** One version into another, and in or out of the middle of a sound, without a click. */
const FADE = 0.025

const ORDER = [null, 'intro', 'loop', 'part', 'transition', 'ending', 'outro', 'stinger'] as const

/** A place in the song, and the versions of it there are. */
export interface Section {
  key: string
  section: SongPart['section']
  number: number | null
  parts: SongPart[]
}

/** What a part's version and layer say, word by word. */
const words = (p: SongPart) =>
  [...(p.version?.split(',') ?? []), p.layer ?? ''].map((w) => w.trim().toLowerCase()).filter(Boolean)

/** What sets a part apart from the others of its section: nothing for the song as it is. */
export function flavorOf(s: Section, p: SongPart): string[] {
  return words(p).filter((w) => s.parts.length < 2 || !s.parts.every((o) => words(o).includes(w)))
}

/** A song's sections as they play, the whole song first. */
export function sectionsOf(parts: SongPart[]): Section[] {
  const by = new Map<string, Section>()
  for (const p of parts) {
    const key = `${p.section ?? ''}:${p.number ?? ''}`
    const s = by.get(key)
    if (s) s.parts.push(p)
    else by.set(key, { key, section: p.section, number: p.number, parts: [p] })
  }
  const all = [...by.values()].sort(
    (a, b) => ORDER.indexOf(a.section) - ORDER.indexOf(b.section) || (a.number ?? 0) - (b.number ?? 0),
  )
  // The song as it is before its versions.
  for (const s of all) s.parts.sort((a, b) => flavorOf(s, a).length - flavorOf(s, b).length)
  return all
}

/** The part of a section nearest to the version being listened to. */
function nearest(s: Section, flavor: string[]): SongPart {
  const score = (p: SongPart) => flavorOf(s, p).reduce((n, w) => n + (flavor.includes(w) ? 2 : -1), 0)
  return s.parts.reduce((best, p) => (score(p) > score(best) ? p : best))
}

const ends = (s: Section) => s.section === 'ending' || s.section === 'outro'

/** How far ahead the same moment is in `to`. Versions as long as each other whose recordings were matched at
 *  different places (a chorus that comes twice) line up from their starts. */
function shift(from: SongPart, to: SongPart): number {
  const by = (from.offset_secs ?? 0) - (to.offset_secs ?? 0)
  const alike = from.secs != null && to.secs != null && Math.abs(from.secs - to.secs) < 0.1
  return alike && Math.abs(by) > 1 ? 0 : by
}

/** One part sounding, or about to. */
interface Voice {
  part: SongPart
  at: () => number
  /** When it ends on the audio clock, for a decoded one. */
  end: number | null
  begins: number
  stop: (fade: boolean) => void
}

export interface SongState {
  /** The part that's playing, or would. */
  part: string
  /** One on its way that isn't sounding yet. */
  loading: string
  playing: boolean
  /** Seconds into the part. */
  pos: number
  /** A loop goes round until told otherwise. */
  keep: boolean
  /** Told otherwise: on to the next section when this pass ends. */
  leaving: boolean
  /** The version being listened to, for the sections to come. */
  flavor: string[]
}

export class SongPlayback {
  readonly sections: Section[]
  /** The sections in the runs that play back to back; the whole song is one by itself. */
  readonly runs: Section[][] = []
  readonly state: SongState
  private readonly parts: Map<string, SongPart>
  private readonly url: (p: SongPart) => string | null
  private readonly failed: (e: Error) => void
  private ctx: AudioContext | null = null
  private current: Voice | null = null
  private queued: Voice | null = null
  private readonly decoded = new Map<string, Promise<AudioBuffer>>()
  private readonly streams = new Map<string, { el: HTMLAudioElement; gain: GainNode }>()
  private readonly gone = new AbortController()
  /** Raised with everything that's started, so what was still loading for an earlier one is dropped. */
  private turn = 0
  private frame = 0

  constructor(
    parts: SongPart[],
    url: (p: SongPart) => string | null,
    failed: (e: Error) => void,
    keep = true,
  ) {
    this.url = url
    this.failed = failed
    const playable = parts.filter((p) => url(p))
    this.sections = sectionsOf(playable)
    this.parts = new Map(playable.map((p) => [p.id, p]))
    const first = this.sections[0]?.parts[0]
    this.state = reactive({ part: first?.id ?? '', loading: '', playing: false, pos: 0, keep, leaving: false, flavor: [] })
    const left = new Set(this.sections)
    for (const first of this.sections) {
      const run: Section[] = []
      for (let s: Section | undefined = first; s && left.delete(s); s = this.after(s)) run.push(s)
      if (run.length) this.runs.push(run)
    }
  }

  get part(): SongPart | undefined {
    return this.parts.get(this.state.part)
  }
  get section(): Section | undefined {
    return this.sectionOf(this.state.part)
  }
  /** The section after this one, if the song goes on. */
  get next(): Section | undefined {
    return this.section && this.after(this.section)
  }

  /** The run being listened to. */
  get run(): Section[] {
    return this.runs.find((r) => r.includes(this.section!)) ?? []
  }
  /** The part that plays for a section: what's playing, or the nearest to its version. */
  partOf(s: Section): SongPart {
    return s === this.section ? this.part! : nearest(s, this.state.flavor)
  }

  private sectionOf(id: string) {
    return this.sections.find((s) => s.parts.some((p) => p.id === id))
  }
  private after(s: Section): Section | undefined {
    if (!s.section || s.section === 'stinger' || ends(s)) return undefined
    const later = this.sections.slice(this.sections.indexOf(s) + 1)
    // The parts of a song that has its loop whole are that loop in pieces: they play by themselves, not after it.
    const pieces = this.sections.some((o) => o.section === 'loop') && this.sections.some((o) => o.section === 'part')
    const n = pieces && s.section !== 'part' ? later.find((o) => o.section !== 'part') : later[0]
    if (pieces && s.section === 'part' && n?.section !== 'part') return undefined
    return n?.section === 'stinger' ? undefined : n
  }
  /** What sounds when `p` is over. */
  private following(p: SongPart): SongPart | undefined {
    const s = this.sectionOf(p.id)!
    if (s.section === 'loop' && this.state.keep && !this.state.leaving) return p
    const n = this.after(s)
    return n && nearest(n, this.state.flavor)
  }

  /** How far along it is, played through once. */
  get progress(): number {
    let total = 0
    let done = 0
    let s: Section | undefined = this.sections[0]
    while (s) {
      const p = nearest(s, this.state.flavor)
      if (s === this.section) done = total + this.state.pos
      total += p.secs ?? 0
      s = this.after(s)
    }
    return total ? Math.min(1, done / total) : 0
  }

  // ---------------------------------------------------------------- what a person does

  toggle() {
    if (this.state.playing) this.pause()
    else if (this.part) void this.begin(this.part, this.state.pos)
  }
  pause() {
    this.turn++
    if (this.current) this.state.pos = this.current.at()
    this.silence()
    this.state.playing = false
    this.state.loading = ''
  }
  /** To pos seconds into a section, the one that's playing unless another is given. */
  seek(pos: number, to = this.section) {
    const part = to && this.partOf(to)
    if (to !== this.section) this.state.leaving = false
    const secs = part?.secs
    pos = Math.max(0, secs ? Math.min(pos, secs - 0.02) : pos)
    if (part && this.state.playing) void this.begin(part, pos)
    else {
      this.state.pos = pos
      if (part) this.state.part = part.id
    }
  }
  /** Play a section from its start, in the version being listened to. */
  play(s: Section) {
    this.state.leaving = false
    void this.begin(nearest(s, this.state.flavor), 0)
  }
  /** Another version of the same section, from the same moment. */
  choose(p: SongPart) {
    const s = this.sectionOf(p.id)!
    this.state.flavor = flavorOf(s, p)
    const from = this.part
    if (!from || p.id === from.id) {
      // Back to the one that's sounding: the other isn't wanted any more.
      if (this.state.loading && this.current) {
        this.turn++
        this.state.loading = ''
      }
      void this.plan()
      return
    }
    if (this.state.playing) {
      void this.begin(p, null)
      void this.plan()
    } else {
      this.state.pos = this.moment(from, p, this.state.pos)
      this.state.part = p.id
    }
  }
  setKeep(on: boolean) {
    this.state.keep = on
    this.state.leaving = false
    void this.plan()
  }
  /** On to the next section when this pass ends, or not after all. */
  setLeaving(on: boolean) {
    this.state.leaving = on
    void this.plan()
  }
  dispose() {
    this.pause()
    this.gone.abort()
    for (const { el } of this.streams.values()) {
      el.pause()
      el.onerror = null
      el.removeAttribute('src')
      el.load() // Or it goes on downloading.
    }
    this.streams.clear()
    this.decoded.clear()
    void this.ctx?.close()
    this.ctx = null
  }

  // ---------------------------------------------------------------- sound

  private moment(from: SongPart, to: SongPart, pos: number): number {
    const at = pos + shift(from, to)
    // A shorter cut that doesn't have this moment starts at its start.
    return at < 0 || (to.secs != null && at >= to.secs - 0.05) ? 0 : at
  }

  private silence() {
    this.queued?.stop(false)
    this.current?.stop(true)
    this.queued = this.current = null
    cancelAnimationFrame(this.frame)
  }

  /** Sound `part` from `pos`, or from the moment that's sounding now when there's none given. */
  private async begin(part: SongPart, pos: number | null) {
    const turn = ++this.turn
    const st = this.state
    const ctx = (this.ctx ??= new AudioContext())
    st.playing = true
    st.loading = part.id
    const follow = pos === null && !!this.current
    if (!follow) {
      const was = this.part
      const start = pos ?? (was ? this.moment(was, part, st.pos) : 0)
      this.silence()
      st.part = part.id
      st.pos = pos = start
    }
    // Where in it to be at `when` on the audio clock. What's sounding may have gone round to its next pass since.
    const at = (when: number) => {
      const old = this.current
      return follow && old ? this.moment(old.part, part, old.at() + when - ctx.currentTime) : (pos ?? 0)
    }
    try {
      // Within the click, or the browser won't let it sound.
      const ready = ctx.resume()
      let voice: Voice
      if (this.streamed(part)) {
        await ready
        const v = await this.stream(part, at, follow, () => turn === this.turn)
        if (!v) return
        voice = v
      } else {
        const buffer = await this.decode(part)
        await ready
        if (turn !== this.turn) return
        const when = ctx.currentTime + 0.01
        voice = this.sound(part, buffer, when, at(when), true)
      }
      this.queued?.stop(false)
      this.queued = null
      this.current?.stop(true)
      this.current = voice
      st.part = part.id
      st.loading = ''
      this.follow()
      void this.plan()
    } catch (e) {
      if (turn !== this.turn) return
      // What was sounding goes on.
      st.loading = ''
      if (!follow) this.pause()
      this.failed(e as Error)
    }
  }

  private streamed(p: SongPart) {
    return !p.section || (p.secs ?? Infinity) > DECODE_SECS
  }

  private decode(p: SongPart): Promise<AudioBuffer> {
    let d = this.decoded.get(p.id)
    if (d) this.decoded.delete(p.id)
    else {
      d = fetch(this.url(p)!, { signal: this.gone.signal }).then(async (r) => {
        if (!r.ok) throw new Error(`${r.status} ${r.statusText}`)
        return this.ctx!.decodeAudioData(await r.arrayBuffer())
      })
      d.catch(() => this.decoded.delete(p.id))
    }
    // Last in is last out.
    this.decoded.set(p.id, d)
    let secs = 0
    for (const id of [...this.decoded.keys()].reverse()) {
      secs += this.parts.get(id)?.secs ?? 0
      if (secs > KEEP_SECS && id !== p.id) this.decoded.delete(id)
    }
    return d
  }

  /** A decoded part on the clock, from `pos` at `when`. */
  private sound(part: SongPart, buffer: AudioBuffer, when: number, pos: number, fadeIn: boolean): Voice {
    const ctx = this.ctx!
    const gain = ctx.createGain()
    gain.connect(ctx.destination)
    if (fadeIn && (pos > 0 || this.current)) {
      gain.gain.setValueAtTime(0, when)
      gain.gain.linearRampToValueAtTime(1, when + FADE)
    }
    const src = ctx.createBufferSource()
    src.buffer = buffer
    src.connect(gain)
    pos = Math.min(pos, buffer.duration)
    src.start(when, pos)
    const voice: Voice = {
      part,
      begins: when,
      end: when + buffer.duration - pos,
      at: () => Math.min(buffer.duration, pos + Math.max(0, ctx.currentTime - when)),
      stop: (fade) => {
        src.onended = () => gain.disconnect()
        if (!fade || ctx.currentTime < when) return src.stop()
        gain.gain.cancelScheduledValues(0)
        // What takes over starts a hundredth of a second from now.
        gain.gain.setValueAtTime(gain.gain.value, ctx.currentTime + 0.01)
        gain.gain.linearRampToValueAtTime(0, ctx.currentTime + 0.01 + FADE)
        src.stop(ctx.currentTime + 0.02 + FADE)
      },
    }
    src.onended = () => {
      gain.disconnect()
      this.over(voice)
    }
    return voice
  }

  /** A streamed part. With `follow` it's brought in step with what's sounding before it's heard. */
  private async stream(part: SongPart, at: (when: number) => number, follow: boolean, wanted: () => boolean): Promise<Voice | null> {
    const ctx = this.ctx!
    let s = this.streams.get(part.id)
    if (!s) {
      const el = new Audio(this.url(part)!)
      const gain = ctx.createGain()
      ctx.createMediaElementSource(el).connect(gain)
      gain.connect(ctx.destination)
      s = { el, gain }
      this.streams.set(part.id, s)
    }
    const { el, gain } = s
    el.onended = null
    gain.gain.cancelScheduledValues(0)
    gain.gain.value = 0
    el.currentTime = at(ctx.currentTime)
    await el.play()
    // Seeking takes a moment, which the sound goes on for: aim ahead by what it took last time.
    let ahead = 0
    for (let i = 0; follow && wanted() && i < 4; i++) {
      const late = at(ctx.currentTime) - el.currentTime
      if (Math.abs(late) < 0.015) break
      ahead += late
      const seeked = new Promise((done) => el.addEventListener('seeked', done, { once: true }))
      el.currentTime = Math.max(0, at(ctx.currentTime) + ahead)
      await seeked
      // Moving again, not only there.
      await new Promise((done) => setTimeout(done, 60))
    }
    if (!wanted()) {
      // Another go at the same part may have it by now.
      if (this.current?.part.id !== part.id && this.state.loading !== part.id) el.pause()
      return null
    }
    gain.gain.setValueAtTime(0, ctx.currentTime)
    gain.gain.linearRampToValueAtTime(1, ctx.currentTime + FADE)
    const voice: Voice = {
      part,
      begins: ctx.currentTime,
      end: null,
      at: () => el.currentTime,
      stop: (fade) => {
        el.onended = null
        gain.gain.cancelScheduledValues(0)
        gain.gain.setValueAtTime(gain.gain.value, ctx.currentTime)
        gain.gain.linearRampToValueAtTime(0, ctx.currentTime + (fade ? FADE : 0.001))
        setTimeout(() => {
          // Unless it's been started again since.
          if (this.current?.part.id !== part.id && this.state.loading !== part.id) el.pause()
        }, FADE * 1000 + 15)
      },
    }
    el.onended = () => this.over(voice)
    el.onerror = () => {
      if (this.current !== voice) return
      this.pause()
      this.failed(new Error(el.error?.message))
    }
    return voice
  }

  /** Have what follows the sounding part start on the sample it ends. */
  private async plan() {
    const now = this.current
    if (!now || now.end === null || !this.ctx) return
    // It's over, and only hasn't been said yet: that plans what comes next.
    if (this.queued && this.queued.begins <= this.ctx.currentTime) return
    // At hand for when it's asked for.
    const after = this.after(this.sectionOf(now.part.id)!)
    const soon = after && nearest(after, this.state.flavor)
    if (soon && !this.streamed(soon)) this.decode(soon).catch(() => {})
    const next = this.following(now.part)
    if (this.queued?.part.id === next?.id) return
    this.queued?.stop(false)
    this.queued = null
    if (!next || this.streamed(next)) return
    let buffer: AudioBuffer
    try {
      buffer = await this.decode(next)
    } catch {
      return // Said when its turn comes.
    }
    if (now !== this.current || this.queued || this.following(now.part)?.id !== next.id) return
    if (this.ctx.currentTime < now.end) this.queued = this.sound(next, buffer, now.end, 0, false)
  }

  /** `voice` has played to its end. */
  private over(voice: Voice) {
    if (voice !== this.current) return
    const st = this.state
    const next = this.following(voice.part)
    if (this.queued) {
      // Another version was on its way: what's sounding now is the one to take over from.
      const waiting = st.loading && this.sectionOf(st.loading) !== this.sectionOf(this.queued.part.id)
      if (waiting) {
        this.turn++
        st.loading = ''
      }
      if (this.queued.part.id !== voice.part.id) st.leaving = false
      this.current = this.queued
      this.queued = null
      st.part = this.current.part.id
      void this.plan()
    } else if (next) {
      // Not decoded in time, or too long to be.
      if (next.id !== voice.part.id) st.leaving = false
      this.current = null
      void this.begin(next, 0)
    } else {
      this.current = null
      this.pause()
      st.leaving = false
      st.pos = 0
      // Again from the first section, for a song in sections.
      const first = voice.part.section && this.sections.find((s) => s.section)
      if (first) st.part = nearest(first, this.state.flavor).id
    }
  }

  private follow() {
    cancelAnimationFrame(this.frame)
    const tick = () => {
      if (!this.current) return
      this.state.pos = this.current.at()
      this.frame = requestAnimationFrame(tick)
    }
    tick()
  }
}
