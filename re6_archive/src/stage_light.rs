//! Typed view of a stage light set `data/stage/<id>/light/<id>.UNK#4B92D51A` (XFS root class
//! `0x4B92D51A`: `mAreaList` + `mLightList`). See `docs/STAGE_LIGHTING.md`.
//!
//! Colors are the native linear HDR values (≈1.0 = full diffuse); positions/ranges are in
//! world centimetres. Only the fields the viewer consumes are decoded; everything else is still
//! reachable through [`crate::xfs`].

use crate::xfs::{Object, Value, Xfs, XfsError};

#[derive(Debug, Clone, PartialEq)]
pub enum LightKind {
    /// `0x7E962EC4`: sky `color` from `dir`, ground `rev_color` from `-dir`.
    Hemisphere { dir: [f32; 3], rev_color: [f32; 3] },
    /// `0x6981E170`: key light; `dir` points toward the light.
    Directional { dir: [f32; 3] },
    /// `0x4EDC18A5`: full color inside `start`, fading to zero at `end`.
    Point { pos: [f32; 3], start: f32, end: f32 },
    /// `0x7FCDF047`: `cone`/`spread` in degrees, `dir` is the beam direction.
    Spot { pos: [f32; 3], dir: [f32; 3], start: f32, end: f32, cone: f32, spread: f32, falloff: f32 },
    /// `0x515EA480`: rectangular area light.
    Rect { pos: [f32; 3], dir: [f32; 3], width: f32, height: f32, end: f32 },
    /// `0x2EB6A8DC`: environment cube / lightmap attenuation.
    Ambient { lightmap_atten: f32, envmap_atten: f32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub kind: LightKind,
    pub name: String,
    /// Native light group (observed: 1 ambient, 2 player hemi, 16/17 set models, 24 enemies,
    /// 26 stage locals). Semantics unverified in the binary.
    pub group: i64,
    pub attr: i64,
    /// Bit `i` = area `i` of [`StageLighting::areas`] (observed; unverified).
    pub area_mask: u32,
    pub color: [f32; 3],
    /// `ShadowGroup0 > 0`.
    pub shadow: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fog {
    pub color: [f32; 3],
    pub density: f32,
    pub start: f32,
    pub end: f32,
}

/// `mFilter.mBloom` — native bloom (`uBloomFilter`). Field offsets from the ctor `0x00f83c80`:
/// `+0x70` colour, `+0x80` dispersion, `+0x84` threshold. The render chain is a hue-preserving
/// bright pass (`CBBloomFilter.w` = threshold, `CBBloomFilter.xyz` = colour) into a 4-level
/// pyramid at screen/(4<<i) blurred by a 15-tap gaussian whose per-level reach doubles, then
/// added back onto the exposed base. See `docs/SHADER_PIPELINE.md` → "Bloom".
#[derive(Debug, Clone, PartialEq)]
pub struct StageBloom {
    /// `mBloomThrethold` (0.4 on s1200) — native-linear HDR threshold on `max(rgb)`.
    pub threshold: f32,
    /// `mBloomDispersion` (1.0 on s1200, engine default 8.0) — gaussian tightness.
    pub dispersion: f32,
    /// `mBloomColor` — additive tint written straight onto the extracted peak; values > 1 boost.
    pub color: [f32; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Area {
    pub name: String,
    pub prio: i64,
    /// `mShapeList` zone AABBs `(min, max)`; empty for `global`.
    pub aabbs: Vec<([f32; 3], [f32; 3])>,
    pub fog: Option<Fog>,
    /// `mFilter.mBloom` when enabled (`uBloomFilter`, ctor `0x00f83c80`).
    pub bloom: Option<StageBloom>,
    /// `mFilter.mToneMap` when enabled (auto-exposure, `uToneMapFilter_update` `0x00f87030`).
    pub tonemap: Option<ToneMap>,
    /// `mFilter.mShadow0.mLightDir` when enabled.
    pub shadow_dir: Option<[f32; 3]>,
    /// `mFilter.mActorLight.mColor` when enabled (character fill, 50–500 cm on s1200).
    pub actor_light: Option<[f32; 3]>,
    /// `mLightHDR` enum (0–3; lightmap range 2^(3-n), see `scene::lightmap_range`).
    pub light_hdr: i64,
    /// `mFilter.mColorCorrect` when enabled.
    pub color_correct: Option<ColorCorrect>,
}

/// One `mCorrectorN` (`uColorCorrectFilter`, matrix builder `FUN_00f780f0`).
#[derive(Debug, Clone, PartialEq)]
pub struct Corrector {
    /// `mType` (switch in `FUN_00f780f0`; 0 = skipped).
    pub kind: i64,
    pub factor: [f32; 4],
    pub factor2: [f32; 4],
}

/// `mColorCorrect`: enabled correctors in order, plus `mGamma`.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorCorrect {
    pub correctors: Vec<Corrector>,
    pub gamma: [f32; 3],
}

/// Native row-major 4×4, row-vector convention (`out = [r g b 1] · M`).
pub type Mat = [[f32; 4]; 4];
const IDENTITY: Mat = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
/// RGB→YCbCr (`DAT_017a6a20`) and back (`DAT_017a6a60`), as stored in BH6.exe.
const TO_YCC: Mat = [[0.29891, -0.16874, 0.5, 0.0], [0.58661, -0.33126, -0.41869, 0.0], [0.11448, 0.5, -0.08131, 0.0], [0.0, 0.0, 0.0, 1.0]];
const FROM_YCC: Mat = [[1.0, 1.0, 1.0, 0.0], [0.0, -0.34414, 1.772, 0.0], [1.402, -0.71414, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

fn mul(a: &Mat, b: &Mat) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..4).map(|k| a[i][k] * b[k][j]).sum()))
}

/// Native brightness split: `f <= .5` scales toward black, above lerps toward white.
fn bright(f: f32) -> (f32, f32) {
    if f <= 0.5 { (f * 2.0, 0.0) } else { (1.0 - (f - 0.5) * 2.0, (f - 0.5) * 2.0) }
}

impl Corrector {
    /// The `FUN_00f780f0` matrix for this corrector; `None` for types not decoded yet
    /// (1, 5, 8, 9, 11–23 exist natively; stage data only uses 2, 3, 4, 6, 7, 10).
    pub fn matrix(&self) -> Option<Mat> {
        let [x, y, z, _] = self.factor;
        let mut m = IDENTITY;
        let luma = |m: Mat| mul(&mul(&TO_YCC, &m), &FROM_YCC);
        Some(match self.kind {
            // Contrast per channel: (c - .5)·2f + .5.
            2 => {
                for (k, f) in [x, y, z].into_iter().enumerate() {
                    m[k][k] = 2.0 * f;
                    m[3][k] = 0.5 - f;
                }
                m
            }
            // Contrast on Y only.
            3 => {
                m[0][0] = 2.0 * x;
                m[3][0] = 0.5 - x;
                luma(m)
            }
            // Saturation per output row toward the equal-weight grey (0.33333, not luma).
            4 => {
                for (k, f) in [x, y, z].into_iter().enumerate() {
                    m[k] = [(1.0 - 2.0 * f) * 0.33333; 4];
                    m[k][k] += 2.0 * f;
                    m[k][3] = 0.0;
                }
                m
            }
            // Brightness per channel.
            6 => {
                for (k, f) in [x, y, z].into_iter().enumerate() {
                    (m[k][k], m[3][k]) = bright(f);
                }
                m
            }
            // Brightness on Y only.
            7 => {
                (m[0][0], m[3][0]) = bright(x);
                luma(m)
            }
            // Levels: (c - lo) / (hi - lo), lo = mFactor, hi = mFactor2.
            10 => {
                for k in 0..3 {
                    let s = 1.0 / (self.factor2[k] - self.factor[k]);
                    m[k][k] = s;
                    m[3][k] = -s * self.factor[k];
                }
                m
            }
            _ => return None,
        })
    }
}

impl ColorCorrect {
    /// Correctors composed in list order (`FUN_00f80dd0`: `M = M · C_i`); unknown types are
    /// skipped and returned so the caller can report them.
    pub fn matrix(&self) -> (Mat, Vec<i64>) {
        let mut skipped = Vec::new();
        let m = self.correctors.iter().fold(IDENTITY, |m, c| match c.matrix() {
            Some(c) => mul(&m, &c),
            None => {
                skipped.push(c.kind);
                m
            }
        });
        (m, skipped)
    }
}

/// `mToneMap` auto-exposure params. Native: `HDRFactor = mid_gray / compress_range · cur`,
/// `cur = clamp(lerp(cur, 1/geomean, bt|dk per frame), min_lum, max_lum)` (`SHADER_PIPELINE.md`).
#[derive(Debug, Clone, PartialEq)]
pub struct ToneMap {
    /// `mToneMapType`; 0 disables exposure (factor 1).
    pub kind: i64,
    pub mid_gray: f32,
    pub min_lum: f32,
    pub max_lum: f32,
    /// `mBtSensitivity`: per-frame lerp toward a brighter scene.
    pub bt_sens: f32,
    /// `mDkSensitivity`: per-frame lerp toward a darker scene.
    pub dk_sens: f32,
    pub compress_range: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StageLighting {
    pub areas: Vec<Area>,
    pub lights: Vec<Light>,
}

fn f(o: &Object, name: &str) -> Option<f32> {
    match o.first(name)? {
        Value::F32(v) => Some(*v),
        Value::F64(v) => Some(*v as f32),
        Value::Int(v) => Some(*v as f32),
        _ => None,
    }
}
fn i(o: &Object, name: &str) -> i64 {
    match o.first(name) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    }
}
fn on(o: &Object) -> bool {
    matches!(o.first("mEnable"), Some(Value::Bool(true)))
}
fn array<'a>(o: &'a Object, list: &str) -> impl Iterator<Item = &'a Object> {
    o.obj(list)
        .and_then(|l| l.get("mpArray"))
        .unwrap_or(&[])
        .iter()
        .filter_map(|v| match v {
            Value::Object(o) => Some(o),
            _ => None,
        })
}
fn raw_aabb(o: &Object) -> Option<([f32; 3], [f32; 3])> {
    let Some(Value::Raw(b)) = o.first("mAABB") else { return None };
    if b.len() < 32 {
        return None;
    }
    let g = |k: usize| f32::from_le_bytes(b[k * 4..k * 4 + 4].try_into().unwrap());
    Some(([g(0), g(1), g(2)], [g(4), g(5), g(6)]))
}

