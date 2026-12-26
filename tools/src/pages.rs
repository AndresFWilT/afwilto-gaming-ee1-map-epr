//! Builds the HTML report and the screenshots page (spec 008).
use crate::{codec::{base64, escape as e}, json::Json, version::{ids, label, Inputs, Version}, Res, MAP, root};
use std::{fmt::Write, fs, path::PathBuf};

const CSS: &str = include_str!("report.css");
const JS: &str = include_str!("report.js");
const MEASURED: &str = "Counted by the tool on the minimap: ore markers on each island. An island that touches the coast counts as continent.";
const KEY: [(&str, &str); 8] = [("5f6e78", "Snow"), ("34502a", "Grassland"), ("5e4a22", "Dry land"), ("132204", "Forest"), ("c08a10", "Gold"), ("a8597c", "Iron"), ("a5a5a5", "Stone"), ("6b7a45", "Animals and fish")];

pub fn all(ver: &Version) -> Res<Vec<(PathBuf, String)>> {
    let i = ver.inputs()?;
    Ok(vec![(root().join(format!("DOCS/releases/{}.html", ver.v)), html(ver, &i)?), (ver.shots.join("README.md"), markdown(ver, &i))])
}

/// Islands per group: how many, with ore, with two or more kinds of ore.
fn measured(ver: &Version, i: &Inputs) -> Vec<(String, [usize; 3])> {
    if !ver.plan.get("measure").is_true() { return vec![] }
    let mut rows: Vec<(String, [usize; 3])> = ver.groups().iter().map(|g| {
        let mut n = [0; 3];
        for t in ids(g) {
            for p in i.cap.get("matches").get(&t).get("land").list().iter().skip(1) {
                let kinds = ["gold", "iron", "stone"].iter().filter(|o| p.get(o).num() > 0).count();
                n = [n[0] + 1, n[1] + (kinds > 0) as usize, n[2] + (kinds > 1) as usize];
            }
        }
        (label(g), n)
    }).collect();
    let all = [0, 1, 2].map(|k| rows.iter().map(|r| r.1[k]).sum());
    rows.push(("All".into(), all));
    rows
}

struct Support { label: String, priority: String, played: i64, loading: String, missing: String }
/// Spec 009, one row per group.
fn supported(ver: &Version, i: &Inputs) -> Vec<Support> {
    let need = ver.plan.get("required");
    if need.map().is_empty() { return vec![] }
    ver.groups().iter().map(|g| {
        let (ids, priority) = (ids(g), g.get("priority").text());
        let missing: Vec<&str> = need.get(priority).list().iter().map(Json::text)
            .filter(|c| !ids.iter().all(|t| i.ana.get("matches").get(t).get(c).is_true())).map(|c| ver.plan.get("checks").get(c).text()).collect();
        let slow: Vec<&Json> = ids.iter().map(|t| i.cap.get("matches").get(t).get("loading_seconds")).collect();
        let loading = if slow.contains(&&Json::Null) { "?".into() } else { slow.iter().map(|s| s.num()).max().unwrap_or(0).to_string() };
        Support { label: label(g), priority: priority.into(), played: g.get("matches").num(), loading, missing: missing.join("; ") }
    }).collect()
}

fn has_flight(ver: &Version, g: &Json) -> bool { ver.plan.get("flights").get(g.get("id").text()) != &Json::Null }
fn flight_pictures<'a>(i: &'a Inputs, g: &Json) -> Vec<&'a str> {
    let start = format!("flight/{}-1-", g.get("id").text());
    i.cap.get("pictures").map().iter().map(|(f, _)| f.as_str()).filter(|f| f.starts_with(&start)).collect()
}

