//! Drives a test copy of the game: clicks in the menus and camera flights (spec 012).
//! SLOT is the folder of the copy inside the sandbox; its file `display` starts with the X display.
use crate::{land::{H, W}, run, version::files, Res};
use std::{fs, path::Path, process::{Child, Command, Stdio}, thread::sleep, time::Duration};

pub enum Mouse { Move(i32, i32), Down, Up, Sleep(u32) }
use Mouse::*;

/// Where the minimap is on the screen of 1280x800.
const MINIMAP: (usize, usize) = (1074, 580);

/// A tiny Windows program that plays a list of mouse actions with user32 mouse_event. Moving the pointer from
/// outside the game does not work: the game reads the relative moves.
fn program(actions: &[Mouse]) -> Res<Vec<u8>> {
    const BASE: u32 = 0x400000;
    const IMPORTS: u32 = 0x2000;
    let libraries: [(&str, &[&str]); 2] = [("user32.dll", &["mouse_event"]), ("kernel32.dll", &["Sleep", "ExitProcess"])];
    let put = |b: &mut Vec<u8>, at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    // the import section: a descriptor per library, its two tables, then the names
    let descriptors = 20 * (libraries.len() + 1);
    let mut tables = vec![];
    let mut end = descriptors;
    for (_, functions) in &libraries {
        let size = 4 * (functions.len() + 1);
        tables.push((end, end + size));
        end += 2 * size;
    }
    let mut imports = vec![0u8; end];
    let add = |b: &mut Vec<u8>, text: &[u8]| { let at = b.len(); b.extend(text); if b.len() % 2 == 1 { b.push(0) } at as u32 };
    let mut address = vec![];
    for (i, (library, functions)) in libraries.iter().enumerate() {
        let (lookup, table) = tables[i];
        for (j, f) in functions.iter().enumerate() {
            let name = IMPORTS + add(&mut imports, &[b"\0\0", f.as_bytes(), b"\0"].concat());
            put(&mut imports, lookup + 4 * j, name);
            put(&mut imports, table + 4 * j, name);
            address.push(BASE + IMPORTS + (table + 4 * j) as u32);
        }
        let name = IMPORTS + add(&mut imports, &[library.as_bytes(), b"\0"].concat());
        for (k, v) in [IMPORTS + lookup as u32, 0, 0, name, IMPORTS + table as u32].into_iter().enumerate() { put(&mut imports, 20 * i + 4 * k, v) }
    }
    // the code: push the arguments, call
    let mut code: Vec<u8> = vec![];
    let mut call = |function: usize, arguments: &[u32]| {
        for a in arguments.iter().rev() { code.push(0x68); code.extend(a.to_le_bytes()) }
        code.extend([0xff, 0x15]);
        code.extend(address[function].to_le_bytes());
    };
    for a in actions {
        match a {
            Move(x, y) => call(0, &[1, *x as u32, *y as u32, 0, 0]),
            Down => call(0, &[2, 0, 0, 0, 0]),
            Up => call(0, &[4, 0, 0, 0, 0]),
            Sleep(ms) => call(1, &[*ms]),
        }
    }
    call(2, &[0]);
    if code.len() > 0x1000 { return Err("too many mouse actions for one program".into()) }
    let round = |n: usize| n.div_ceil(0x200) * 0x200;
    let (code_size, import_size) = (round(code.len()), round(imports.len()));
    // the headers
    let mut o = vec![0u8; 64];
    o[..2].copy_from_slice(b"MZ");
    put(&mut o, 60, 64);
    let short = |o: &mut Vec<u8>, l: &[u16]| for v in l { o.extend(v.to_le_bytes()) };
    let long = |o: &mut Vec<u8>, l: &[u32]| for v in l { o.extend(v.to_le_bytes()) };
    o.extend(b"PE\0\0");
    short(&mut o, &[0x14c, 2]);
    long(&mut o, &[0, 0, 0]);
    short(&mut o, &[224, 0x103, 0x10b, 6]);
    long(&mut o, &[code_size as u32, import_size as u32, 0, 0x1000, 0x1000, 0x2000, BASE, 0x1000, 0x200]);
    short(&mut o, &[4, 0, 0, 0, 4, 0]);
    long(&mut o, &[0, 0x3000, 0x200, 0]);
    short(&mut o, &[2, 0]);
    long(&mut o, &[0x100000, 0x1000, 0x100000, 0x1000, 0, 16]);
    let mut folders = [0u32; 32];
    (folders[2], folders[3]) = (IMPORTS, descriptors as u32);
    long(&mut o, &folders);
    for (name, length, at, size, from, flags) in [(b".text\0\0\0", code.len(), 0x1000, code_size, 0x200, 0x60000020), (b".idata\0\0", imports.len(), 0x2000, import_size, 0x200 + code_size, 0xC0000040)] {
        o.extend(name);
        long(&mut o, &[length as u32, at, size as u32, from as u32, 0, 0, 0, flags]);
    }
    o.resize(0x200, 0);
    o.extend(&code);
    o.resize(0x200 + code_size, 0);
    o.extend(&imports);
    o.resize(0x200 + code_size + import_size, 0);
    Ok(o)
}

