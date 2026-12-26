#!/usr/bin/env python3
"""Test report of a version (DOCS/008-report-tool.md).

  report.py capture v1.1.0   play every match of plan.json in the test copies of the game and save the pictures
  report.py build v1.1.0     make the HTML report and the screenshots page from the saved files
  report.py check v1.1.0     fail if anything differs from what 'build' makes

'capture' needs the test sandbox (not in this repository): EE1_SANDBOX, by default ../sandbox next to it.
Texts and verdicts come only from analysis.json. This file holds no results.
"""
import base64, hashlib, html, json, os, re, subprocess, sys, threading
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAP = 'Earth planet randomizer'
SIZES = ['Tiny', 'Small', 'Medium', 'Large', 'Huge', 'Gigantic']


def stop(msg): sys.exit(f'report: {msg}')
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def dump(p, d): p.write_text(json.dumps(d, indent=2, ensure_ascii=False) + '\n')
def map_hashes(): return {p.relative_to(ROOT).as_posix(): sha(p) for p in sorted((ROOT / 'map').rglob('*.rmv'))}
def matches(plan): return [(g, i, f"{g['id']}-{i}") for g in plan['groups'] for i in range(1, g['matches'] + 1)]
def label(g): return f"{g['size']}, {g['players']} players"


class Version:
    def __init__(self, v):
        if not re.fullmatch(r'v\d+\.\d+\.\d+', v): stop('the version looks like v1.1.0')
        self.v = v
        self.data = ROOT / 'DOCS/releases/data' / v
        self.shots = ROOT / 'DOCS/screenshots' / v
        self.plan = json.loads((self.data / 'plan.json').read_text())

    def load(self, name):
        p = self.data / name
        if not p.exists(): stop(f'{p.relative_to(ROOT)} is missing')
        return json.loads(p.read_text())