fn markdown(ver: &Version, i: &Inputs) -> String {
    let (ana, plan) = (&i.ana, &ver.plan);
    let mut o: Vec<String> = vec![format!("# Screenshots - {}", ver.v), String::new(), ana.get("summary").text().into(), String::new(),
        format!("{} matches. Pictures and totals by `{}`; verdicts and texts by {}.", i.cap.get("matches").map().len(), if ver.v == "v1.1.0" { "tools/report.py" } else { "epr" }, ana.get("model").text()),
        String::new(), "| Check | Result |".into(), "|---|---|".into()];
    let mut add = |l: &[&str]| o.extend(l.iter().map(|x| x.to_string()));
    for t in &i.totals { add(&[&format!("| {} | {} of {} |", t.text, t.ok, t.of)]) }
    let sup = supported(ver, i);
    if !sup.is_empty() { add(&["", "## Players per map size", "Priorities and what each one must meet: DOCS/009. Loading is the slowest match, in seconds.", "", "| Matches | Priority | Played | Loading | Result |", "|---|---|---|---|---|"]) }
    for s in sup {
        let result = if s.missing.is_empty() { "Meets it".into() } else { format!("Not met: {}", s.missing) };
        add(&[&format!("| {} | {} | {} | {} | {result} |", s.label, s.priority, s.played, s.loading)]);
    }
    let isl = measured(ver, i);
    if !isl.is_empty() { add(&["", "## Islands", MEASURED, "", "| Matches | Islands | With ore | Two or more kinds of ore |", "|---|---|---|---|"]) }
    for (l, [a, b, c]) in isl { add(&[&format!("| {l} | {a} | {b} | {c} |")]) }
    let problems = ana.get("known_problems").list();
    if !problems.is_empty() { add(&["", "## Known problems"]) }
    for p in problems { add(&[&format!("- **{}** {}", p.get("title").text(), p.get("text").text())]) }
    add(&["", "## Matches"]);
    for g in ver.groups() {
        let ids = ids(g);
        let row = |l: Vec<String>| format!("| {} |", l.join(" | "));
        add(&["", &format!("### {}", label(g)), &row((1..=ids.len()).map(|n| n.to_string()).collect()), &format!("|{}", "---|".repeat(ids.len())),
            &row(ids.iter().map(|t| format!("![{t}](matches/{t}.webp)")).collect()),
            &row(ids.iter().map(|t| match ana.get("matches").get(t).get("note").text() { "" => " ".into(), n => n.replace('|', "/") }).collect())]);
    }
    add(&["", "## In the game", "The first match of each group."]);
    for g in ver.groups() { let id = g.get("id").text(); add(&[&format!("\n{}\n\n![{id}](game/{id}-1.webp)", label(g))]) }
    for g in ver.groups().iter().filter(|g| has_flight(ver, g)) {
        add(&["", &format!("## Camera flight: {}", label(g)), ana.get("flights").get(&format!("{}-1", g.get("id").text())).get("note").text(), ""]);
        for f in flight_pictures(i, g) { add(&[&format!("![{}]({f})", &f[7..f.len() - 5])]) }
    }
    let before = plan.get("before").list();
    if !before.is_empty() { add(&["", "## Before"]) }
    for b in before { let l = b.get("label").text(); add(&[&format!("\n{l}\n\n![{l}](before/{})", b.get("file").text())]) }
    let rejected = plan.get("rejected").list();
    if !rejected.is_empty() { add(&["", "## Rejected trials"]) }
    for r in rejected.iter().map(Json::text) { add(&[&format!("\n{}\n\n![{r}](before/{r})", ana.get("rejected").get(r).text())]) }
    o.join("\n") + "\n"
}

