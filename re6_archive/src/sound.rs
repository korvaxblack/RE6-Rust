//! RE6 sound effects: `.spc` wave banks (SPAC, MS-ADPCM) and `.srq` request tables (SREQ).
//! Layout notes: docs/SOUND_FORMAT.md.

fn u16le(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
fn u32le(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(d[o..o + 4].try_into().unwrap())
}
fn i16le(d: &[u8], o: usize) -> i16 {
    u16le(d, o) as i16
}
fn f32le(d: &[u8], o: usize) -> f32 {
    f32::from_bits(u32le(d, o))
}

/// One MS-ADPCM mono wave of a bank.
#[derive(Debug, Clone)]
pub struct Wave {
    pub rate: u32,
    pub block_align: usize,
    pub coefs: Vec<(i32, i32)>,
    pub data: Vec<u8>,
    /// `smpl` loop (start, end) in samples, if any.
    pub looped: Option<(u32, u32)>,
}

/// Program-level mixing record (20-byte program table at `programOff`).
/// Every RE6 player voice bank (`snd_pl0000..0700_v_*.spc`) stores `pitch_cents = -600`
/// (effective rate `wave.rate / sqrt(2) ≈ 33.94 kHz`) here to save ~30% ADPCM bandwidth.
#[derive(Debug, Clone, Copy)]
pub struct SpcProgram {
    pub id: u32,
    pub entry_count: u32,
    pub vol_db: f32,
    pub pitch_cents: i32,
}

/// Program/key → wave binding (44-byte entry table record).
#[derive(Debug, Clone, Copy)]
pub struct SpcEntry {
    pub prog: u32,
    pub key: u32,
    pub vol_db: f32,
    pub pitch_cents: i32,
    pub wave: usize,
}

#[derive(Debug, Clone)]
pub struct Spc {
    pub waves: Vec<Wave>,
    pub programs: Vec<SpcProgram>,
    pub entries: Vec<SpcEntry>,
}

impl Spc {
    pub fn parse(d: &[u8]) -> Option<Spc> {
        if d.get(..4)? != b"SPAC" {
            return None;
        }
        let (n_waves, n_progs, n_entries) = (
            u32le(d, 8) as usize,
            u32le(d, 12) as usize,
            u32le(d, 16) as usize,
        );
        let (prog_off, entry_off, data_off) = (
            u32le(d, 20) as usize,
            u32le(d, 24) as usize,
            u32le(d, 28) as usize,
        );
        let mut at = data_off;
        let mut waves = Vec::with_capacity(n_waves);
        for k in 0..n_waves {
            let h = 0x20 + k * 0x92;
            let f = h + 0x14; // fmt payload
            if u16le(d, f) != 2 || u16le(d, f + 2) != 1 {
                return None; // only mono MS-ADPCM seen
            }
            let n_coef = u16le(d, f + 20) as usize;
            let coefs = (0..n_coef.min(7))
                .map(|i| (i16le(d, f + 22 + i * 4) as i32, i16le(d, f + 24 + i * 4) as i32))
                .collect();
            let size = u32le(d, h + 0x4a) as usize;
            // smpl chunk at +0x4e: loop count @+0x24, first loop start/end @+0x34/+0x38 (chunk-relative).
            let s = h + 0x4e + 8;
            let looped = (d.get(h + 0x4e..h + 0x52) == Some(b"smpl") && u32le(d, s + 0x1c) > 0)
                .then(|| (u32le(d, s + 0x2c), u32le(d, s + 0x30)));
            waves.push(Wave {
                rate: u32le(d, f + 4),
                block_align: u16le(d, f + 12) as usize,
                coefs,
                data: d.get(at..at + size)?.to_vec(),
                looped,
            });
            at += size;
        }
        let programs = (0..n_progs)
            .map(|i| {
                let o = prog_off + i * 20;
                SpcProgram {
                    id: u32le(d, o),
                    entry_count: u32le(d, o + 4),
                    vol_db: f32le(d, o + 8),
                    pitch_cents: u32le(d, o + 12) as i32,
                }
            })
            .collect();
        let entries = (0..n_entries)
            .map(|i| {
                let o = entry_off + i * 44;
                SpcEntry {
                    prog: u32le(d, o),
                    key: u32le(d, o + 4),
                    vol_db: f32le(d, o + 8),
                    pitch_cents: u32le(d, o + 12) as i32,
                    wave: u32le(d, o + 40) as usize,
                }
            })
            .collect();
        Some(Spc { waves, programs, entries })
    }

    pub fn program(&self, id: u32) -> Option<&SpcProgram> {
        self.programs.iter().find(|p| p.id == id)
    }

    pub fn entry(&self, prog: u32, key: u32) -> Option<&SpcEntry> {
        self.entries.iter().find(|e| e.prog == prog && e.key == key)
    }
}

const ADAPT: [i32; 16] = [230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230];

impl Wave {
    /// Decode to PCM16 mono.
    pub fn decode(&self) -> Vec<i16> {
        let mut out = Vec::with_capacity(self.data.len() * 2);
        for b in self.data.chunks(self.block_align) {
            if b.len() < 7 {
                break;
            }
            let (c1, c2) = self.coefs.get(b[0] as usize).copied().unwrap_or((256, 0));
            let mut delta = i16le(b, 1) as i32;
            let (mut s1, mut s2) = (i16le(b, 3) as i32, i16le(b, 5) as i32);
            out.push(s2 as i16);
            out.push(s1 as i16);
            for &byte in &b[7..] {
                for nib in [byte >> 4, byte & 15] {
                    let signed = ((nib as i32) << 28) >> 28;
                    let pred = (s1 * c1 + s2 * c2) >> 8;
                    let s = (pred + signed * delta).clamp(-32768, 32767);
                    out.push(s as i16);
                    s2 = s1;
                    s1 = s;
                    delta = (ADAPT[nib as usize] * delta >> 8).max(16);
                }
            }
        }
        out
    }
}

/// One SREQ record (0x90 bytes).
#[derive(Debug, Clone, Copy)]
pub struct Request {
    pub no: u32,
    /// Request group (`w4 & 0xffff`); the group's index-0 record is the root the game requests.
    pub group: u16,
    /// Index inside the group (`w4 >> 16`); 0 = root.
    pub index: u16,
    /// Record type (w5): 0x15f layered root, 0x164 its layer, 0x120 random-variant set.
    pub kind: u32,
    /// w6: variant count of a 0x120 set (records `no..no+count`).
    pub count: u32,
    /// Next layer of the same request (`w7 & 0xffff`), sounding together with this one.
    pub next: Option<u32>,
    pub prog: u32,
    pub key: u32,
    /// Pan byte: 0x20 left, 0x40 centre, 0x60 right; None = unpanned.
    pub pan: Option<u8>,
    pub pitch_cents: i32,
    /// Word 9/11/12 dB values; word 11 is the plain layer volume (−6 typical, −96 = muted
    /// distant-only layer). ponytail: words 9/12 assumed near/far distance levels, unverified.
    pub vol_db: [f32; 3],
    pub bank: usize,
}

#[derive(Debug, Clone)]
pub struct Srq {
    pub requests: Vec<Request>,
    /// Bank paths (`sound\se\wp\snd_wp1012`), indexed by `Request::bank`.
    pub banks: Vec<String>,
}

impl Srq {
    pub fn parse(d: &[u8]) -> Option<Srq> {
        if d.get(..4)? != b"SREQ" {
            return None;
        }
        let n = u32le(d, 8) as usize;
        let st = u32le(d, 0x1c) as usize;
        let requests = (0..n)
            .map(|i| {
                let o = 0x34 + i * 0x90;
                let (w7, w8) = (u32le(d, o + 28), u32le(d, o + 32));
                let pan = (w8 >> 16) as u16;
                Request {
                    no: u32le(d, o),
                    group: u32le(d, o + 16) as u16,
                    index: (u32le(d, o + 16) >> 16) as u16,
                    kind: u32le(d, o + 20),
                    count: u32le(d, o + 24),
                    next: (w7 & 0xffff != 0xffff).then_some(w7 & 0xffff),
                    prog: w7 >> 16,
                    key: w8 & 0xffff,
                    pan: (pan != 0xffff).then_some(pan as u8),
                    pitch_cents: u32le(d, o + 40) as i32,
                    vol_db: [f32le(d, o + 36), f32le(d, o + 44), f32le(d, o + 48)],
                    bank: u32le(d, o + 32 * 4) as usize,
                }
            })
            .collect();
        // String table: u32 count of (u32 offset) pairs then NUL strings; take printable runs.
        let banks = d
            .get(st..)?
            .split(|&b| b == 0)
            .filter(|s| s.len() > 4 && s.iter().all(|c| c.is_ascii_graphic()))
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect();
        Some(Srq { requests, banks })
    }

    pub fn get(&self, no: u32) -> Option<&Request> {
        self.requests.iter().find(|r| r.no == no)
    }

    /// Everything one request sounds: the root plus the `next` chain starting at its group's
    /// index-1 record. ponytail: layer set inferred from the table shape (root type 0x15f,
    /// children 0x164 chained by `next`); the runtime request walk is not traced.
    pub fn group_of(&self, no: u32) -> Vec<&Request> {
        let Some(root) = self.get(no) else { return vec![] };
        if root.kind != 0x15f {
            return self.layers(no);
        }
        let mut out = vec![root];
        if let Some(first) = self.requests.iter().find(|r| r.group == root.group && r.index == 1) {
            out.extend(self.layers(first.no).into_iter().filter(|r| r.no != root.no));
        }
        out
    }

    /// Request numbers one request picks from at random (0x120 sets: `no..no+count`, mt_ric
    /// impacts 10–14); otherwise just `no`. ponytail: uniform pick assumed.
    pub fn variants(&self, no: u32) -> Vec<u32> {
        match self.get(no) {
            Some(r) if r.kind == 0x120 && r.count > 1 => (no..no + r.count).filter(|n| self.get(*n).is_some()).collect(),
            Some(_) => vec![no],
            None => vec![],
        }
    }

    /// The request's layers: the record itself plus its `next` chain.
    pub fn layers(&self, no: u32) -> Vec<&Request> {
        let mut out = Vec::new();
        let mut cur = self.get(no);
        while let Some(r) = cur {
            if out.len() > 32 || out.iter().any(|x: &&Request| x.no == r.no) {
                break;
            }
            out.push(r);
            cur = r.next.and_then(|n| self.get(n));
        }
        out
    }
}

/// Stereo PCM16 interleaved at `RATE`.
pub const RATE: u32 = 48000;

/// Locate a bank (`sound\se\wp\snd_wp_cmn`) + extension: any unpacked archive under `root`
/// (extracted_assets), then the loose game tree `root/../../nativePC`.
pub fn find_bank(root: &std::path::Path, bank: &str, ext: &str) -> Option<std::path::PathBuf> {
    let rel = format!("{}.{ext}", bank.replace('\\', "/"));
    let loose = root.join("../../nativePC").join(&rel);
    std::fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path().join(&rel))
        .find(|p| p.is_file())
        .or_else(|| loose.is_file().then_some(loose))
}

