//! The small report of phase 1 (spec 007). Not published.
//! FOLDER has <size>-<players>p-<n>.png, flight-*.jpg, counts.json and texts.json (written by Sonnet, spec 008).
use crate::{codec::{base64, escape as e}, run, version::{files, read}, Res};
use std::{fs, path::Path};

const SIZES: [&str; 6] = ["tiny", "small", "medium", "large", "huge", "gigantic"];

fn picture(p: &Path, options: &[&str]) -> Res<String> {
    let path = p.to_string_lossy();
    let mut a = vec!["-loglevel", "error", "-threads", "1", "-i", &path, "-c:v", "libwebp"];
    a.extend(options);
    a.extend(["-f", "webp", "-"]);
    Ok(format!("data:image/webp;base64,{}", base64(&run("ffmpeg", &a)?)))
}

pub fn make(dir: &Path, out: &Path) -> Res<()> {
    let (t, counts) = (read(&dir.join("texts.json"))?, read(&dir.join("counts.json"))?);
    let mut pics: Vec<(usize, String, String)> = files(dir, ".png").iter().filter_map(|p| {
        let name = p.file_stem()?.to_str()?.to_string();
        let (size, rest) = name.split_once('-')?;
        Some((SIZES.iter().position(|s| *s == size)?, name.clone(), rest.split_once('p')?.0.to_string()))
    }).collect();
    pics.sort();
    let mut texts: Vec<&str> = t.get("matches").map().iter().map(|(k, _)| k.as_str()).collect();
    let mut names: Vec<&str> = pics.iter().map(|p| p.1.as_str()).collect();
    texts.sort();
    names.sort();
    if texts != names { return Err("texts.json and the pictures do not match".into()) }
    let mut o = String::from("<!doctype html><html lang=\"es\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>Earth planet randomizer - vista previa</title><style>\n");
    o += include_str!("preview.css");
    o += &format!("</style>\n<h1>Earth planet randomizer</h1><p class=\"s\">Vista previa para validar: {} partidas. Conteos de la herramienta, textos de {}.</p><p>{}</p>\n", pics.len(), e(t.get("model").text()), e(t.get("summary").text()));
    let problems = t.get("problems").list();
    if !problems.is_empty() { o += &format!("<h2>Por mejorar</h2><ul>{}</ul>\n", problems.iter().map(|x| format!("<li>{}</li>", e(x.text()))).collect::<String>()) }
    let mut size = usize::MAX;
    for (s, name, players) in &pics {
        if *s != size {
            if size != usize::MAX { o += "</div>\n" }
            o += &format!("<h2>{}</h2><div class=\"g\">\n", SIZES[*s]);
            size = *s;
        }
        let img = picture(&dir.join(format!("{name}.png")), &["-lossless", "1"])?;
        o += &format!("<figure><img alt=\"\" src=\"{img}\"><figcaption><b>{players} jugadores</b> <span class=\"s\">{name}</span><br><span class=\"s\">{}</span><br>{}</figcaption></figure>\n", e(counts.get(name).text()), e(t.get("matches").get(name).text()));
    }
    o += "</div>\n";
    let views: Vec<_> = files(dir, ".jpg").into_iter().filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("flight-"))).collect();
    if !views.is_empty() {
        o += &format!("<h2>Vista de cerca</h2><p>{}</p><div class=\"g big\">\n", e(t.get("flight").text()));
        for p in &views { o += &format!("<figure><img alt=\"\" src=\"{}\"></figure>\n", picture(p, &["-quality", "78"])?) }
        o += "</div>\n";
    }
    fs::write(out, o).map_err(|x| x.to_string())?;
    println!("{}: {} matches, {} views", out.display(), pics.len(), views.len());
    Ok(())
}