fn html(ver: &Version, i: &Inputs) -> Res<String> {
    let (ana, plan, number) = (&i.ana, &ver.plan, &ver.v[1..]);
    let fig = |f: &str, caption: &str, note: &str, bad: &[&str]| -> Res<String> {
        let src = base64(&fs::read(ver.shots.join(f)).map_err(|x| format!("{f}: {x}"))?);
        let c = e(caption);
        let mut extra: String = bad.iter().map(|x| format!("<span class=\"bad\">Not met: {}</span>", e(x))).collect();
        if !note.is_empty() { write!(extra, "<span>{}</span>", e(note)).unwrap() }
        Ok(format!("<figure><button type=\"button\" aria-label=\"Enlarge: {c}\"><img src=\"data:image/webp;base64,{src}\" alt=\"{c}\"></button><figcaption>{c}{extra}</figcaption></figure>\n"))
    };
    let not_met = |m: &Json, checks: &str| -> Vec<&str> { plan.get(checks).map().iter().filter(|(c, _)| !m.get(c).is_true()).map(|(_, t)| t.text()).collect() };
    let one = |g: &Json, n: usize| -> Res<String> {
        let t = format!("{}-{n}", g.get("id").text());
        let m = ana.get("matches").get(&t);
        fig(&format!("matches/{t}.webp"), &format!("{}, match {n}", label(g)), m.get("note").text(), &not_met(m, "checks"))
    };
    let state = i.released.as_ref().map_or("Release candidate, not released yet".to_string(), |d| format!("Released on {d}"));
    let mut o = format!("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{MAP} {number} - results</title>\n<style>\n{CSS}\n</style></head><body><main>\n");
    o += &format!("<h1>{MAP} {number}</h1><p class=\"state\">{state}</p>\n<p>{}</p>\n", e(ana.get("summary").text()));
    o += "<p class=\"soft\">Select any picture to enlarge it. The arrow keys move between pictures and Esc closes.</p>\n";
    let before = plan.get("before").list();
    if !before.is_empty() {
        o += "<h2>Before and now</h2><div class=\"g2\">\n";
        for b in before {
            let now = b.get("now").text();
            let g = ver.groups().iter().find(|g| ids(g).iter().any(|t| t == now)).ok_or_else(|| format!("plan.json: no match {now}"))?;
            o += &fig(&format!("before/{}", b.get("file").text()), &format!("Before: {}", b.get("label").text()), "", &[])?;
            o += &fig(&format!("matches/{now}.webp"), &format!("Now: {}, {}", ver.v, label(g)), "", &[])?;
        }
        o += "</div>\n";
    }
    o += "<h2>Results</h2><div class=\"scroll\"><table><tr><th>Check</th><th>Result</th></tr>\n";
    for t in &i.totals {
        let failed: Vec<String> = t.failed.iter().map(|(l, x, y)| format!("{l}, {} of {y}", y - x)).collect();
        let failed = if failed.is_empty() { String::new() } else { format!(" (failed: {})", e(&failed.join("; "))) };
        o += &format!("<tr><td>{}</td><td class=\"{}\">{} of {} matches{failed}</td></tr>\n", e(&t.text), if t.ok == t.of { "ok" } else { "wait" }, t.ok, t.of);
    }
    let matches = i.cap.get("matches").map();
    let retries: i64 = matches.iter().map(|(_, m)| m.get("failed_starts").num()).sum();
    o += &format!("</table></div>\n<p class=\"soft\">Starts of the game that failed and were repeated: {retries}.</p>\n");
    let sup = supported(ver, i);
    if !sup.is_empty() {
        o += "<h2>Players per map size</h2><p>Critical is the number the size was designed for, high can happen in a normal game, medium is a little over the capacity. Loading is the slowest match, in seconds.</p><div class=\"scroll\"><table><tr><th>Matches</th><th>Priority</th><th>Played</th><th>Loading</th><th>Result</th></tr>\n";
        for s in sup {
            let (class, result) = if s.missing.is_empty() { ("ok", "Meets it".into()) } else { ("wait", format!("Not met: {}", e(&s.missing))) };
            o += &format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td class=\"{class}\">{result}</td></tr>\n", s.label, s.priority, s.played, s.loading);
        }
        o += "</table></div>\n";
    }
    let isl = measured(ver, i);
    if !isl.is_empty() {
        o += &format!("<h2>Islands</h2><p>{MEASURED}</p><div class=\"scroll\"><table><tr><th>Matches</th><th>Islands</th><th>With ore</th><th>Two or more kinds of ore</th></tr>\n");
        for (l, [a, b, c]) in isl { o += &format!("<tr><td>{}</td><td>{a}</td><td>{b}</td><td>{c}</td></tr>\n", e(&l)) }
        o += "</table></div>\n";
    }
    let problems = ana.get("known_problems").list();
    if !problems.is_empty() {
        o += "<h2>Known problems</h2><ul>\n";
        for p in problems { o += &format!("<li><b>{}</b> {}</li>\n", e(p.get("title").text()), e(p.get("text").text())) }
        o += "</ul>\n";
    }
    o += &format!("<h2>All {} matches</h2><p>The white frame is the camera.</p><ul class=\"key\">", matches.len());
    for (c, t) in KEY { o += &format!("<li><i style=\"background:#{c}\"></i>{t}</li>") }
    o += "</ul>\n";
    let (single, many): (Vec<&Json>, Vec<&Json>) = ver.groups().iter().partition(|g| g.get("matches").num() == 1);
    for g in many {
        o += &format!("<h3>{}</h3><div class=\"g3\">\n", label(g));
        for n in 1..=g.get("matches").num() as usize { o += &one(g, n)? }
        o += "</div>\n";
    }
    if !single.is_empty() {
        o += "<h3>One match each</h3><div class=\"g3\">\n";
        for g in single { o += &one(g, 1)? }
        o += "</div>\n";
    }
    o += "<h2>In the game</h2><p>The first match of each group.</p><div class=\"g2\">\n";
    for g in ver.groups() { o += &fig(&format!("game/{}-1.webp", g.get("id").text()), &label(g), "", &[])? }
    o += "</div>\n";
    for g in ver.groups().iter().filter(|g| has_flight(ver, g)) {
        let m = ana.get("flights").get(&format!("{}-1", g.get("id").text()));
        o += &format!("<h2>Camera flight: {}</h2><p>{}</p>", label(g), e(m.get("note").text()));
        for x in not_met(m, "flight_checks") { o += &format!("<p class=\"state\">Not met: {}</p>", e(x)) }
        o += "<div class=\"g3\">\n";
        for (k, f) in flight_pictures(i, g).iter().enumerate() { o += &fig(f, &format!("{}, view {}", label(g), k + 1), "", &[])? }
        o += "</div>\n";
    }
    let rejected = plan.get("rejected").list();
    if !rejected.is_empty() {
        o += "<h2>Rejected trials</h2><p>Earlier settings that were tried and dropped.</p><div class=\"g3\">\n";
        for r in rejected.iter().map(Json::text) { o += &fig(&format!("before/{r}"), ana.get("rejected").get(r).text(), "", &[])? }
        o += "</div>\n";
    }
    o += &format!("<h2>How this report was made</h2><p>A tool played the matches, took the pictures, counted the results and built this page. {} looked at every picture, gave each verdict and wrote the texts.</p>\n", e(ana.get("model").text()));
    o += "</main><dialog aria-label=\"Enlarged picture\"><img alt=\"\"><div class=\"bar\"><p></p><button type=\"button\" data-d=\"-1\">Previous</button><button type=\"button\" data-d=\"1\">Next</button><button type=\"button\" data-d=\"0\">Close</button></div></dialog>\n<script>\n";
    o += JS;
    o += "\n</script></body></html>\n";
    Ok(o)
}