/// One `rSoundGunTool` element (weapon `snd_wpNNNN.UNK#2F4E7041`, XFS; field layout
/// `FUN_005b4210`): per-request envelope applied to a shot layer. Times in ms, levels in dB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GunLayer {
    pub req: u32,
    pub attack_ms: f32,
    pub decay_ms: f32,
    pub sustain_db: f32,
    pub vol_db: f32,
    pub pitch_cents: i32,
    pub delay_ms: f32,
    /// `+0x28 mEffectSend` (dB): send into the area reverb bus. `render_gun` bakes the wet tail.
    pub effect_send: f32,
    /// `+0x2c mLFESend` (dB): send into the LFE (low-passed) channel.
    pub lfe_send: f32,
}

/// `mGunData` → one layer list per `mWorkNo` (indexed by work number).
pub fn gun_tool(d: &[u8]) -> Vec<Vec<GunLayer>> {
    use crate::xfs::{Value, Xfs};
    let Ok(x) = Xfs::parse(d) else { return vec![] };
    let num = |o: &crate::xfs::Object, n: &str| match o.first(n) {
        Some(Value::Int(i)) => *i as f32,
        Some(Value::F32(f)) => *f,
        _ => 0.0,
    };
    let objs = |o: Option<&crate::xfs::Object>| -> Vec<crate::xfs::Object> {
        o.and_then(|o| o.get("mpArray"))
            .unwrap_or(&[])
            .iter()
            .filter_map(|v| if let Value::Object(o) = v { Some(o.clone()) } else { None })
            .collect()
    };
    let mut works: Vec<Vec<GunLayer>> = Vec::new();
    for w in objs(x.root.obj("mGunData")) {
        let n = num(&w, "mWorkNo") as usize;
        if works.len() <= n {
            works.resize(n + 1, vec![]);
        }
        works[n] = objs(w.obj("mElement"))
            .iter()
            .map(|e| GunLayer {
                req: num(e, "mReqNo") as u32,
                attack_ms: num(e, "mAttackTime"),
                decay_ms: num(e, "mDecayTime"),
                sustain_db: num(e, "mSustainLevel"),
                vol_db: num(e, "mVol"),
                pitch_cents: num(e, "mPitchShift") as i32,
                delay_ms: num(e, "mDelayTimer"),
                effect_send: num(e, "mEffectSend"),
                lfe_send: num(e, "mLFESend"),
            })
            .collect();
    }
    works
}