impl StageLighting {
    pub fn parse(data: &[u8]) -> Result<Self, XfsError> {
        let x = Xfs::parse(data)?;
        let areas = array(&x.root, "mAreaList").map(Area::from_xfs).collect();
        let lights = array(&x.root, "mLightList").filter_map(Light::from_xfs).collect();
        Ok(Self { areas, lights })
    }

    /// The highest-priority area whose zone contains `p`, else `global` (index 0).
    pub fn area_index_at(&self, p: [f32; 3]) -> usize {
        let inside = |(lo, hi): &([f32; 3], [f32; 3])| (0..3).all(|k| lo[k] <= p[k] && p[k] <= hi[k]);
        self.areas
            .iter()
            .enumerate()
            .filter(|(_, a)| a.aabbs.iter().any(inside))
            .max_by_key(|(_, a)| a.prio)
            .map_or(0, |(i, _)| i)
    }

    pub fn area_at(&self, p: [f32; 3]) -> Option<&Area> {
        self.areas.get(self.area_index_at(p))
    }
}

impl Area {
    fn from_xfs(o: &Object) -> Self {
        let filter = o.obj("mFilter");
        let sub = |n: &str| filter.and_then(|f| f.obj(n)).filter(|s| on(s));
        let mut aabbs = Vec::new();
        for shape in o.obj("mShapeList").and_then(|l| l.get("mpArray")).unwrap_or(&[]) {
            if let Value::Object(s) = shape {
                s.walk(&mut |z| aabbs.extend(raw_aabb(z)));
            }
        }
        Area {
            name: o.str("mAreaName").unwrap_or("").into(),
            prio: i(o, "mPrio"),
            aabbs,
            fog: sub("mColorFog").map(|c| Fog {
                color: c.vec3("mColor").unwrap_or_default(),
                density: f(c, "mDensity").unwrap_or(1.0),
                start: f(c, "mStart").unwrap_or(0.0),
                end: f(c, "mEnd").unwrap_or(0.0),
            }),
            bloom: sub("mBloom").map(|b| StageBloom {
                threshold: f(b, "mBloomThrethold").unwrap_or(1.0),
                dispersion: f(b, "mBloomDispersion").unwrap_or(8.0),
                color: b.vec3("mBloomColor").unwrap_or([1.0; 3]),
            }),
            tonemap: sub("mToneMap").map(|t| ToneMap {
                kind: i(t, "mToneMapType"),
                mid_gray: f(t, "mMidGray").unwrap_or(0.18),
                min_lum: f(t, "mMinLuminance").unwrap_or(0.1),
                max_lum: f(t, "mMaxLuminance").unwrap_or(7.0),
                bt_sens: f(t, "mBtSensitivity").unwrap_or(0.05),
                dk_sens: f(t, "mDkSensitivity").unwrap_or(0.05),
                compress_range: f(t, "mCompressRange").unwrap_or(1.0),
            }),
            shadow_dir: sub("mShadow0").and_then(|s| s.vec3("mLightDir")),
            actor_light: sub("mActorLight").and_then(|a| a.vec3("mColor")),
            light_hdr: if o.first("mLightHDR").is_some() { i(o, "mLightHDR") } else { 3 },
            color_correct: sub("mColorCorrect").map(|c| {
                let v4 = |o: &Object, n: &str| match o.first(n) {
                    Some(Value::Vec(v)) => std::array::from_fn(|k| v.get(k).copied().unwrap_or(0.0)),
                    _ => [0.0; 4],
                };
                ColorCorrect {
                    correctors: (0..4)
                        .filter_map(|n| c.obj(&format!("mCorrector{n}")))
                        .filter(|k| on(k) && i(k, "mType") != 0)
                        .map(|k| Corrector { kind: i(k, "mType"), factor: v4(k, "mFactor"), factor2: v4(k, "mFactor2") })
                        .collect(),
                    gamma: c.vec3("mGamma").unwrap_or([1.0; 3]),
                }
            }),
        }
    }
}

