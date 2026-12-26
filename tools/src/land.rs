//! Counts the pieces of land on a picture of the minimap.
use crate::{run, Res};
use std::path::Path;

/// The minimap in game pixels.
pub const W: usize = 206;
pub const H: usize = 172;
/// Smaller pieces of land are not counted.
const SMALLEST: usize = 120;
pub const ORES: [(&str, [u8; 3]); 3] = [("gold", [153, 119, 0]), ("iron", [153, 85, 119]), ("stone", [153, 153, 153])];

pub struct Piece { pub land: usize, pub ore: [usize; 3] }

pub fn pixels(picture: &Path) -> Res<Vec<[u8; 3]>> {
    let scale = format!("scale={W}:{H}:flags=neighbor");
    let b = run("ffmpeg", &["-loglevel", "error", "-i", &picture.to_string_lossy(), "-vf", &scale, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])?;
    if b.len() != W * H * 3 { return Err(format!("{}: not a minimap", picture.display())) }
    Ok(b.chunks(3).map(|c| [c[0], c[1], c[2]]).collect())
}

pub fn is_land(c: &[u8; 3]) -> bool {
    let [r, g, b] = c.map(f64::from);
    !(b > r * 1.45 && b > g * 1.12)
}

/// Pieces of land, largest first. Fish markers and thin bridges are not land:
/// most of the 7x7 pixels around must be land too.
pub fn pieces(px: &[[u8; 3]]) -> Vec<Piece> {
    let land: Vec<bool> = px.iter().map(is_land).collect();
    let mut todo: Vec<bool> = (0..W * H).map(|i| {
        let (x, y) = (i % W, i / W);
        let (mut n, mut all) = (0, 0);
        for v in y.saturating_sub(3)..H.min(y + 4) {
            for u in x.saturating_sub(3)..W.min(x + 4) { all += 1; n += land[v * W + u] as usize }
        }
        land[i] && n * 2 > all
    }).collect();
    let mut out = vec![];
    for first in 0..W * H {
        if !todo[first] { continue }
        todo[first] = false;
        let (mut found, mut stack) = (vec![], vec![first]);
        while let Some(i) = stack.pop() {
            found.push(i);
            let x = i % W;
            let near = [(x > 0, i.wrapping_sub(1)), (x < W - 1, i + 1), (i >= W, i.wrapping_sub(W)), (i + W < W * H, i + W)];
            for (inside, k) in near { if inside && todo[k] { todo[k] = false; stack.push(k) } }
        }
        if found.len() >= SMALLEST {
            let ore = ORES.map(|(_, c)| found.iter().filter(|&&i| px[i] == c).count());
            out.push(Piece { land: found.len(), ore });
        }
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.land));
    out
}