/// Mix a request group into one stereo buffer: per layer gain = SPC entry dB + request word-11 dB,
/// pitch = entry + request cents (linear resample), equal-power pan. `banks[i]` = `Srq::banks[i]`.
pub fn render(srq: &Srq, banks: &[Option<Spc>], no: u32) -> Vec<i16> {
    render_gun(srq, banks, no, &[])
}

/// [`render`] with `rSoundGunTool` shaping: a layer listed in `gun` gets its extra dB, cents,
/// start delay, linear attack and decay-to-sustain (dB) envelope.
pub fn render_gun(srq: &Srq, banks: &[Option<Spc>], no: u32, gun: &[GunLayer]) -> Vec<i16> {
    render_gun_pitched(srq, banks, no, gun, 0)
}

/// [`render_gun`] with an optional global pitch offset in cents (used for subtle natural shot
/// micro-variation instead of jumping +100 cents to request 10).
pub fn render_gun_pitched(
    srq: &Srq,
    banks: &[Option<Spc>],
    no: u32,
    gun: &[GunLayer],
    extra_cents: i32,
) -> Vec<i16> {
    let mut mix: Vec<f32> = Vec::new();
    let mut send: Vec<f32> = Vec::new();
    let mut lfe: Vec<f32> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    // ponytail: identical (bank, prog, key, pan) layers sound once unless the gun tool shapes
    // them separately (wp1020 req 6/7 repeat 3/4 as a pitched-down, delayed echo).
    for r in srq.group_of(no).into_iter().filter(|r| {
        let shaped = gun.iter().position(|g| g.req == r.no);
        seen.insert((r.bank, r.prog, r.key, r.pan, shaped))
    }) {
        let Some(spc) = banks.get(r.bank).and_then(|b| b.as_ref()) else { continue };
        let Some(e) = spc.entry(r.prog, r.key) else { continue };
        let Some(w) = spc.waves.get(e.wave) else { continue };
        let prog = spc.program(r.prog);
        let g = gun.iter().find(|g| g.req == r.no);
        let db = prog.map_or(0.0, |p| p.vol_db) + e.vol_db + r.vol_db[1] + g.map_or(0.0, |g| g.vol_db);
        if db <= -90.0 {
            continue;
        }
        let ms = RATE as f32 / 1000.0;
        let (delay, attack, decay, sustain) = g.map_or((0, 0.0, 0.0, 1.0), |g| {
            ((g.delay_ms * ms) as usize, g.attack_ms * ms, g.decay_ms * ms, 10f32.powf(g.sustain_db / 20.0))
        });
        let env = |i: usize| {
            let i = i as f32;
            let a = if attack > 0.0 { (i / attack).min(1.0) } else { 1.0 };
            let d = if decay > 0.0 { 1.0 + (sustain - 1.0) * ((i - attack).max(0.0) / decay).min(1.0) } else { 1.0 };
            a * d
        };
        let gain = 10f32.powf(db / 20.0);
        let pan = r.pan.map_or(0.5, |p| (p as f32 / 128.0).clamp(0.0, 1.0));
        let (gl, gr) = ((pan * std::f32::consts::FRAC_PI_2).cos() * gain, (pan * std::f32::consts::FRAC_PI_2).sin() * gain);
        let (gl, gr) = if r.pan.is_none() { (gain, gain) } else { (gl * 2f32.sqrt(), gr * 2f32.sqrt()) };
        let pcm = w.decode();
        let cents = prog.map_or(0, |p| p.pitch_cents)
            + e.pitch_cents
            + r.pitch_cents
            + g.map_or(0, |g| g.pitch_cents)
            + extra_cents;
        let step = w.rate as f32 / RATE as f32 * 2f32.powf(cents as f32 / 1200.0);
        let n = (pcm.len() as f32 / step) as usize;
        if mix.len() < (delay + n) * 2 {
            mix.resize((delay + n) * 2, 0.0);
        }
        // `mEffectSend` / `mLFESend` are post-fader sends (dB) — same as the native bus routing.
        let fx_send = g.map_or(0.0, |g| db_gain(g.effect_send));
        let lfe_send = g.map_or(0.0, |g| db_gain(g.lfe_send));
        if fx_send > 0.0 && send.len() < delay + n {
            send.resize(delay + n, 0.0);
        }
        if lfe_send > 0.0 && lfe.len() < delay + n {
            lfe.resize(delay + n, 0.0);
        }
        for i in 0..n {
            let x = i as f32 * step;
            let (j, f) = (x as usize, x.fract());
            let a = pcm[j] as f32;
            let b = *pcm.get(j + 1).unwrap_or(&pcm[j]) as f32;
            let v = (a + (b - a) * f) * env(i);
            let (l, r) = (v * gl, v * gr);
            mix[(delay + i) * 2] += l;
            mix[(delay + i) * 2 + 1] += r;
            let m = (l + r) * 0.5;
            if fx_send > 0.0 {
                send[delay + i] += m * fx_send;
            }
            if lfe_send > 0.0 {
                lfe[delay + i] += m * lfe_send;
            }
        }
    }
    // Effect bus: damped stereo room tail with 18 ms pre-delay, returned at `SE_REVERB` dB.
    if let Some(return_db) = reverb_return_db()
        && !send.is_empty()
    {
        let predelay = (RATE as usize * 18) / 1000;
        let mut send_with_tail = vec![0.0f32; predelay];
        send_with_tail.extend_from_slice(&send);
        send_with_tail.resize(send_with_tail.len() + RATE as usize, 0.0);
        let wet = reverb_stereo(&send_with_tail);
        let k = db_gain(return_db);
        mix.resize(mix.len().max(wet.len()), 0.0);
        for (i, &w) in wet.iter().enumerate() {
            mix[i] += w * k;
        }
    }
    // LFE bus: low-passed copy (native routes it to the sub channel; here it sums into both).
    if !lfe.is_empty() {
        let a = 1.0 - (-std::f32::consts::TAU * 120.0 / RATE as f32).exp();
        let mut y = 0.0f32;
        mix.resize(mix.len().max(lfe.len() * 2), 0.0);
        for (i, v) in lfe.iter().enumerate() {
            y += (v - y) * a;
            mix[i * 2] += y;
            mix[i * 2 + 1] += y;
        }
    }
    // Soft-limit with -1.5 dB headroom so stacked gunshot transients + room tail never hard-clip.
    let headroom = db_gain(-1.5);
    mix.into_iter().map(|v| soft_limit(v * headroom)).collect()
}

