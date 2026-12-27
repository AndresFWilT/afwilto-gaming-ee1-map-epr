//! Plays every match of plan.json in the test copies of the game and saves the pictures (spec 008).
//! Needs the test sandbox, which is not in this repository: EE1_SANDBOX, by default ../sandbox next to it.
use crate::{json::Json, land::{pieces, pixels, ORES}, root, run, version::{files, hash, ids, map_hashes, Version}, Res, MAP};
use std::{collections::{HashMap, VecDeque}, fs, path::{Path, PathBuf}, process::{Command, Stdio}, sync::Mutex, thread};

const SIZES: [&str; 6] = ["Tiny", "Small", "Medium", "Large", "Huge", "Gigantic"];
const SLOTS: [&str; 4] = ["A", "B", "C", "D"];

struct Match { tag: String, group: String, size: usize, players: i64, first: bool, route: Vec<i64> }

fn picture(from: &Path, to: &Path, options: &[&str]) -> Res<()> {
    let (from, to) = (from.to_string_lossy(), to.to_string_lossy());
    let mut a = vec!["-loglevel", "error", "-y", "-threads", "1", "-i", &from, "-c:v", "libwebp"];
    a.extend(options);
    a.push(&to);
    run("ffmpeg", &a).map(|_| ())
}
fn stop(sandbox: &Path, slot: &str) { quiet(Command::new("bash").arg(sandbox.join("stop.sh")).arg(slot)) }
fn quiet(c: &mut Command) { let _ = c.stdout(Stdio::null()).stderr(Stdio::null()).status(); }
/// The seconds in "... after 5 s".
fn seconds(out: &str) -> Option<i64> { out.split("after ").nth(1)?.split(' ').next()?.parse().ok() }
fn number(n: usize) -> Json { Json::Num(n as i64) }

/// One match: up to three starts, then its pictures. Gives what captures.json says about it.
fn play(m: &Match, slot: &str, sandbox: &Path, shots: &Path, measure: bool) -> Res<Json> {
    let (mini, full) = (sandbox.join(format!("mini-{}.png", m.tag)), sandbox.join(format!("full-{}.png", m.tag)));
    let (mut failed, mut loading) = (0, None);
    loop {
        let _ = fs::remove_file(&mini);
        let mut c = Command::new("timeout");
        c.args(["60", "bash"]).arg(sandbox.join("play.sh")).args([slot, MAP, &m.size.to_string(), &m.tag, &m.players.to_string()]).stderr(Stdio::null());
        if !m.route.is_empty() { c.env("KEEP", "1"); }
        let out = c.output().map_err(|e| e.to_string())?;
        if mini.exists() { loading = seconds(&String::from_utf8_lossy(&out.stdout)).or(loading); break }
        stop(sandbox, slot);
        failed += 1;
        if failed == 3 { return Err(format!("{}: the match did not start", m.tag)) }
    }
    let saved = shots.join(format!("matches/{}.webp", m.tag));
    let result = (|| {
        picture(&mini, &saved, &["-lossless", "1"])?;
        if m.first { picture(&full, &shots.join(format!("game/{}.webp", m.tag)), &["-quality", "88"])? }
        if !m.route.is_empty() { flight(m, slot, sandbox, shots)? }
        Ok::<(), String>(())
    })();
    if !m.route.is_empty() { stop(sandbox, slot) }
    result?;
    let mut o = vec![("failed_starts".to_string(), number(failed)), ("loading_seconds".into(), loading.map_or(Json::Null, Json::Num))];
    if measure {
        let land = pieces(&pixels(&saved)?).iter().map(|p| {
            let mut l = vec![("land".to_string(), number(p.land))];
            l.extend(ORES.iter().zip(p.ore).map(|((name, _), n)| (name.to_string(), number(n))));
            Json::Map(l)
        }).collect();
        o.push(("land".into(), Json::List(land)));
    }
    Ok(Json::Map(o))
}

fn flight(m: &Match, slot: &str, sandbox: &Path, shots: &Path) -> Res<()> {
    let folder = sandbox.join(slot);
    let views = || files(&folder, ".jpg").into_iter().filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("flight-")));
    for p in views() { let _ = fs::remove_file(p); }
    sweep(sandbox, slot, &folder.join("flight"), &m.route)?;
    for p in views() {
        let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let n: Vec<usize> = name.split('-').skip(1).filter_map(|x| x.parse().ok()).collect();
        let [x, y] = n[..] else { return Err(format!("{name}: strange name")) };
        picture(&p, &shots.join(format!("flight/{}-{x:03}-{y:03}.webp", m.tag)), &["-vf", "scale=960:-2", "-quality", "75"])?;
    }
    Ok(())
}