impl Light {
    fn from_xfs(o: &Object) -> Option<Self> {
        let v = |n: &str| o.vec3(n).unwrap_or_default();
        let g = |n: &str| f(o, n).unwrap_or(0.0);
        let kind = match o.class_hash {
            0x7E962EC4 => LightKind::Hemisphere { dir: v("mDir"), rev_color: v("mRevColor") },
            0x6981E170 => LightKind::Directional { dir: v("mDir") },
            0x4EDC18A5 => LightKind::Point { pos: v("mPos"), start: g("mStart"), end: g("mEnd") },
            0x7FCDF047 => LightKind::Spot {
                pos: v("mPos"),
                dir: v("mDir"),
                start: g("mStart"),
                end: g("mEnd"),
                cone: g("mCone"),
                spread: g("mSpread"),
                falloff: g("mFalloff"),
            },
            0x515EA480 => LightKind::Rect {
                pos: v("mPos"),
                dir: v("mDir"),
                width: g("mWidth"),
                height: g("mHeight"),
                end: g("mDecreaseEnd").max(g("mIncreaseEnd")),
            },
            0x2EB6A8DC => LightKind::Ambient {
                lightmap_atten: g("mLightMapAtten"),
                envmap_atten: g("mEnvMapAtten"),
            },
            _ => return None,
        };
        Some(Light {
            kind,
            name: o.str("mName").unwrap_or("").into(),
            group: i(o, "mGroup"),
            attr: i(o, "mAttr"),
            area_mask: i(o, "mAreaNo") as u32,
            color: v("mColor"),
            shadow: g("ShadowGroup0") > 0.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(m: &Mat, c: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|j| c[0] * m[0][j] + c[1] * m[1][j] + c[2] * m[2][j] + m[3][j])
    }

    #[test]
    fn corrector_matrices() {
        let cc = |kind, f: f32, f2: f32| Corrector { kind, factor: [f; 4], factor2: [f2; 4] };
        let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 2e-3);
        let c = [0.2, 0.5, 0.8];
        // Neutral factors are identity for every decoded type.
        for k in [2, 3, 4, 6, 7] {
            assert!(near(apply(&cc(k, 0.5, 1.0).matrix().unwrap(), c), c), "type {k}");
        }
        assert!(near(apply(&cc(10, 0.0, 1.0).matrix().unwrap(), c), c));
        // Contrast 0.6 → slope 1.2 about 0.5; levels [0.1, 0.9]; saturation 0 → grey.
        assert!(near(apply(&cc(2, 0.6, 1.0).matrix().unwrap(), c), [0.14, 0.5, 0.86]));
        assert!(near(apply(&cc(10, 0.1, 0.9).matrix().unwrap(), c), [0.125, 0.5, 0.875]));
        assert!(near(apply(&cc(4, 0.0, 1.0).matrix().unwrap(), c), [0.5; 3]));
        // Y contrast keeps grey grey; brightness 1.0 → white.
        assert!(near(apply(&cc(3, 0.7, 1.0).matrix().unwrap(), [0.5; 3]), [0.5; 3]));
        assert!(near(apply(&cc(6, 1.0, 1.0).matrix().unwrap(), c), [1.0; 3]));
        assert_eq!(cc(9, 0.5, 1.0).matrix(), None);
    }
    #[test]
    fn s1200_light_set() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/s1200/data/stage/s1200/light/s1200.UNK#4B92D51A");
        let Ok(d) = std::fs::read(p) else { return };
        let s = StageLighting::parse(&d).unwrap();
        assert_eq!(s.areas.len(), 7);
        assert_eq!(s.areas[0].name, "global");
        assert!(s.areas.iter().all(|a| a.light_hdr == 3));
        assert_eq!(s.lights.len(), 123);
        let fog = s.areas[0].fog.as_ref().unwrap();
        assert_eq!((fog.start, fog.end), (300.0, 5000.0));
        assert_eq!(s.areas[0].actor_light, Some([0.447632, 0.575, 0.425]));
        let tm = s.areas[0].tonemap.as_ref().unwrap();
        assert_eq!((tm.kind, tm.mid_gray, tm.min_lum, tm.max_lum), (1, 0.15, 0.1, 7.0));
        assert_eq!((tm.bt_sens, tm.dk_sens, tm.compress_range), (0.05, 0.05, 1.0));
        assert!(s.areas[1].aabbs.len() >= 1);
        let cc = s.areas[0].color_correct.as_ref().unwrap();
        assert_eq!(cc.correctors.iter().map(|c| c.kind).collect::<Vec<_>>(), [2, 4, 10, 7]);
        assert_eq!(cc.gamma, [0.95; 3]);
        let (m, skipped) = cc.matrix();
        assert!(skipped.is_empty());
        // Factors 0.5 / 0.45 / levels 0..1 / 0.5: only the 0.45 desaturation acts.
        let out = apply(&m, [1.0, 0.0, 0.0]);
        assert!((out[0] - 0.9333).abs() < 1e-3 && (out[1] - 0.0333).abs() < 1e-3, "{out:?}");
        let red = s.lights.iter().find(|l| l.name == "1_red").unwrap();
        assert!(matches!(red.kind, LightKind::Point { start: 100.0, end: 130.0, .. }));
        assert_eq!(red.area_mask, 2);
        assert_ne!(red.area_mask & (1 << s.area_index_at([0.0, 0.0, 0.0])), 0);
        assert_eq!(s.area_index_at([0.0, 0.0, 0.0]), 1);
        assert_eq!(s.area_at([0.0, 0.0, 0.0]).unwrap().name, "1_Plat");
        assert_eq!(s.area_index_at([0.0, 1.0e6, 0.0]), 0);
        assert_eq!(s.area_at([0.0, 1.0e6, 0.0]).unwrap().name, "global");
    }
}