/// Smooth knee limiter: linear below 24000, asymptotic `tanh` curve toward ±32767.
fn soft_limit(v: f32) -> i16 {
    const KNEE: f32 = 24000.0;
    const CEIL: f32 = 32767.0;
    let a = v.abs();
    let y = if a <= KNEE {
        v
    } else {
        let span = CEIL - KNEE;
        v.signum() * (KNEE + span * ((a - KNEE) / span).tanh())
    };
    y.clamp(-32768.0, 32767.0) as i16
}

fn db_gain(db: f32) -> f32 {
    if db <= -90.0 { 0.0 } else { 10f32.powf(db / 20.0) }
}

/// Reverb return level in dB: `SE_REVERB=<dB>` overrides, `SE_REVERB=off` mutes the bus.
/// ponytail: fixed -9 dB return into a fixed "medium room" — the native preset (per stage reverb
/// zone, `snd_<stage>_rv.zon` `mEQSend_1`/`EffectNo`) has its parameters in the exe, not in a file.
fn reverb_return_db() -> Option<f32> {
    match std::env::var("SE_REVERB").ok().as_deref() {
        Some("off") | Some("0") => None,
        Some(s) => s.parse::<f32>().ok(),
        None => Some(-9.0),
    }
}

/// Stereo damped Freeverb on the effect-bus input: 4 parallel low-pass damped combs + 2 unitary
/// Schroeder allpasses per channel (R offset by +23 samples for natural stereo room width).
fn reverb_channel(input: &[f32], spread: usize) -> Vec<f32> {
    const COMBS: [usize; 4] = [1426, 1781, 1973, 2098]; // 29.7 / 37.1 / 41.1 / 43.7 ms at 48 kHz
    const ALLPASS: [usize; 2] = [240, 82]; // 5.0 / 1.7 ms
    let feedback = 0.66f32;
    let damp = 0.48f32;
    let damp_inv = 1.0 - damp;
    let mut out = vec![0.0f32; input.len()];
    for &base_d in &COMBS {
        let d = base_d + spread;
        let mut buf = vec![0.0f32; d];
        let mut lp = 0.0f32;
        for (i, &x) in input.iter().enumerate() {
            let j = i % d;
            let y = buf[j];
            lp = y * damp_inv + lp * damp;
            buf[j] = x + lp * feedback;
            out[i] += y * 0.25;
        }
    }
    let g = 0.5f32;
    for &base_d in &ALLPASS {
        let d = base_d + spread;
        let mut buf = vec![0.0f32; d];
        for (i, v) in out.iter_mut().enumerate() {
            let j = i % d;
            let b = buf[j];
            let x = *v;
            let y = b - g * x;
            buf[j] = x + g * y;
            *v = y;
        }
    }
    out
}