/// The camera flight is done by the tools that any map uses (`ee1`), which are not in this repository.
fn tool(sandbox: &Path) -> Res<PathBuf> {
    let tool = std::env::var_os("EE1_TOOL").map_or_else(|| sandbox.join("../tools/target/x86_64-unknown-linux-musl/release/ee1"), PathBuf::from);
    if tool.is_file() { Ok(tool) } else { Err(format!("the camera tool is not built: {}", tool.display())) }
}

fn sweep(sandbox: &Path, slot: &str, out: &Path, columns: &[i64]) -> Res<()> {
    let ok = Command::new(tool(sandbox)?).args(["sweep", slot]).arg(out).args(columns.iter().map(i64::to_string)).env("EE1_SANDBOX", sandbox).status();
    if ok.is_ok_and(|s| s.success()) { Ok(()) } else { Err(format!("the camera flight failed in {slot}")) }
}

/// The test copies of the game.
pub fn sandbox() -> Res<PathBuf> {
    let sandbox = std::env::var_os("EE1_SANDBOX").map_or_else(|| root().parent().unwrap().join("sandbox"), PathBuf::from);
    sandbox.canonicalize().ok().filter(|s| s.join("play.sh").exists()).ok_or_else(|| format!("no test sandbox in {}", sandbox.display()))
}

pub fn all(ver: &Version) -> Res<()> {
    let sandbox = sandbox()?;
    tool(&sandbox)?;
    let slots: Vec<&str> = SLOTS.into_iter().filter(|s| sandbox.join(s).is_dir()).collect();
    let mut todo = VecDeque::new();
    for g in ver.groups() {
        let (id, name) = (g.get("id").text(), g.get("size").text());
        let size = SIZES.iter().position(|s| *s == name).ok_or_else(|| format!("plan.json: no size {name}"))?;
        for (n, tag) in ids(g).into_iter().enumerate() {
            let route = if n == 0 { ver.plan.get("flights").get(id).list().iter().map(Json::num).collect() } else { vec![] };
            todo.push_back(Match { tag, group: id.into(), size, players: g.get("players").num(), first: n == 0, route });
        }
    }
    let order: Vec<String> = todo.iter().map(|m| m.tag.clone()).collect();
    let flown: Vec<String> = todo.iter().filter(|m| !m.route.is_empty()).map(|m| m.group.clone()).collect();
    for s in &slots { run("bash", &[&sandbox.join("deploy.sh").to_string_lossy(), s, &root().join("map").to_string_lossy()])?; }
    for d in ["matches", "game", "flight"] {
        if d == "flight" && flown.is_empty() { continue }
        fs::create_dir_all(ver.shots.join(d)).map_err(|e| e.to_string())?;
        for p in files(&ver.shots.join(d), ".webp") { fs::remove_file(p).map_err(|e| e.to_string())? }
    }
    let (todo, done, failed) = (Mutex::new(todo), Mutex::new(HashMap::new()), Mutex::new(vec![]));
    let measure = ver.plan.get("measure").is_true();
    thread::scope(|t| for slot in &slots {
        let (todo, done, failed, sandbox) = (&todo, &done, &failed, &sandbox);
        t.spawn(move || loop {
            let Some(m) = todo.lock().unwrap().pop_front() else { return };
            match play(&m, slot, sandbox, &ver.shots, measure) {
                Ok(j) => { println!("{} ok, loaded in {} s", m.tag, j.get("loading_seconds").num()); done.lock().unwrap().insert(m.tag, j); }
                Err(e) => { println!("FAILED {e}"); failed.lock().unwrap().push(e) }
            }
        });
    });
    let (mut done, failed) = (done.into_inner().unwrap(), failed.into_inner().unwrap());
    if !failed.is_empty() { return Err(failed.join("; ")) }
    let mut pictures = vec![];
    for d in ["matches", "game", "before", "flight"] {
        for p in files(&ver.shots.join(d), ".webp") { pictures.push((p.strip_prefix(&ver.shots).unwrap().to_string_lossy().into_owned(), Json::Text(hash(&p)?))) }
    }
    if let Some(g) = flown.iter().find(|g| !pictures.iter().any(|(p, _)| p.starts_with(&format!("flight/{g}-1-")))) { return Err(format!("the camera flight of {g} gave no pictures")) }
    let matches = order.into_iter().map(|t| { let j = done.remove(&t).unwrap(); (t, j) }).collect();
    let all = Json::Map(vec![("map_files".into(), Json::Map(map_hashes(None)?)), ("matches".into(), Json::Map(matches)), ("pictures".into(), Json::Map(pictures))]);
    fs::write(ver.data.join("captures.json"), all.pretty() + "\n").map_err(|e| e.to_string())?;
    println!("captures.json written");
    Ok(())
}
