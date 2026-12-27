//! Measures on minimaps: how much water a ship reaches, if it can go around the land, and lands that miss resources.
use crate::{land::{pixels, H, ORES, W}, table, Res};
use std::path::Path;

fn name(p: &Path) -> String { p.file_stem().unwrap_or_default().to_string_lossy().into_owned() }

/// Blue is the strongest colour. Fish are olive dots in it, and the camera frame is white.
fn is_sea(c: &[u8; 3]) -> bool {
    let [r, g, b] = c.map(i32::from);
    b > r + 12 && b >= g - 2 && b < 200
}

/// Percent of the water that is in the biggest sea, and how many other seas hold more than 1 %.
pub fn sea(px: &[[u8; 3]]) -> (usize, usize) {
    let mut wet: Vec<bool> = px.iter().map(is_sea).collect();
    let n = (W * H) as isize;
    // fill the single dots inside water; the sides of the picture wrap, which does not matter here
    for _ in 0..2 {
        wet = (0..n).map(|i| {
            let w = W as isize;
            let around = [-1, 1, -w, w, -w - 1, -w + 1, w - 1, w + 1];
            wet[i as usize] || around.iter().filter(|&&d| (0..n).contains(&(i + d)) && wet[(i + d) as usize]).count() >= 5
        }).collect();
    }
    let mut seas = vec![];
    for first in 0..W * H {
        if !wet[first] { continue }
        wet[first] = false;
        let (mut size, mut stack) = (0usize, vec![first]);
        while let Some(i) = stack.pop() {
            size += 1;
            let x = i % W;
            let near = [(x > 0, i.wrapping_sub(1)), (x < W - 1, i + 1), (i >= W, i.wrapping_sub(W)), (i + W < W * H, i + W)];
            for (inside, k) in near { if inside && wet[k] { wet[k] = false; stack.push(k) } }
        }
        seas.push(size);
    }
    seas.sort_unstable_by(|a, b| b.cmp(a));
    let all: usize = seas.iter().sum();
    let Some(&biggest) = seas.first() else { return (0, 0) };
    let cut = seas[1..].iter().filter(|&&s| s * 100 > all).count();
    ((100.0 * biggest as f64 / all as f64).round_ties_even() as usize, cut)
}

/// The sides of the map that the land reaches: 6 or more land dots in a row on the 4th line from the edge.
pub fn around(px: &[[u8; 3]]) -> Vec<&'static str> {
    let reaches = |cells: Vec<usize>| {
        let (mut run, mut best) = (0, 0);
        for i in cells { run = if is_sea(&px[i]) { 0 } else { run + 1 }; best = best.max(run) }
        best >= 6
    };
    let (rows, columns) = (8..H - 8, 8..W - 8);
    [("left", rows.clone().map(|y| y * W + 3).collect()), ("right", rows.map(|y| y * W + W - 4).collect()),
     ("top", columns.clone().map(|x| 3 * W + x).collect()), ("bottom", columns.map(|x| (H - 4) * W + x).collect())]
        .into_iter().filter_map(|(side, cells)| reaches(cells).then_some(side)).collect()
}

/// Lands with players that miss gold, iron, stone or trees, and how many lands have players.
pub fn lone(px: &[[u8; 3]]) -> (usize, Vec<String>) {
    let (mut homes, mut bad) = (0, vec![]);
    for land in table::lands(px).iter().filter(|l| l.players > 0) {
        homes += 1;
        let mut miss: Vec<&str> = ORES.iter().filter(|(_, c)| !land.at.iter().any(|&i| px[i] == *c)).map(|o| o.0).collect();
        // forests are very dark green
        let trees = land.at.iter().map(|&i| px[i]).filter(|&[r, g, b]| r.max(g).max(b) < 48 && g >= r && r > b).count();
        if trees <= 8 { miss.push("trees") }
        if !miss.is_empty() { bad.push(format!("{} player(s) on {} miss {}", land.players, land.size, miss.join(", "))) }
    }
    (homes, bad)
}

pub fn sea_line(p: &Path) -> Res<String> {
    let (share, cut) = sea(&pixels(p)?);
    Ok(format!("{} {share} {cut}", name(p)))
}
pub fn around_line(p: &Path) -> Res<String> {
    let sides = around(&pixels(p)?);
    Ok(format!("{} edge {}", name(p), if sides.is_empty() { "-".into() } else { sides.join(" ") }))
}
pub fn lone_lines(p: &Path) -> Res<String> {
    let (homes, bad) = lone(&pixels(p)?);
    let mut o: Vec<String> = bad.iter().map(|b| format!("   {b}")).collect();
    o.push(format!("{} {homes} lands with players; {}", name(p), if bad.is_empty() { "ok" } else { "BAD" }));
    Ok(o.join("\n"))
}
