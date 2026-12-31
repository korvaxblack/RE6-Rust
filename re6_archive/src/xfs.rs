//! MT Framework `XFS` reflection-serialised object files (`.lot` layouts and many other
//! property-container resources). See `LAYOUT_FORMAT.md`.
//!
//! ```text
//! 0x00 "XFS\0"  u16 major(15) u16 minor(5)  u32 ?(41)  u32 0
//! 0x10 u32 def_count   0x14 u32 def_region_size (data starts at 0x18 + this)
//! 0x18 def_count × u32 offsets (relative to 0x18) to class defs:
//!      u32 class_hash, u32 prop_count, prop_count × 24B {u32 name_off(rel 0x18), u8 type,
//!      u8 attr (0x20 = array), u16 size, 16B runtime zeros}
//! data: one object.
//!   object  = u16 tag (def_index << 1 | 1), u16 id, u32 byte_size, then each prop of the def:
//!             u32 count, then `count` values (scalars are written even when not arrays).
//!   tag & 1 == 0 → null reference, header only (4 bytes).
//! ```
//! Value encodings by type: 1/2 class/classref = nested object; 3 bool u8; 4 u8; 5 u16;
//! 6 u32; 7 u64; 8 s8; 9 s16; 0xA s32; 0xB s64; 0xC f32; 0xD f64; 0xE string (NUL-terminated);
//! 0x14 vector3 (16B, w pad); 0x15 vector4; 0x16 quaternion; 0x13 matrix (64B).
//! Type 0x80 resource refs encode a u8 tag followed by NUL-terminated resource type and path strings.
//! Values are packed (no alignment).

#[derive(Debug, Clone)]
pub struct PropDef { pub name: String, pub ty: u8, pub attr: u8, pub size: u16 }

#[derive(Debug, Clone)]
pub struct ClassDef { pub hash: u32, pub props: Vec<PropDef> }

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Object(Object),
    Bool(bool),
    Int(i64),
    F32(f32),
    F64(f64),
    Str(String),
    ResourceRef { tag: u8, resource_type: String, path: String },
    Vec(Vec<f32>),
    Raw(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub class_hash: u32,
    pub id: u16,
    pub props: Vec<(String, Vec<Value>)>,
}

impl Object {
    pub fn get(&self, name: &str) -> Option<&[Value]> {
        self.props.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_slice())
    }
    pub fn first(&self, name: &str) -> Option<&Value> { self.get(name)?.first() }
    pub fn str(&self, name: &str) -> Option<&str> {
        match self.first(name)? { Value::Str(s) => Some(s), _ => None }
    }
    pub fn vec3(&self, name: &str) -> Option<[f32; 3]> {
        match self.first(name)? { Value::Vec(v) if v.len() >= 3 => Some([v[0], v[1], v[2]]), _ => None }
    }
    pub fn obj(&self, name: &str) -> Option<&Object> {
        match self.first(name)? { Value::Object(o) => Some(o), _ => None }
    }
    /// Depth-first visit of this object and every nested object.
    pub fn walk<'a>(&'a self, f: &mut impl FnMut(&'a Object)) {
        f(self);
        for (_, vs) in &self.props { for v in vs { if let Value::Object(o) = v { o.walk(f) } } }
    }
}

#[derive(Debug)]
pub struct XfsError(pub String);
impl std::fmt::Display for XfsError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for XfsError {}

#[derive(Debug, Clone)]
pub struct Xfs { pub defs: Vec<ClassDef>, pub root: Object }

struct Rd<'a> { d: &'a [u8], p: usize }
impl Rd<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], XfsError> {
        let s = self.d.get(self.p..self.p + n).ok_or_else(|| XfsError(format!("truncated at {:#x}", self.p)))?;
        self.p += n;
        Ok(s)
    }
    fn u16(&mut self) -> Result<u16, XfsError> { Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap())) }
    fn u32(&mut self) -> Result<u32, XfsError> { Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    fn cstr(&mut self) -> Result<String, XfsError> {
        let start = self.p;
        let len = self.d.get(start..).and_then(|tail| tail.iter().position(|&b| b == 0))
            .ok_or_else(|| XfsError("unterminated string".into()))?;
        self.p += len + 1;
        Ok(String::from_utf8_lossy(&self.d[start..start + len]).into_owned())
    }
}

fn u32_at(d: &[u8], o: usize) -> Result<u32, XfsError> {
    d.get(o..o + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).ok_or_else(|| XfsError("truncated header".into()))
}
fn cstr(d: &[u8], o: usize) -> String {
    let e = d[o..].iter().position(|&b| b == 0).map_or(d.len(), |n| o + n);
    String::from_utf8_lossy(&d[o..e]).into_owned()
}

