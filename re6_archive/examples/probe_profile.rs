//! ASCII side profile (X → columns, Z ↓ rows, 2 cm cells) of a .mod's LOD0 vertices; each cell shows
//! the dominant bone index (hex). Locates trigger/grip/forend in weapon space.
use re6_archive::model::Model;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let d = std::fs::read(&p).unwrap();
    let m = Model::parse(&d).unwrap();
    let mut grid = std::collections::BTreeMap::<(i32, i32), char>::new();
    for (dp, mp) in m.decode(&d).unwrap().iter().zip(&m.primitives) {
        if !mp.in_lod0() || mp.is_shadow_shell() { continue }
        for v in &dp.vertices {
            let c = ((v.position[0] / 2.0).floor() as i32, (v.position[2] / 2.0).floor() as i32);
            let j = v.joints[0] as usize;
            let ch = if v.weights[0] > 0.5 && j > 0 { char::from_digit(m.bones[j].id as u32 % 36, 36).unwrap() } else { '#' };
            let e = grid.entry(c).or_insert(ch);
            if *e == '#' { *e = ch }
        }
    }
    let (x0, x1) = (grid.keys().map(|k| k.0).min().unwrap(), grid.keys().map(|k| k.0).max().unwrap());
    let (z0, z1) = (grid.keys().map(|k| k.1).min().unwrap(), grid.keys().map(|k| k.1).max().unwrap());
    println!("x {}..{} cm (col 0 = x {}), z rows top {} cm", x0 * 2, x1 * 2 + 2, x0 * 2, z1 * 2);
    for z in (z0..=z1).rev() {
        let row: String = (x0..=x1).map(|x| if x == 0 && z == 0 { 'O' } else { *grid.get(&(x, z)).unwrap_or(&'.') }).collect();
        println!("{:4} {row}", z * 2);
    }
}
