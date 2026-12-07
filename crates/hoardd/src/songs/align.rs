//! Where one recording sits in another: a 60-second cut in the whole song, an instrumental under its vocal version, an
//! ending that plays the loop once more. Both are brought down to a low rate and a few stretches of the part are slid
//! along the other; where they all fit at one place, that's how far in it starts.

use crate::sounds::Fft;

/// Samples a second compared. Bass, melody and drums all show below 1 kHz, and a step is half a millisecond.
const RATE: f64 = 2000.0;
/// Stretches of the part compared, and the longest each is.
const STRETCHES: usize = 5;
const STRETCH_SECS: f64 = 8.0;
/// Longer recordings aren't compared: an hour's mix would take a gigabyte.
const MAX_SECS: f64 = 1200.0;

/// Bump when what [`find`] says changes; kept answers of another version are worked out again.
pub(super) const VERSION: i64 = 1;
/// How well a part fits, and how far above everywhere else that is, to say it's the same recording (see [`Fit`]). In the
/// packs this was made with, 75 parts scored 0.13 or more against their own song, with a lift of 11.8 or more. Against
/// another song the best score was 0.084 (lift 5.6) and the best lift 12.2 (score 0.06), so both are asked for.
const SURE_SCORE: f32 = 0.1;
const SURE_LIFT: f32 = 8.0;

/// A recording, mono at [`RATE`], each sample less the one before it, so bass doesn't drown out the rest.
#[derive(Debug)]
pub(super) struct Heard(Vec<f32>);

/// The best place a part fits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fit {
    /// Seconds into the other recording that the part starts. Negative when it starts before it.
    pub(super) offset: f64,
    /// How alike they are there, 0..=1: 1 is the same audio.
    pub(super) score: f32,
    /// How far that is above the rest of the places tried, in their standard deviations.
    pub(super) lift: f32,
}

impl Fit {
    pub(super) fn sure(&self) -> bool {
        self.score >= SURE_SCORE && self.lift >= SURE_LIFT
    }
}

/// A sound file, ready to compare. None if it can't be decoded, is silent or is too long.
pub(super) fn hear(bytes: bytes::Bytes, ext: &str) -> Option<Heard> {
    let mut out: Vec<f32> = Vec::new();
    // The samples since the last one kept, averaged into the next.
    let (mut sum, mut count, mut seen, mut rate) = (0f32, 0u32, 0f64, 0u32);
    let decoded = crate::audio::decode_each(Box::new(std::io::Cursor::new(bytes)), Some(ext), |pcm, channels, r, _| {
        if rate != 0 && r != rate {
            return Ok(false);
        }
        rate = r;
        let step = f64::from(r) / RATE;
        let c = usize::from(channels.max(1));
        for frame in pcm.chunks_exact(c) {
            sum += frame.iter().sum::<f32>() / c as f32;
            count += 1;
            seen += 1.0;
            if seen >= (out.len() + 1) as f64 * step {
                out.push(sum / count as f32);
                (sum, count) = (0.0, 0);
            }
        }
        Ok((out.len() as f64) < MAX_SECS * RATE)
    });
    if (decoded.is_err() && out.is_empty()) || out.len() as f64 >= MAX_SECS * RATE {
        return None;
    }
    of_samples(&out)
}

fn of_samples(x: &[f32]) -> Option<Heard> {
    let d: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
    (d.iter().fold(0f32, |m, s| m.max(s.abs())) > 1e-5).then_some(Heard(d))
}