impl Xfs {
    pub fn parse(d: &[u8]) -> Result<Self, XfsError> {
        if d.get(..4) != Some(b"XFS\0") { return Err(XfsError("bad magic".into())) }
        let n = u32_at(d, 0x10)? as usize;
        let data = 0x18 + u32_at(d, 0x14)? as usize;
        let mut defs = Vec::with_capacity(n);
        for i in 0..n {
            let b = 0x18 + u32_at(d, 0x18 + 4 * i)? as usize;
            let (hash, pc) = (u32_at(d, b)?, u32_at(d, b + 4)? as usize);
            let props = (0..pc).map(|k| {
                let p = b + 8 + k * 24;
                let no = u32_at(d, p)? as usize;
                Ok(PropDef { name: cstr(d, 0x18 + no), ty: d[p + 4], attr: d[p + 5], size: u16::from_le_bytes([d[p + 6], d[p + 7]]) })
            }).collect::<Result<_, XfsError>>()?;
            defs.push(ClassDef { hash, props });
        }
        let mut r = Rd { d, p: data };
        let root = match read_obj(&defs, &mut r)? {
            Value::Object(o) => o,
            _ => return Err(XfsError("null root".into())),
        };
        Ok(Xfs { defs, root })
    }
}

fn read_obj(defs: &[ClassDef], r: &mut Rd) -> Result<Value, XfsError> {
    let tag = r.u16()?;
    let id = r.u16()?;
    if tag & 1 == 0 { return Ok(Value::Null) }
    let def = defs.get((tag >> 1) as usize).ok_or_else(|| XfsError(format!("bad def index {} at {:#x}", tag >> 1, r.p)))?;
    let size = r.u32()? as usize;
    let end = r.p + size - 4; // size counts itself
    let mut props = Vec::with_capacity(def.props.len());
    for pd in &def.props {
        let count = r.u32()? as usize;
        let mut vs = Vec::with_capacity(count.min(4096));
        for _ in 0..count { vs.push(read_val(defs, pd, r)?) }
        props.push((pd.name.clone(), vs));
    }
    if r.p != end {
        return Err(XfsError(format!("object {:08x} size mismatch: at {:#x}, expected {:#x}", def.hash, r.p, end)));
    }
    Ok(Value::Object(Object { class_hash: def.hash, id, props }))
}

fn read_val(defs: &[ClassDef], pd: &PropDef, r: &mut Rd) -> Result<Value, XfsError> {
    let f = |b: &[u8]| -> Vec<f32> { b.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() };
    Ok(match pd.ty {
        1 | 2 => read_obj(defs, r)?,
        3 => Value::Bool(r.take(1)?[0] != 0),
        4 => Value::Int(r.take(1)?[0] as i64),
        5 => Value::Int(r.u16()? as i64),
        6 => Value::Int(r.u32()? as i64),
        7 => Value::Int(u64::from_le_bytes(r.take(8)?.try_into().unwrap()) as i64),
        8 => Value::Int(r.take(1)?[0] as i8 as i64),
        9 => Value::Int(r.u16()? as i16 as i64),
        0xA => Value::Int(r.u32()? as i32 as i64),
        0xB => Value::Int(i64::from_le_bytes(r.take(8)?.try_into().unwrap())),
        0xC => Value::F32(f32::from_le_bytes(r.take(4)?.try_into().unwrap())),
        0xD => Value::F64(f64::from_le_bytes(r.take(8)?.try_into().unwrap())),
        0xE | 0xF => Value::Str(r.cstr()?),
        0x10..=0x16 => Value::Vec(f(r.take(pd.size as usize)?)),
        0x80 => Value::ResourceRef { tag: r.take(1)?[0], resource_type: r.cstr()?, path: r.cstr()? },
        _ => Value::Raw(r.take(pd.size as usize)?.to_vec()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_resource_ref_value() {
        let mut d = b"XFS\0".to_vec();
        d.extend_from_slice(&15u16.to_le_bytes());
        d.extend_from_slice(&10u16.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        let data_offset = 4 + 8 + 24 + b"resource\0".len();
        d.extend_from_slice(&(data_offset as u32).to_le_bytes());
        d.extend_from_slice(&4u32.to_le_bytes());
        d.extend_from_slice(&0x1234_5678u32.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        d.extend_from_slice(&36u32.to_le_bytes());
        d.push(0x80);
        d.push(0);
        d.extend_from_slice(&4u16.to_le_bytes());
        d.extend_from_slice(&[0; 16]);
        d.extend_from_slice(b"resource\0");
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&0u16.to_le_bytes());
        let value_len = 1 + b"rTexture\0".len() + b"data/foo\0".len();
        d.extend_from_slice(&((4 + 4 + value_len) as u32).to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        d.push(2);
        d.extend_from_slice(b"rTexture\0data/foo\0");

        let xfs = Xfs::parse(&d).unwrap();
        assert_eq!(xfs.root.first("resource"), Some(&Value::ResourceRef {
            tag: 2,
            resource_type: "rTexture".into(),
            path: "data/foo".into(),
        }));
    }
}
