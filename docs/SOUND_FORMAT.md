# Sound effect formats: `.spc` banks and `.srq` request tables

Status: **[C] layout** (offset arithmetic reproduces every file size checked: wp1010–1031, wp_cmn,
mt_ric) · **[INFERRED] request semantics** (layering/variants read from table shape, the runtime
request walk is not traced). Code: `re6_archive/src/sound.rs`; probe:
`cargo run --release --example probe_se -- <file.srq> <request> [out.wav]`.

## Where they live

| What | Path |
|---|---|
| Weapon SE | `uWpNNNN.arc` → `sound/se/wp/snd_wpNNNN.{spc,srq}` (also loose `nativePC/sound/se/wp/`) |
| Shared weapon layers | `sound/se/wp/snd_wp_cmn.spc` (bank 1 of every weapon srq) |
| Bullet impacts / ricochet | `Game.arc` → `sound/se/mt_ric/snd_mtrNN.srq` (NN = 01..31 surface material) + banks `snd_mtr_ric_{gun,bow,knife,stun,grnd_bnc}.spc`, `snd_mtr_cmn` |
| Other | `sound/se/{pl,em,sys,mt_floor,mt_wall,…}` (same formats, not yet used) |

Unknown siblings in weapon archives: `.mse`, `UNK#0A4280D9` (XFS: `ReqNo - Defense`, `ReqNo - Attack`,
`ResourceType - Attack` → likely hit-material SE table), `UNK#2F4E7041` = **`rSoundGunTool`** (XFS,
DTI `0x017d146c`, in every weapon's preload list `0x0168b2xx`; see below).

## `.spc` — wave bank (magic `SPAC`)

Header 8 × u32: `magic, version (0xd), nWaves, nPrograms, nEntries, programOff, entryOff, dataOff`.

- **Wave headers** at `0x20 + k*0x92` (146 B each): a RIFF/WAVE header whose `data` chunk holds only
  the size. `fmt ` payload at `+0x14`: tag 2 (**MS-ADPCM**), 1 channel, rate (≈48 kHz, varies per
  wave, e.g. 48126), avg bytes/s, blockAlign (70), 4 bits, cbSize 32 → samplesPerBlock (128),
  numCoef (7) + 7 × (i16, i16) coefficients. `data` at `+0x46`, **size u32 at `+0x4a`**. `smpl`
  chunk at `+0x4e` (standard layout; payload-relative loop count `+0x1c`, first loop start/end
  `+0x2c/+0x30` in samples).
- **Payload**: all waves' ADPCM data concatenated from `dataOff` in wave order (sum of sizes =
  file length − dataOff exactly).
- **Program table** at `programOff`: nPrograms × 20 B `{u32 programId, u32 entryCount, f32 vol_db, i32 pitch_cents, u32 runtimeEntryPtr}`. Every player voice bank (`snd_pl0000..0700_v_*.spc` and `_emo_v*.spc`) stores `pitch_cents = -600` (effective rate `wave.rate / √2 ≈ 33.94 kHz`) plus per-program `vol_db` here; `BH6.exe 0x1171556` fills `+0x10` at load time.
- **Entry table** at `entryOff`: nEntries × 44 B `{u32 program, u32 key, f32 volume dB, i32 pitch
  cents, …, u32 waveIndex @+40}`.

MS-ADPCM block (mono): `u8 predictor, i16 delta, i16 sample1, i16 sample2`; output `sample2,
sample1`, then nibbles high-first. `pred = (s1*c1 + s2*c2) >> 8`, `s = clamp(pred + signed(nib)*delta)`,
`delta = max(16, adapt[nib]*delta >> 8)`, adapt = `230 230 230 230 307 409 512 614 768 614 512 409 307 230 230 230`.

## `.srq` — request table (magic `SREQ`)