#[cfg(test)]
fn reverb(input: &[f32]) -> Vec<f32> {
    reverb_channel(input, 0)
}

fn reverb_stereo(input: &[f32]) -> Vec<f32> {
    let l = reverb_channel(input, 0);
    let r = reverb_channel(input, 23);
    let mut out = Vec::with_capacity(input.len() * 2);
    for i in 0..input.len() {
        out.push(l[i]);
        out.push(r[i]);
    }
    out
}

/// Load a request table and every bank it names.
pub fn load_srq(root: &std::path::Path, srq_path: &std::path::Path) -> Option<(Srq, Vec<Option<Spc>>)> {
    let srq = Srq::parse(&std::fs::read(srq_path).ok()?)?;
    let banks = srq
        .banks
        .iter()
        .map(|b| Spc::parse(&std::fs::read(find_bank(root, b, "spc")?).ok()?))
        .collect();
    Some((srq, banks))
}

/// PCM16 stereo → RIFF WAV bytes.
pub fn wav_bytes(pcm: &[i16], rate: u32) -> Vec<u8> {
    let n = (pcm.len() * 2) as u32;
    let mut o = Vec::with_capacity(44 + n as usize);
    o.extend_from_slice(b"RIFF");
    o.extend_from_slice(&(36 + n).to_le_bytes());
    o.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 0x0002_0001, rate, rate * 4, 0x0010_0004] {
        o.extend_from_slice(&v.to_le_bytes());
    }
    o.extend_from_slice(b"data");
    o.extend_from_slice(&n.to_le_bytes());
    for s in pcm {
        o.extend_from_slice(&s.to_le_bytes());
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverb_tail_decays_and_stays_bounded() {
        let mut x = vec![0.0f32; RATE as usize / 2];
        x[0] = 1.0;
        let y = reverb(&x);
        assert_eq!(y.len(), x.len(), "tail keeps the input length");
        assert!(y[0].abs() < 1e-6, "combs are delays, so sample 0 is still silent");
        let tail = y.iter().map(|v| v.abs()).fold(0.0f32, f32::max);
        let late = y[y.len() / 2..].iter().map(|v| v.abs()).fold(0.0f32, f32::max);
        assert!(tail > 1e-4, "an impulse must produce a tail");
        assert!(late < tail, "the tail must decay (late peak {late} vs {tail})");
        let st = reverb_stereo(&x);
        assert_eq!(st.len(), x.len() * 2);
        let diff: f32 = st.chunks_exact(2).map(|lr| (lr[0] - lr[1]).abs()).sum();
        assert!(diff > 1e-2, "stereo reverb channels should be decorrelated");
        assert_eq!(soft_limit(10000.0), 10000);
        assert!(soft_limit(60000.0) < 32767 && soft_limit(60000.0) > 28000);
        assert!(soft_limit(-60000.0) > -32767 && soft_limit(-60000.0) < -28000);
    }

    #[test]
    fn adpcm_block_header_samples_first() {
        let mut data = vec![0u8; 70];
        data[3..5].copy_from_slice(&100i16.to_le_bytes());
        data[5..7].copy_from_slice(&(-50i16).to_le_bytes());
        data[1..3].copy_from_slice(&16i16.to_le_bytes());
        let w = Wave { rate: 48000, block_align: 70, coefs: vec![(256, 0)], data, looped: None };
        let pcm = w.decode();
        assert_eq!(pcm.len(), 128);
        assert_eq!(&pcm[..3], &[-50, 100, 100]); // coef (256,0) holds s1 on zero nibbles
    }

    #[test]
    fn wing_shooter_shot_request() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets/uWp1012/sound/se/wp");
        let (Ok(s), Ok(q)) = (std::fs::read(root.join("snd_wp1012.spc")), std::fs::read(root.join("snd_wp1012.srq"))) else {
            return; // assets not unpacked
        };
        let spc = Spc::parse(&s).unwrap();
        let srq = Srq::parse(&q).unwrap();
        assert_eq!(spc.waves.len(), 11);
        assert_eq!(srq.banks.len(), 2);
        let nos: Vec<u32> = srq.layers(1).iter().map(|r| r.no).collect();
        assert_eq!(nos, [1, 2, 3, 4, 5]);
        assert_eq!(srq.group_of(0).len(), 6);
        let e = spc.entry(0, 0).unwrap();
        let pcm = spc.waves[e.wave].decode();
        assert_eq!(pcm.len(), 8960 / 70 * 128);
        assert!(pcm.iter().any(|&s| s.unsigned_abs() > 8000), "shot crack should be loud");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        let (srq, banks) = load_srq(&root, &root.join("uWp1012/sound/se/wp/snd_wp1012.srq")).unwrap();
        assert!(banks.iter().all(|b| b.is_some()), "wp1012 + wp_cmn banks");
        let mix = render(&srq, &banks, 0);
        assert!(mix.len() / 2 > RATE as usize, "tails run past 1 s");
        let Ok(t) = std::fs::read(root.join("uWp1012/sound/se/wp/snd_wp1012.UNK#2F4E7041")) else { return };
        let works = gun_tool(&t);
        assert_eq!(works.len(), 2);
        let tail = works[0].iter().find(|g| g.req == 3).unwrap();
        assert_eq!((tail.vol_db, tail.delay_ms), (-18.0, 250.0));
        let shaped = render_gun(&srq, &banks, 0, &works[0]);
        assert!(shaped.len() > mix.len(), "250 ms tail delay lengthens the shot");
    }

    #[test]
    fn player_voice_spc_parses_program_pitch_minus_600_cents() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../nativePC/sound/se/pl/pl01/snd_pl0100_v_eng.spc");
        let Ok(bytes) = std::fs::read(&p) else { return };
        let spc = Spc::parse(&bytes).unwrap();
        assert_eq!(spc.programs.len(), 6);
        for prog in &spc.programs {
            assert_eq!(prog.pitch_cents, -600, "player voice program {} must carry -600 cents", prog.id);
        }
    }
}