fn mouse(sandbox: &Path, slot: &str, actions: &[Mouse]) -> Res<()> {
    let exe = sandbox.join(slot).join("mouse.exe");
    fs::write(&exe, program(actions)?).map_err(|e| e.to_string())?;
    let ok = Command::new("bash").arg(sandbox.join("wrun.sh")).arg(slot).arg(&exe).stdout(Stdio::null()).stderr(Stdio::null()).status();
    if ok.is_ok_and(|s| s.success()) { Ok(()) } else { Err(format!("the mouse program failed in {slot}")) }
}

/// Clicks points of the menus, in pixels of a 1280x800 picture. Measured: pointer = corner + gain * move.
pub fn click(sandbox: &Path, slot: &str, points: &[(i32, i32)]) -> Res<()> {
    let mut a = vec![];
    for (x, y) in points {
        let (dx, dy) = ((f64::from(x - 106) / 0.0397).round_ties_even() as i32, (f64::from(*y) / 0.0466).round_ties_even() as i32);
        a.extend([Move(-60000, -60000), Sleep(50), Move(-60000, -60000), Sleep(50), Move(dx, dy), Sleep(130), Down, Sleep(90), Up, Sleep(160)]);
    }
    mouse(sandbox, slot, &a)
}

/// Centre and height of the white frame of the camera on the minimap.
fn camera(input: &[&str]) -> Option<(f64, f64, usize)> {
    let crop = format!("crop={W}:{H}:{}:{}", MINIMAP.0, MINIMAP.1);
    let mut a = vec!["-loglevel", "error"];
    a.extend(input);
    a.extend(["-frames:v", "1", "-vf", &crop, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]);
    let b = run("ffmpeg", &a).ok()?;
    let white: Vec<(usize, usize)> = b.chunks(3).enumerate().filter(|(_, c)| c.iter().all(|v| *v > 248)).map(|(i, _)| (i % W, i / W)).collect();
    if white.len() < 12 { return None }
    let range = |f: fn(&(usize, usize)) -> usize| (white.iter().map(f).min().unwrap(), white.iter().map(f).max().unwrap());
    let ((x0, x1), (y0, y1)) = (range(|p| p.0), range(|p| p.1));
    Some(((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0, y1 - y0))
}

fn wait(seconds: f64) { sleep(Duration::from_secs_f64(seconds)) }
fn key(display: &str, action: &str, name: &str) { let _ = Command::new("xdotool").args([action, name]).env("DISPLAY", display).status(); }

/// Flies the camera over a running match, one pass from north to south or back for each x (pixels of the minimap
/// picture, three times the game's). The pointer at the edge of the screen scrolls the map. Saves OUT-<x>-<y>.jpg.
pub fn sweep(sandbox: &Path, slot: &str, out: &Path, columns: &[i64]) -> Res<()> {
    let display = fs::read_to_string(sandbox.join(slot).join("display")).map_err(|e| format!("{slot}: {e}"))?;
    let display = display.split_whitespace().next().ok_or("no display")?;
    let live = ["-f", "x11grab", "-draw_mouse", "0", "-video_size", "1280x800", "-i", display];
    mouse(sandbox, slot, &[Move(-60000, -60000), Sleep(40), Move(500, 3000), Sleep(40)])?;
    for (n, x) in columns.iter().enumerate() {
        for _ in 0..7 {
            let Some((at, _, _)) = camera(&live) else { break };
            let error = *x as f64 / 3.0 - at;
            if error.abs() <= 4.0 { break }
            let k = if error > 0.0 { "Right" } else { "Left" };
            key(display, "keydown", k);
            wait((error.abs() * 0.009).clamp(0.03, 0.6));
            key(display, "keyup", k);
            wait(0.1);
        }
        let folder = sandbox.join(slot).join(format!("sweep-{x}"));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir(&folder).map_err(|e| e.to_string())?;
        let mut film: Child = Command::new("ffmpeg").args(["-loglevel", "error", "-y"]).args(live).args(["-r", "6", "-t", "4.5", "-q:v", "2"]).arg(folder.join("%03d.jpg")).spawn().map_err(|e| e.to_string())?;
        wait(0.3);
        let moved = mouse(sandbox, slot, &[Move(0, if n % 2 == 0 { -60000 } else { 60000 }), Sleep(40)]);
        let _ = film.wait();
        moved?;
        let mut seen: Vec<i64> = vec![];
        for f in files(&folder, ".jpg") {
            let Some((_, y, height)) = camera(&["-i", &f.to_string_lossy()]) else { continue };
            let y = (y * 3.0).round_ties_even() as i64;
            if height >= 20 && seen.iter().all(|o| (y - o).abs() >= 36) {
                seen.push(y);
                fs::rename(&f, format!("{}-{x}-{y}.jpg", out.display())).map_err(|e| e.to_string())?;
            }
        }
        fs::remove_dir_all(&folder).map_err(|e| e.to_string())?;
        println!("{} x {x} views at y {seen:?}", out.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Set EPR_MOUSE_EXE to a program made by the old Python version for the same actions to compare them.
    #[test]
    fn mouse_program() {
        let p = program(&[Move(-60000, -60000), Sleep(40), Move(500, 3000), Down, Sleep(90), Up]).unwrap();
        assert_eq!(p.len(), 0x600);
        if let Ok(f) = std::env::var("EPR_MOUSE_EXE") { assert!(p == fs::read(f).unwrap(), "differs from the Python version") }
    }
}
