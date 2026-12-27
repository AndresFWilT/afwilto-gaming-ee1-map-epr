//! Test and report tool of the map (DOCS/008-report-tool.md, DOCS/012-tools-in-rust.md).
mod capture;
mod codec;
mod game;
mod json;
mod land;
mod measure;
mod pages;
mod preview;
mod table;
mod version;

use std::{fs, path::{Path, PathBuf}, process::{Command, ExitCode}, sync::OnceLock};

pub type Res<T> = Result<T, String>;
pub const MAP: &str = "Earth planet randomizer";

const HELP: &str = "epr capture v1.1.0        play every match of plan.json in the test copies of the game and save the pictures
epr build v1.1.0          make the HTML report and the screenshots page from the saved files
epr check v1.1.0          fail if anything differs from what 'build' makes
epr preview FOLDER OUT    small report of phase 1, from a folder with minimaps, counts.json and texts.json
epr land PICTURE ...      count land and ore on minimaps
epr table PICTURE ...     check minimaps against the island table (spec 003)
epr sea PICTURE ...       percent of the water a ship reaches, and cut-off seas
epr around PICTURE ...    map sides that the land reaches, so a ship cannot go around
epr lone PICTURE ...      lands with players that miss gold, iron, stone or trees
epr click SLOT X Y ...    click points of the menus in a test copy of the game
epr sweep SLOT OUT X ...  fly the camera over a running match, one pass for each X";

/// The repository: the closest folder above that has DOCS and map.
pub fn root() -> &'static Path {
    static R: OnceLock<PathBuf> = OnceLock::new();
    R.get_or_init(|| {
        let here = std::env::current_dir().unwrap_or_default();
        here.ancestors().find(|p| p.join("DOCS").is_dir() && p.join("map").is_dir()).map(Path::to_path_buf)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf())
    })
}

/// The output of a program, or an error with what it said.
pub fn run(program: &str, args: &[&str]) -> Res<Vec<u8>> {
    let o = Command::new(program).args(args).output().map_err(|e| format!("{program}: {e}"))?;
    if o.status.success() { Ok(o.stdout) } else { Err(format!("{program}: {}", String::from_utf8_lossy(&o.stderr).trim())) }
}

fn numbers(l: &[&str]) -> Res<Vec<i64>> { l.iter().map(|x| x.parse().map_err(|_| format!("{x} is not a number"))).collect() }

fn command(args: &[&str]) -> Res<()> {
    match args {
        ["capture", v] => capture::all(&version::Version::open(v)?)?,
        ["build", v] => for (p, text) in pages::all(&version::Version::open(v)?)? {
            fs::write(&p, text).map_err(|e| e.to_string())?;
            println!("written {}", p.strip_prefix(root()).unwrap().display());
        },
        ["check", v] => for (p, text) in pages::all(&version::Version::open(v)?)? {
            let name = p.strip_prefix(root()).unwrap().display().to_string();
            if fs::read_to_string(&p).ok() != Some(text) { return Err(format!("{name} is not what the tool makes")) }
            println!("ok {name}");
        },
        ["preview", folder, out] => preview::make(Path::new(folder), Path::new(out))?,
        ["land", pictures @ ..] if !pictures.is_empty() => for p in pictures {
            let l: Vec<String> = land::pieces(&land::pixels(Path::new(p))?).iter().map(|x| format!("{} {:?}", x.land, x.ore)).collect();
            println!("{p}: {}", l.join(" | "));
        },
        ["table", pictures @ ..] if !pictures.is_empty() => for p in pictures { println!("{}", table::line(Path::new(p))?) },
        ["sea", pictures @ ..] if !pictures.is_empty() => for p in pictures { println!("{}", measure::sea_line(Path::new(p))?) },
        ["around", pictures @ ..] if !pictures.is_empty() => for p in pictures { println!("{}", measure::around_line(Path::new(p))?) },
        ["lone", pictures @ ..] if !pictures.is_empty() => for p in pictures { println!("{}", measure::lone_lines(Path::new(p))?) },
        ["click", slot, points @ ..] if !points.is_empty() && points.len() % 2 == 0 => {
            let n = numbers(points)?;
            game::click(&capture::sandbox()?, slot, &n.chunks(2).map(|p| (p[0] as i32, p[1] as i32)).collect::<Vec<_>>())?
        }
        ["sweep", slot, out, columns @ ..] if !columns.is_empty() => game::sweep(&capture::sandbox()?, slot, Path::new(out), &numbers(columns)?)?,
        _ => return Err(format!("commands:\n{HELP}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match command(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("epr: {e}"); ExitCode::FAILURE }
    }
}
