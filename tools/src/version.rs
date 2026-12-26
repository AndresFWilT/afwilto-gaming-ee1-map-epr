//! The saved files of one version and the checks they must pass.
use crate::{codec::sha256, json::Json, root, run, Res};
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}, process::Command};

pub struct Version { pub v: String, pub data: PathBuf, pub shots: PathBuf, pub plan: Json }
pub struct Total { pub text: String, pub ok: usize, pub of: usize, pub failed: Vec<(String, usize, usize)> }
pub struct Inputs { pub cap: Json, pub ana: Json, pub released: Option<String>, pub totals: Vec<Total> }

pub fn label(g: &Json) -> String { format!("{}, {} players", g.get("size").text(), g.get("players").num()) }
pub fn ids(g: &Json) -> Vec<String> { (1..=g.get("matches").num()).map(|i| format!("{}-{i}", g.get("id").text())).collect() }
pub fn read(p: &Path) -> Res<Json> {
    let t = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Json::parse(&t).map_err(|e| format!("{}: {e}", p.display()))
}
pub fn hash(p: &Path) -> Res<String> { Ok(sha256(&fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?)) }
pub fn files(dir: &Path, end: &str) -> Vec<PathBuf> {
    let mut l: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && p.to_string_lossy().ends_with(end)).collect();
    l.sort();
    l
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for p in fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|e| e == "rmv") { out.push(p) }
    }
}
/// The map files as they are now, or as they were in a released version.
pub fn map_hashes(tag: Option<&str>) -> Res<Vec<(String, Json)>> {
    let mut l = vec![];
    if let Some(tag) = tag {
        let r = root().to_string_lossy();
        let names = String::from_utf8(run("git", &["-C", &r, "ls-tree", "-r", "-z", "--name-only", tag, "map"])?).map_err(|e| e.to_string())?;
        for n in names.split('\0').filter(|n| n.ends_with(".rmv")) {
            l.push((n.to_string(), Json::Text(sha256(&run("git", &["-C", &r, "cat-file", "--filters", &format!("{tag}:{n}")])?))));
        }
    } else {
        let mut found = vec![];
        walk(&root().join("map"), &mut found);
        found.sort();
        for p in found { l.push((p.strip_prefix(root()).unwrap().to_string_lossy().into_owned(), Json::Text(hash(&p)?))) }
    }
    Ok(l)
}
fn same(a: &[(String, Json)], b: &[(String, Json)]) -> bool { a.len() == b.len() && a.iter().all(|x| b.contains(x)) }
fn keys(j: &Json) -> BTreeSet<&str> { j.map().iter().map(|(k, _)| k.as_str()).collect() }
fn is_date(t: &str) -> bool { t.len() == 10 && t.bytes().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == b'-' } else { c.is_ascii_digit() }) }

/// A verdict has true or false for every check, and a note.
fn verdict(m: &Json, checks: &Json, name: &str) -> Res<()> {
    let mut want = keys(checks);
    want.insert("note");
    if keys(m) != want { return Err(format!("{name}: wrong fields")) }
    if checks.map().iter().any(|(c, _)| !matches!(m.get(c), Json::Bool(_))) { return Err(format!("{name}: verdicts must be true or false")) }
    if !matches!(m.get("note"), Json::Text(_)) { return Err(format!("{name}: the note must be text")) }
    Ok(())
}

impl Version {
    pub fn open(v: &str) -> Res<Version> {
        let parts: Vec<&str> = v.strip_prefix('v').unwrap_or("").split('.').collect();
        if parts.len() != 3 || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit())) { return Err("the version looks like v1.1.0".into()) }
        let data = root().join("DOCS/releases/data").join(v);
        Ok(Version { v: v.into(), shots: root().join("DOCS/screenshots").join(v), plan: read(&data.join("plan.json"))?, data })
    }
    pub fn groups(&self) -> &[Json] { self.plan.get("groups").list() }
    /// The saved files, if everything in them fits together.
    pub fn inputs(&self) -> Res<Inputs> {
        let (cap, ana, plan) = (read(&self.data.join("captures.json"))?, read(&self.data.join("analysis.json"))?, &self.plan);
        let tagged = Command::new("git").arg("-C").arg(root()).args(["rev-parse", "-q", "--verify", &format!("refs/tags/{}", self.v)]).output().is_ok_and(|o| o.status.success());
        if !same(cap.get("map_files").map(), &map_hashes(tagged.then_some(self.v.as_str()))?) { return Err("the map files are not the ones that were tested: capture again".into()) }
        for (f, h) in cap.get("pictures").map() {
            if hash(&self.shots.join(f)).ok().as_deref() != Some(h.text()) { return Err(format!("picture changed or missing: {f}")) }
        }
        let tags: Vec<String> = self.groups().iter().flat_map(ids).collect();
        let want: BTreeSet<&str> = tags.iter().map(String::as_str).collect();
        let bad: Vec<&str> = keys(ana.get("matches")).symmetric_difference(&want).copied().collect();
        if !bad.is_empty() { return Err(format!("analysis.json must have a verdict for every match: {}", bad.join(", "))) }
        for t in &tags { verdict(ana.get("matches").get(t), plan.get("checks"), t)? }
        let flights: Vec<String> = plan.get("flights").map().iter().map(|(g, _)| format!("{g}-1")).collect();
        if keys(ana.get("flights")) != flights.iter().map(String::as_str).collect() { return Err("analysis.json must have a verdict for every camera flight".into()) }
        for t in &flights { verdict(ana.get("flights").get(t), plan.get("flight_checks"), &format!("flight {t}"))? }
        if keys(ana.get("rejected")) != plan.get("rejected").list().iter().map(Json::text).collect() { return Err("analysis.json must describe every rejected trial".into()) }
        if ana.get("summary").text().is_empty() || ana.get("model").text().is_empty() { return Err("analysis.json needs a summary and the model that wrote it".into()) }
        let log = fs::read_to_string(root().join("CHANGELOG.md")).map_err(|e| e.to_string())?;
        let state = log.lines().find_map(|l| l.strip_prefix(&format!("## [{}] - ", &self.v[1..]))).ok_or("the version is not in CHANGELOG.md")?;
        let released = is_date(state).then(|| state.to_string());
        let mut totals = vec![];
        for (c, text) in plan.get("checks").map() {
            let rows = self.groups().iter().map(|g| (label(g), ids(g).iter().filter(|t| ana.get("matches").get(t).get(c).is_true()).count(), g.get("matches").num() as usize)).collect();
            totals.push(total(text.text().into(), rows));
        }
        for (c, text) in plan.get("flight_checks").map() {
            let rows = self.groups().iter().filter(|g| plan.get("flights").get(g.get("id").text()) != &Json::Null)
                .map(|g| (label(g), ana.get("flights").get(&format!("{}-1", g.get("id").text())).get(c).is_true() as usize, 1)).collect();
            totals.push(total(format!("{} (camera flights)", text.text()), rows));
        }
        Ok(Inputs { cap, ana, released, totals })
    }
}
fn total(text: String, rows: Vec<(String, usize, usize)>) -> Total {
    Total { text, ok: rows.iter().map(|r| r.1).sum(), of: rows.iter().map(|r| r.2).sum(), failed: rows.into_iter().filter(|r| r.1 < r.2).collect() }
}