Header: version 21 @4, **record count @8**, string table offset @0x1c. Records 0x90 B from `0x34`.
String table = bank paths (`sound\se\wp\snd_wp1012`, `sound\se\wp\snd_wp_cmn`); a record's bank
index is word 32.

| Word | Meaning |
|---|---|
| 0 | request number (what game code / LMT coll-1 events request) |
| 4 | `index << 16 | group` (index 0 = group root) |
| 5 | type: `0x15f` layered root, `0x164` layer, `0x120` random-variant set, `0x150`, `0x118` (unknown) |
| 6 | variant count for `0x120` (records `no .. no+count`) |
| 7 | `program << 16 | next request` (`0xffff` = none) |
| 8 | `pan << 16 | key` (pan 0x20 L, 0x40 C, 0x60 R, 0xffff none) |
| 9, 11, 12 | f32 dB; **11 = layer volume** (−6 typical, −96 = muted), 9/12 near/far? [INFERRED] |
| 10 | i32 pitch cents (groups 0x16 / 0x17 = +100 / −100 copies of 0x15) |
| 32 | bank index into the string table |

**`rSoundGunTool` (`snd_wpNNNN.UNK#2F4E7041`)** [VERIFIED layout, `FUN_005b4210`/`FUN_005b4a40`]:
`mGunData` (+0x68) = array of `{mWorkNo, mElement[]}` (2 works per weapon); element = `+4 mReqNo,
+8 mAttackTime, +0xc mDecayTime, +0x10 mSustainLevel (dB), +0x14 mSustainTime, +0x18 mReleaseTime
(ms), +0x1c mVol (dB, f32), +0x20 mPitchShift (cents), +0x24 mDelayTimer (ms), +0x28 mEffectSend,
+0x2c mLFESend`. Elements cover shot layers 1–5/11–15 (shotguns/Hydra 1–7/11–17). E.g. wp1012 work 0:
L/R tails 3/4 at **−18 dB, delayed 250 ms**; wp1020 6/7 = −14 dB, −800 cents, 300 ms echo; req 5 = LFE
only (mVol −96). Work 1 has hotter sends and pitched tails (indoor/alt set? selector [UNKNOWN]).
Without it the tails stack at full level from t=0 and the mix clips (peaks ~30 k) — the
"every gun sounds the same" smear. Viewer: `sound::gun_tool` + `render_gun` (work 0).