# ---------------------------------------------------------------- capture
def capture(ver):
    box = Path(os.environ.get('EE1_SANDBOX', ROOT.parent / 'sandbox')).resolve()
    if not (box / 'play.sh').exists(): stop(f'no test sandbox in {box}')
    for s in 'AB': subprocess.run(['bash', box / 'deploy.sh', s, ROOT / 'map'], check=True)
    todo, lock, done, failed = matches(ver.plan), threading.Lock(), {}, []
    (ver.shots / 'matches').mkdir(parents=True, exist_ok=True); (ver.shots / 'game').mkdir(exist_ok=True)

    def picture(src, dst, *opt):
        subprocess.run(['ffmpeg', '-loglevel', 'error', '-y', '-threads', '1', '-i', src, '-c:v', 'libwebp', *opt, dst], check=True)

    def worker(slot):
        while True:
            with lock:
                if not todo: return
                g, i, tag = todo.pop(0)
            mini, full = box / f'mini-{tag}.png', box / f'full-{tag}.png'
            for attempt in (1, 2, 3):
                mini.unlink(missing_ok=True)
                cmd = ['timeout', '60', 'bash', box / 'play.sh', slot, MAP, str(SIZES.index(g['size'])), tag, str(g['players'])]
                subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                if mini.exists(): break
                subprocess.run(['bash', box / 'stop.sh', slot], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            else:
                failed.append(tag); print(tag, 'FAILED', flush=True); continue
            picture(mini, ver.shots / f'matches/{tag}.webp', '-lossless', '1')
            if i == 1: picture(full, ver.shots / f'game/{tag}.webp', '-quality', '88')
            with lock: done[tag] = {'failed_starts': attempt - 1}
            print(tag, 'ok', 'attempt', attempt, flush=True)

    ts = [threading.Thread(target=worker, args=(s,)) for s in 'AB']
    [t.start() for t in ts]; [t.join() for t in ts]
    if failed: stop('no capture for ' + ', '.join(sorted(failed)))
    pics = sorted((ver.shots / 'matches').glob('*.webp')) + sorted((ver.shots / 'game').glob('*.webp')) + sorted((ver.shots / 'before').glob('*.webp'))
    dump(ver.data / 'captures.json', {'map_files': map_hashes(), 'matches': {t: done[t] for _, _, t in matches(ver.plan)},
                                      'pictures': {p.relative_to(ver.shots).as_posix(): sha(p) for p in pics}})
    print('captures.json written')


# ---------------------------------------------------------------- inputs
def inputs(ver):
    cap, ana, plan = ver.load('captures.json'), ver.load('analysis.json'), ver.plan
    if cap['map_files'] != map_hashes(): stop('the map files are not the ones that were tested: capture again')
    for f, h in cap['pictures'].items():
        if not (ver.shots / f).exists() or sha(ver.shots / f) != h: stop(f'picture changed or missing: {f}')
    tags = [t for _, _, t in matches(plan)]
    if set(ana['matches']) != set(tags): stop('analysis.json must have a verdict for every match: ' + ', '.join(sorted(set(ana['matches']) ^ set(tags))))
    for t in tags:
        m = ana['matches'][t]
        if set(m) != set(plan['checks']) | {'note'}: stop(f'{t}: wrong fields')
        if any(type(m[c]) is not bool for c in plan['checks']): stop(f'{t}: verdicts must be true or false')
        if not isinstance(m['note'], str): stop(f'{t}: the note must be text')
    if set(ana['rejected']) != set(plan['rejected']): stop('analysis.json must describe every rejected trial')
    if not ana.get('summary') or not ana.get('model'): stop('analysis.json needs a summary and the model that wrote it')
    m = re.search(rf'^## \[{re.escape(ver.v[1:])}\] - (.+)$', (ROOT / 'CHANGELOG.md').read_text(), re.M)
    if not m: stop('the version is not in CHANGELOG.md')
    released = m[1] if re.fullmatch(r'\d{4}-\d{2}-\d{2}', m[1]) else None
    totals = []
    for c, text in plan['checks'].items():
        rows = [(label(g), sum(ana['matches'][f"{g['id']}-{i}"][c] for i in range(1, g['matches'] + 1)), g['matches']) for g in plan['groups']]
        totals.append((text, sum(r[1] for r in rows), sum(r[2] for r in rows), [r for r in rows if r[1] < r[2]]))
    return cap, ana, released, totals


# ---------------------------------------------------------------- pages
def page_md(ver, cap, ana, released, totals):
    n = len(cap['matches']); o = [f'# Screenshots - {ver.v}', '', ana['summary'], '',
        f"{n} matches. Pictures and totals by `tools/report.py`; verdicts and texts by {ana['model']}.", '', '| Check | Result |', '|---|---|']
    o += [f'| {t} | {a} of {b} |' for t, a, b, _ in totals]
    if ana['known_problems']: o += ['', '## Known problems'] + [f"- **{p['title']}** {p['text']}" for p in ana['known_problems']]
    o += ['', '## Matches']
    for g in ver.plan['groups']:
        ids = [f"{g['id']}-{i}" for i in range(1, g['matches'] + 1)]
        o += ['', f'### {label(g)}', '| ' + ' | '.join(str(i) for i in range(1, len(ids) + 1)) + ' |', '|' + '---|' * len(ids),
              '| ' + ' | '.join(f'![{t}](matches/{t}.webp)' for t in ids) + ' |', '| ' + ' | '.join(ana['matches'][t]['note'].replace('|', '/') or ' ' for t in ids) + ' |']
    o += ['', '## In the game', 'The first match of each group.'] + [f"\n{label(g)}\n\n![{g['id']}](game/{g['id']}-1.webp)" for g in ver.plan['groups']]
    if ver.plan['before']: o += ['', '## Before'] + [f"\n{b['label']}\n\n![{b['label']}](before/{b['file']})" for b in ver.plan['before']]
    if ver.plan['rejected']: o += ['', '## Rejected trials'] + [f"\n{ana['rejected'][r]}\n\n![{r}](before/{r})" for r in ver.plan['rejected']]
    return '\n'.join(o) + '\n'


CSS = ''':root{color-scheme:light dark;--bg:#f3f5f4;--card:#fff;--ink:#18242b;--soft:#55656e;--line:#d3dbdb;--accent:#1f6a4a;--warn:#8a5a12}
@media(prefers-color-scheme:dark){:root{--bg:#0f181e;--card:#17232b;--ink:#e6edef;--soft:#9fb0b8;--line:#2a3a44;--accent:#7cc79c;--warn:#e2b063}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:17px/1.55 system-ui,"Noto Sans",sans-serif}
main{max-width:1120px;margin:auto;padding:40px 20px 80px}h1{font-size:2.3rem;line-height:1.15;margin:0 0 8px}h2{font-size:1.5rem;margin:56px 0 8px}h3{font-size:1.05rem;margin:26px 0 10px}p,li{max-width:70ch}
.state{color:var(--warn);font-weight:650;margin:0 0 20px}.soft{color:var(--soft)}
.g2,.g3{display:grid;gap:14px;grid-template-columns:repeat(2,minmax(0,1fr))}.g3{grid-template-columns:repeat(3,minmax(0,1fr))}@media(max-width:700px){.g2,.g3{grid-template-columns:1fr}}
figure{margin:0;background:var(--card);border:1px solid var(--line);border-radius:8px;overflow:hidden}
figure button{display:block;width:100%;padding:0;border:0;background:none;cursor:zoom-in}img{display:block;width:100%;height:auto}button:focus-visible{outline:3px solid var(--accent);outline-offset:-3px}
figcaption{padding:8px 12px;font-size:.9rem}figcaption span{display:block;color:var(--soft)}figcaption .bad{color:var(--warn);font-weight:650}
.scroll{overflow-x:auto}table{border-collapse:collapse;width:100%;background:var(--card);border:1px solid var(--line)}th,td{text-align:left;padding:10px 14px;border-bottom:1px solid var(--line);vertical-align:top}th{font-size:.9rem;color:var(--soft)}.ok{color:var(--accent);font-weight:650}.wait{color:var(--warn);font-weight:650}
.key{display:flex;flex-wrap:wrap;gap:6px 18px;padding:0;list-style:none;font-size:.92rem}.key i{display:inline-block;width:14px;height:14px;border:1px solid #0006;border-radius:3px;margin-right:6px;vertical-align:-2px}
dialog{border:0;padding:0;background:#0b1217;color:#fff;max-width:96vw;max-height:96vh;border-radius:8px}dialog::backdrop{background:#000c}dialog img{width:auto;min-width:min(90vw,900px);max-width:96vw;max-height:82vh;object-fit:contain;margin:auto}
.bar{display:flex;align-items:center;gap:10px;padding:10px 14px}.bar p{flex:1;margin:0}.bar button{font:inherit;color:#fff;background:#24343f;border:0;border-radius:6px;padding:8px 14px;cursor:pointer}'''
JS = '''const b=[...document.querySelectorAll('figure button')],d=document.querySelector('dialog');let k=0;
function show(i){k=(i+b.length)%b.length;const s=b[k].firstElementChild,t=d.querySelector('img');t.src=s.src;t.alt=s.alt;d.querySelector('p').textContent=s.alt;if(!d.open)d.showModal()}
b.forEach((e,i)=>e.onclick=()=>show(i));d.querySelectorAll('.bar button').forEach(e=>e.onclick=()=>+e.dataset.d?show(k+ +e.dataset.d):d.close());
d.onclick=e=>{if(e.target===d)d.close()};addEventListener('keydown',e=>{if(d.open&&e.key==='ArrowRight')show(k+1);if(d.open&&e.key==='ArrowLeft')show(k-1)});'''
KEY = [('5f6e78', 'Snow'), ('34502a', 'Grassland'), ('5e4a22', 'Dry land'), ('132204', 'Forest'), ('c08a10', 'Gold'), ('a8597c', 'Iron'), ('a5a5a5', 'Stone'), ('6b7a45', 'Animals and fish')]


def page_html(ver, cap, ana, released, totals):
    e, plan = html.escape, ver.plan
    def fig(f, cap_, note='', bad=()):
        src = base64.b64encode((ver.shots / f).read_bytes()).decode(); c = e(cap_)
        extra = ''.join(f'<span class="bad">Not met: {e(x)}</span>' for x in bad) + (f'<span>{e(note)}</span>' if note else '')
        return f'<figure><button type="button" aria-label="Enlarge: {c}"><img src="data:image/webp;base64,{src}" alt="{c}"></button><figcaption>{c}{extra}</figcaption></figure>\n'
    def match(g, i):
        t = f"{g['id']}-{i}"; m = ana['matches'][t]
        return fig(f'matches/{t}.webp', f'{label(g)}, match {i}', m['note'], [x for c, x in plan['checks'].items() if not m[c]])
    by = {f"{g['id']}-{i}": (g, i) for g, i, _ in matches(plan)}
    rows = ''.join(f'<tr><td>{e(t)}</td><td class="{"ok" if a == b else "wait"}">{a} of {b} matches' + (' (failed: ' + e('; '.join(f'{l}, {y - x} of {y}' for l, x, y in bad)) + ')' if bad else '') + '</td></tr>\n' for t, a, b, bad in totals)
    retries = sum(m['failed_starts'] for m in cap['matches'].values()); n = len(cap['matches'])
    o = [f'<!DOCTYPE html>\n<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{MAP} {ver.v[1:]} - results</title>\n<style>\n{CSS}\n</style></head><body><main>\n',
         f'<h1>{MAP} {ver.v[1:]}</h1><p class="state">{"Released on " + released if released else "Release candidate, not released yet"}</p>\n<p>{e(ana["summary"])}</p>\n',
         '<p class="soft">Select any picture to enlarge it. The arrow keys move between pictures and Esc closes.</p>\n']
    if plan['before']:
        o.append('<h2>Before and now</h2><div class="g2">\n' + ''.join(fig('before/' + b['file'], 'Before: ' + b['label']) + fig(f"matches/{b['now']}.webp", f"Now: {ver.v}, {label(by[b['now']][0])}") for b in plan['before']) + '</div>\n')
    o.append(f'<h2>Results</h2><div class="scroll"><table><tr><th>Check</th><th>Result</th></tr>\n{rows}</table></div>\n<p class="soft">Starts of the game that failed and were repeated: {retries}.</p>\n')
    if ana['known_problems']: o.append('<h2>Known problems</h2><ul>\n' + ''.join(f"<li><b>{e(p['title'])}</b> {e(p['text'])}</li>\n" for p in ana['known_problems']) + '</ul>\n')
    o.append(f'<h2>All {n} matches</h2><p>The white frame is the camera.</p><ul class="key">' + ''.join(f'<li><i style="background:#{c}"></i>{t}</li>' for c, t in KEY) + '</ul>\n')
    single = [g for g in plan['groups'] if g['matches'] == 1]
    for g in plan['groups']:
        if g['matches'] > 1: o.append(f'<h3>{label(g)}</h3><div class="g3">\n' + ''.join(match(g, i) for i in range(1, g['matches'] + 1)) + '</div>\n')
    if single: o.append('<h3>One match each</h3><div class="g3">\n' + ''.join(match(g, 1) for g in single) + '</div>\n')
    o.append('<h2>In the game</h2><p>The first match of each group.</p><div class="g2">\n' + ''.join(fig(f"game/{g['id']}-1.webp", label(g)) for g in plan['groups']) + '</div>\n')
    if plan['rejected']: o.append('<h2>Rejected trials</h2><p>Earlier settings that were tried and dropped.</p><div class="g3">\n' + ''.join(fig('before/' + r, ana['rejected'][r]) for r in plan['rejected']) + '</div>\n')
    o.append(f'<h2>How this report was made</h2><p>A tool played the matches, took the pictures, counted the results and built this page. {e(ana["model"])} looked at every picture, gave each verdict and wrote the texts.</p>\n')
    o.append('</main><dialog aria-label="Enlarged picture"><img alt=""><div class="bar"><p></p><button type="button" data-d="-1">Previous</button><button type="button" data-d="1">Next</button><button type="button" data-d="0">Close</button></div></dialog>\n<script>\n' + JS + '\n</script></body></html>\n')
    return ''.join(o)


def pages(ver):
    i = inputs(ver)
    return {ROOT / f'DOCS/releases/{ver.v}.html': page_html(ver, *i), ver.shots / 'README.md': page_md(ver, *i)}


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in ('capture', 'build', 'check'): stop(__doc__)
    ver = Version(sys.argv[2])
    if sys.argv[1] == 'capture': return capture(ver)
    for p, text in pages(ver).items():
        if sys.argv[1] == 'build': p.write_text(text); print('written', p.relative_to(ROOT))
        elif not p.exists() or p.read_text() != text: stop(f'{p.relative_to(ROOT)} is not what the tool makes')
        else: print('ok', p.relative_to(ROOT))


main()
