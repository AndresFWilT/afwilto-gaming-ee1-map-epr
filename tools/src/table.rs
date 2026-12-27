//! Checks minimaps against the island table of spec 003: lands, who stands on each one, islands with ore, closed lakes.
use crate::{land::{is_land, pixels, H, ORES, W}, Res};
use std::path::Path;

/// The colour of each player on the minimap. The eighth one is not known.
const PLAYERS: [[u8; 3]; 7] = [[0, 0, 255], [153, 0, 0], [136, 0, 136], [153, 85, 0], [153, 153, 0], [0, 153, 153], [0, 102, 0]];
/// Fewest and most islands for 2 to 8 players. The fewest is also how many must have ore.
const ISLANDS: [(usize, usize); 7] = [(1, 1), (1, 2), (2, 2), (2, 3), (3, 3), (3, 4), (4, 5)];
const SMALLEST: usize = 120;

pub struct Land { pub size: usize, pub players: usize, pub ores: usize, pub at: Vec<usize> }

/// The pixels at most `r` away, inside the map.
fn near(i: usize, r: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % W, i / W);
    (y.saturating_sub(r)..H.min(y + r + 1)).flat_map(move |v| (x.saturating_sub(r)..W.min(x + r + 1)).map(move |u| v * W + u))
}
/// Drops lines thinner than about half of a 5x5 square.
fn solid(on: &[bool]) -> Vec<bool> {
    (0..W * H).map(|i| {
        let (n, all) = near(i, 2).fold((0, 0), |(n, all), j| (n + on[j] as usize, all + 1));
        on[i] && n * 2 > all
    }).collect()
}
/// Groups of pixels that touch side by side.
fn groups(on: &[bool]) -> Vec<Vec<usize>> {
    let (mut todo, mut out) = (on.to_vec(), vec![]);
    for first in 0..W * H {
        if !todo[first] { continue }
        todo[first] = false;
        let (mut found, mut k) = (vec![first], 0);
        while k < found.len() {
            let i = found[k];
            k += 1;
            for j in near(i, 1).filter(|j| j % W == i % W || j / W == i / W) { if todo[j] { todo[j] = false; found.push(j) } }
        }
        out.push(found);
    }
    out
}
pub fn lands(px: &[[u8; 3]]) -> Vec<Land> {
    let on: Vec<bool> = px.iter().map(|c| is_land(c) || PLAYERS.contains(c)).collect();
    let mut l: Vec<Land> = groups(&solid(&on)).iter().filter(|m| m.len() >= SMALLEST).map(|m| {
        let count = |c: &[u8; 3]| m.iter().filter(|&&i| px[i] == *c).count();
        Land { size: m.len(), players: PLAYERS.iter().filter(|c| count(c) >= 3).count(), ores: ORES.iter().filter(|(_, c)| count(c) > 0).count(), at: m.clone() }
    }).collect();
    l.sort_by_key(|x| std::cmp::Reverse((x.size, x.players, x.ores)));
    l
}
/// Size of the biggest water that the land closes in. Straits of 2 pixels count as closed.
pub fn lake(px: &[[u8; 3]]) -> usize {
    let land = solid(&px.iter().map(is_land).collect::<Vec<_>>());
    let wet: Vec<bool> = (0..W * H).map(|i| !near(i, 1).any(|j| land[j])).collect();
    groups(&wet).iter().filter(|g| !g.iter().any(|&i| i % W == 0 || i % W == W - 1 || i / W == 0 || i / W == H - 1)).map(Vec::len).max().unwrap_or(0)
}
/// One line per picture. The number of players comes from the name: ...<players>-<n>.png or ...<players>p-<n>.png
pub fn line(p: &Path) -> Res<String> {
    let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let players = name.rsplit_once('-').and_then(|(a, _)| a.trim_end_matches('p').chars().last()).and_then(|c| c.to_digit(10)).filter(|n| (2..=8).contains(n))
        .ok_or_else(|| format!("{name}: no number of players in the name"))? as usize;
    let px = pixels(p)?;
    let (all, water, (min, max)) = (lands(&px), lake(&px), ISLANDS[players - 2]);
    let (home, islands): (Vec<&Land>, Vec<&Land>) = all.iter().partition(|l| l.players > 0);
    let rich = islands.iter().filter(|l| l.ores > 0).count();
    let wrong: Vec<&str> = [("few islands", islands.len() < min), ("too many islands", islands.len() > max), ("few with resources", rich < min), ("lake", 300 < water && water < 4000)]
        .into_iter().filter(|w| w.1).map(|w| w.0).collect();
    let list = |l: &[&Land], f: fn(&Land) -> usize| l.iter().map(|x| format!("{}:{}", x.size, f(x))).collect::<Vec<_>>().join(" ");
    Ok(format!("{name} {players}p | continents {} | islands {} | lake {water} | {}", list(&home, |l| l.players), list(&islands, |l| l.ores), if wrong.is_empty() { "ok".into() } else { wrong.join(", ") }))
}