**Effect/LFE bus — implemented (Sweep 106).** `sound::GunLayer` carries `effect_send`/`lfe_send` and
`render_gun` mixes a post-fader send bus through a Freeverb-lite room (fixed "medium room", RT60
≈ 0.9 s, fed 1 s past the sample end so the tail survives) returned at `SE_REVERB` dB (default −9,
`off`/`0` mutes, any other value = that dB) plus a 120 Hz low-passed LFE bus summed into both
channels. Real sends, wp1022 work 0: req 1 −6, req 2 **0**, req 3/4 −20, req 6/7 −18 dB; req 5 is
the only LFE send (0 dB) but its mVol is −96, so that work has no audible LFE. **Work set** is an area
choice natively — `SoundReverb` groups carry `mWorkNo`, the same work index the gun tool keys on — so
`SE_WORK=<0|1>` selects it (default 0); work 1 is drier (reqs 5–7 at −96) with hotter fx sends (req 1
+3 vs −6 dB). Zone→group mapping is native, so there is no per-stage default to encode yet. The dominant crack
therefore runs wet ≈ dry in native, so playing the layers 100 % dry (the old viewer behaviour) was
the audible gap. **Area zones carry preset ids only** (`examples/probe_rv.rs`). `.zon` header = u32 magic `zon\0`,
u32 hash, u32 name_len, name, u32 class_hash, u32 ? → XFS payload (31/32/34/29 B for s1200's rv/tr/oc/ar).
`snd_<stage>_rv.zon` = `SoundReverb.mContentsListArray[]` of `{mZoneContentsArray[{Use, Native,
mGlobalFlag, Option, mWorkNo, mEQ_1, mEQSend_1}, {Use, Native, EffectNo:A}], mGroupID}`. Every shipped
stage has exactly **two** groups with the same values — group 0 = `EffectNo 1, mWorkNo 1, EQ 52/53`,
group 1 = `EffectNo 2` (s1201's group 1 alone uses `mWorkNo 0, EQ 50/51`) — so the assets carry **no
room parameters and no zone geometry**: `Native = true` means the numbers are built in the exe, and the
group→world mapping is native too. The preset struct is registered by `FUN_00cbe430` (`Sound` param set:
`mFaderID, mSendID, mCurve, mTransitionTime, mSustainTime, mReleaseTime, mEqNo, mEqEffectNo, mEffectNo` —
transitions only, sizes/decay are not in it; its getters have no non-registration callers). Hence the
fixed room + `SE_REVERB` knob; recovering true per-area impulse responses means finding the mixer's
effect-preset table, not an asset.

**Gunshot = request 0** [INFERRED]: root `0x15f` (program 0 key 0, the crack) + the `next` chain
starting at its group's index-1 record: 1 (prog 1 key 0, centre) → 2 (key 1) → 3 (key 5, L) →
4 (key 6, R) → 5 (`snd_wp_cmn` prog 9, distant layer, word 11 = −96 → silent up close). Rendered
lengths: wp1012 2.38 s, wp1020 2.49 s, wp1030 2.85 s. wp1020 repeats 3/4 as 6/7 (word 19 mask
`0x10001` vs `0x30003`, likely an environment selector) — `render` dedupes identical layers.
Weapon reload/slide SE = requests 100–121 (match `wpNNNNAcA.lmt` collection-1 events 100–121).

**Ricochet = request 10** of `snd_mtrNN.srq`: `0x120` set of 5 (10–14), each → `next` 50 (tail).
All 31 material tables share the same 38-record layout and bank list.

## Who requests what (Ghidra)

- **Gunshot SE caller [VERIFIED]:** `uWpGun` vtable slot 109 (`+0x1b4`, `FUN_00ccc870`, called at the end of `uWpHandGun::shoot` `FUN_00cd6050` and `uWpShotGun::shoot` `FUN_00cd7af0`) calls `FUN_00ccb860(1, owner)` → `FUN_005367d0(1, player_idx, 10)` → `FUN_005e2510(reqNo, weapon, 0x65)` (joint 101 muzzle) + `FUN_00f21cc0(..., reqNo, weapon, ...)` (`rSoundGunTool`).
  - **Player 1 (`player_idx = 0`)**: **`req 1`** (the `1→2→3→4→5` or `1..7` chain, every layer shaped by `rSoundGunTool` — **not** `req 0`!).
  - **Player 2 (`player_idx = 1`)**: **`req 11`** (`+100 cents`, co-op acoustic separation).
  - **Player 3 (`player_idx = 2`)**: **`req 21`** (`-100 cents`).
  - **NPC (`FUN_00555110 != 0`)**: **`req 51`** (`0x33`).
- `FUN_0050ae70(obj, 0, reqNo, …)` is an SE request on `obj+0xf78` (callers `FUN_00e49b50` kinds 0x13b/0x198 req 0, `FUN_00e49bb0` req 3, thrown objects at `0x00cfec15`). Sound/effect manager global `DAT_0186e430`.
- Player LMT collection-1 events (1210/1215/1225/1240, …) are foley, not the shot.

## Viewer

`re6_archive/examples/play_fx/gunfire.rs` renders request 0 of the weapon's srq (and mt_ric 10–14)
to stereo PCM16 at 48 kHz once, plays it through a custom Bevy `Decodable` (`Pcm`), since rodio has
no MS-ADPCM decoder. Not yet: 3D/distance attenuation, variant groups, material-specific ricochet.