/// Where `part` fits best in `whole`. None when either is too short to say.
pub(super) fn find(whole: &Heard, part: &Heard) -> Option<Fit> {
    let (w, p) = (&whole.0, &part.0);
    let len = ((STRETCH_SECS * RATE) as usize).min(p.len() / 2);
    if len < RATE as usize || w.len() < len {
        return None;
    }
    let n = (w.len() + len).next_power_of_two();
    let fft = Fft::new(n);
    let spectrum = |x: &[f32]| {
        let (mut re, mut im) = (x.to_vec(), vec![0f32; n]);
        re.resize(n, 0.0);
        fft.run(&mut re, &mut im);
        (re, im)
    };
    let (wr, wi) = spectrum(w);
    // The energy of `whole` up to each sample, to measure each place against its own loudness.
    let mut energy = Vec::with_capacity(w.len() + 1);
    let mut total = 0f64;
    energy.push(0f64);
    for s in w {
        total += f64::from(*s) * f64::from(*s);
        energy.push(total);
    }
    // Quiet places would fit anything by chance.
    let floor = total / w.len() as f64 * len as f64 * 0.01;

    // By the place the part would start: from its own length before `whole` to the end of it.
    let mut fits = vec![0f32; p.len() + w.len()];
    let mut used = 0usize;
    for k in 0..STRETCHES {
        let at = (p.len() - len) * k / (STRETCHES - 1);
        let stretch = &p[at..at + len];
        let own: f64 = stretch.iter().map(|s| f64::from(*s) * f64::from(*s)).sum();
        if own <= 1e-9 {
            continue;
        }
        used += 1;
        let (sr, si) = spectrum(stretch);
        // Their product, one turned around, put back by a forward transform of its conjugate.
        let mut re: Vec<f32> = (0..n).map(|i| wr[i] * sr[i] + wi[i] * si[i]).collect();
        let mut im: Vec<f32> = (0..n).map(|i| -(wi[i] * sr[i] - wr[i] * si[i])).collect();
        fft.run(&mut re, &mut im);
        for i in 0..=w.len() - len {
            let there = (energy[i + len] - energy[i]).max(floor);
            fits[i + p.len() - at] += (f64::from(re[i]) / n as f64 / (there * own).sqrt()) as f32;
        }
    }
    if used == 0 {
        return None;
    }
    let (best, top) = fits.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, s)| (i, *s))?;
    let spread = (fits.iter().map(|s| f64::from(*s) * f64::from(*s)).sum::<f64>() / fits.len() as f64).sqrt();
    Some(Fit {
        offset: (best as f64 - p.len() as f64) / RATE,
        score: top / used as f32,
        lift: (f64::from(top) / spread.max(1e-9)) as f32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up tune: a new note every quarter second, its own by `seed`.
    fn tune(seed: u32, secs: f64) -> Vec<f32> {
        let mut x = seed;
        let mut phase = 0f64;
        let mut hz = 0f64;
        (0..(secs * RATE) as usize)
            .map(|i| {
                if i % (RATE as usize / 4) == 0 {
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    hz = 80.0 + f64::from(x % 500);
                }
                phase += hz / RATE * std::f64::consts::TAU;
                (phase.sin() * 0.4) as f32
            })
            .collect()
    }

    fn heard(x: &[f32]) -> Heard {
        of_samples(x).expect("not silent")
    }

    #[test]
    fn a_cut_is_found_where_it_was_cut() {
        let song = tune(7, 90.0);
        let cut = &song[(21.5 * RATE) as usize..(61.5 * RATE) as usize];
        let fit = find(&heard(&song), &heard(cut)).unwrap();
        assert!((fit.offset - 21.5).abs() < 0.002 && fit.score > 0.95 && fit.sure(), "{fit:?}");
    }

    #[test]
    fn a_version_without_its_singer_lines_up() {
        let (backing, voice) = (tune(7, 60.0), tune(99, 60.0));
        let both: Vec<f32> = backing.iter().zip(&voice).map(|(b, v)| b + v).collect();
        let fit = find(&heard(&both), &heard(&backing)).unwrap();
        assert!(fit.offset.abs() < 0.002 && fit.sure(), "{fit:?}");
    }

    #[test]
    fn another_song_fits_nowhere() {
        let fit = find(&heard(&tune(7, 90.0)), &heard(&tune(1234, 40.0))).unwrap();
        assert!(!fit.sure(), "{fit:?}");
        assert!(of_samples(&vec![0.0; 5000]).is_none(), "silence isn't compared");
        assert!(find(&heard(&tune(7, 90.0)), &heard(&tune(7, 1.0))).is_none(), "too short to say");
    }
}
