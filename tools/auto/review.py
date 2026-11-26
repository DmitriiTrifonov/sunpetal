#!/usr/bin/env python3
"""Пакет на проверку автора (К-221, А1.1; docs/AUTONOMY.md): `items.json` -> страница -> `answers.json`.

    review.py build PACK_DIR        # PACK_DIR/items.json -> PACK_DIR/index.html (картинки копируются в PACK_DIR/img)
    review.py serve PACK_DIR [--port 8765]   # страница на localhost, ответ щелчком пишется в PACK_DIR/answers.json
    review.py answers PACK_DIR      # напечатать ответы
    review.py apply PACK_DIR        # ответы -> список действий (close / bug / next / pending / decide); сам ничего не меняет

items.json: {"title": "...", "items": [{"id": "k110-1", "card": "K-110", "question": "...", "note": "...",
  "options": [{"id": "yes", "label": "Да"}, ...], "images": [{"path": "a.png", "caption": "DS"}, ...]}]}
Пунктов не больше 10. Необязательно в пункте: "good": [id...] и "bad": [id...] — какие варианты значат «принято»
и «баг» (по умолчанию good: yes/ok/new, bad: no/bug/old; skip — в следующий пакет; прочее — решает агент). Варианты по умолчанию: да / нет / пропустить. Путь картинки — от PACK_DIR или абсолютный.
Необязательно: "setup": [команда...] у пакета (общие шаги, показаны сверху) и "howto": {"cmd": "команда", "steps": ["шаг", ...]}
у пункта — как дойти до места проверки в игре; "done": true у пункта — разобран, уходит в свёрнутый блок «Закрыто» внизу и не считается в «Отвечено»; у команд кнопка «Скопировать».
Страница одна, без внешних ссылок. Без `serve` (file://) ответы копятся в браузере, кнопка «Скачать answers.json».

У каждого пункта поле «Комментарий (необязательно)»: сохраняется через ~600 мс после ввода и по уходу из поля
(на сервер и в localStorage). answers.json: ответ — `"id": "yes"`, комментарий — отдельный ключ `"id#note": "текст"`
(старые answers.json читаются как раньше). POST /answer: {id, answer} или {id, note}; пустой note удаляет ключ.
apply печатает комментарий под пунктом и кладёт его в поле 'comment' действия.
"""
import html
import http.server
import json
import os
import shutil
import sys

MAX_ITEMS = 10
DEFAULT_OPTIONS = [{'id': 'yes', 'label': 'Да'}, {'id': 'no', 'label': 'Нет'}, {'id': 'skip', 'label': 'Пропустить'}]

CSS = """
:root{--bg:#fafaf7;--fg:#1d1d1b;--mut:#6b6b64;--card:#fff;--bd:#dcdcd2;--ok:#1f7a4d;--no:#b3341f;--sel:#2a5db0}
@media (prefers-color-scheme:dark){:root{--bg:#171715;--fg:#ecece6;--mut:#9a9a90;--card:#222220;--bd:#3a3a36;--ok:#4cc38a;--no:#ef6a54;--sel:#6fa0f0}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.45 system-ui,sans-serif}
main{max-width:980px;margin:0 auto;padding:16px}h1{font-size:1.3rem}
.item{background:var(--card);border:1px solid var(--bd);border-radius:10px;padding:14px;margin:14px 0}
.item h2{font-size:1.05rem;margin:0 0 4px}.card{color:var(--mut);font-size:.85rem}.note{color:var(--mut);font-size:.9rem}
.imgs{display:flex;flex-wrap:wrap;gap:10px;margin:10px 0}.imgs figure{margin:0;flex:1 1 280px}
.imgs img{width:100%;image-rendering:pixelated;border:1px solid var(--bd);border-radius:6px}
figcaption{font-size:.85rem;color:var(--mut);text-align:center}
.opts{display:flex;flex-wrap:wrap;gap:8px}.opts button{font:inherit;padding:8px 16px;border-radius:8px;border:1px solid var(--bd);background:var(--bg);color:var(--fg);cursor:pointer}
.opts button.on{border-color:var(--sel);outline:2px solid var(--sel)}
.howto{border-left:3px solid var(--sel);padding:4px 10px;margin:8px 0}.howto b{font-size:.9rem}
.howto ol{margin:4px 0 0 18px;padding:0}.cmd{display:flex;gap:6px;align-items:flex-start;margin:6px 0}
.cmd pre{flex:1;margin:0;padding:8px;background:var(--bg);border:1px solid var(--bd);border-radius:6px;white-space:pre-wrap;word-break:break-all;font-size:.82rem}
.cmd button{font:inherit;font-size:.8rem;padding:6px 10px;border-radius:6px;border:1px solid var(--bd);background:var(--card);color:var(--fg);cursor:pointer}
.cmt{display:block;margin-top:10px;font-size:.85rem;color:var(--mut)}
.cmt textarea{display:block;width:100%;min-height:3.2em;margin-top:4px;font:inherit;font-size:.95rem;padding:6px 8px;border-radius:6px;border:1px solid var(--bd);background:var(--bg);color:var(--fg);resize:vertical}
.closed{margin:18px 0;color:var(--mut)}.closed summary{cursor:pointer;font-weight:600}.closed .item{opacity:.7}
.bar{position:sticky;bottom:0;background:var(--bg);padding:10px 0;border-top:1px solid var(--bd)}
@media(max-width:600px){main{padding:12px 16px}}
"""

JS = """
const items=%ITEMS%;let ans={};
try{ans=JSON.parse(localStorage.getItem('review:'+document.title)||'{}')}catch(e){}
let live=false;
fetch('answers.json').then(r=>r.ok?r.json():{}).then(a=>{live=true;ans=Object.assign(ans,a);fill();paint()}).catch(()=>{fill();paint()});
function keep(){try{localStorage.setItem('review:'+document.title,JSON.stringify(ans))}catch(e){}}
function save(id,v){ans[id]=v;keep();
 if(live)fetch('answer',{method:'POST',body:JSON.stringify({id:id,answer:v})}).catch(()=>{});paint()}
function saveNote(id,t){const k=id+'#note';if((ans[k]||'')===t)return;if(t)ans[k]=t;else delete ans[k];keep();
 if(live)fetch('answer',{method:'POST',body:JSON.stringify({id:id,note:t})}).catch(()=>{})}
function fill(){document.querySelectorAll('.cmt textarea').forEach(t=>{if(document.activeElement!==t)t.value=ans[t.dataset.item+'#note']||''})}
function paint(){document.querySelectorAll('.opts button').forEach(b=>b.classList.toggle('on',ans[b.dataset.item]===b.dataset.opt));
 const n=items.filter(i=>ans[i]!==undefined).length;document.getElementById('count').textContent=n+' из '+items.length}
document.querySelectorAll('.cmt textarea').forEach(t=>{let tm=null;const go=()=>{clearTimeout(tm);saveNote(t.dataset.item,t.value.trim())};
 t.oninput=()=>{clearTimeout(tm);tm=setTimeout(go,600)};t.onblur=go});
document.querySelectorAll('.opts button').forEach(b=>b.onclick=()=>save(b.dataset.item,b.dataset.opt));
document.querySelectorAll('.cmd button').forEach(b=>b.onclick=()=>{const t=b.previousElementSibling.textContent;
 (navigator.clipboard?navigator.clipboard.writeText(t):Promise.reject()).then(()=>{b.textContent='Скопировано';setTimeout(()=>b.textContent='Скопировать',1200)})
 .catch(()=>{const r=document.createRange();r.selectNodeContents(b.previousElementSibling);getSelection().removeAllRanges();getSelection().addRange(r)})});
document.getElementById('dl').onclick=()=>{const a=document.createElement('a');
 a.href=URL.createObjectURL(new Blob([JSON.stringify(ans,null,1)],{type:'application/json'}));a.download='answers.json';a.click()};
fill();paint();
"""


def load(pack):
    with open(os.path.join(pack, 'items.json'), encoding='utf-8') as f:
        doc = json.load(f)
    items = doc['items']
    if not 1 <= len(items) <= MAX_ITEMS:
        raise SystemExit(f'review: пунктов {len(items)}, нужно от 1 до {MAX_ITEMS}')
    ids = [i['id'] for i in items]
    if len(set(ids)) != len(ids):
        raise SystemExit('review: id пунктов повторяются')
    return doc


def cmd_block(c):
    return f"<div class=\"cmd\"><pre>{html.escape(c)}</pre><button type=\"button\">Скопировать</button></div>"


def howto_block(h):
    """Как дойти до места: команда запуска и шаги в игре."""
    if not h:
        return ''
    steps = ''.join(f"<li>{html.escape(x)}</li>" for x in h.get('steps', []))
    return (f"<div class=\"howto\"><b>Как дойти</b>{cmd_block(h['cmd']) if h.get('cmd') else ''}"
            f"{f'<ol>{steps}</ol>' if steps else ''}</div>")


def build(pack):
    doc = load(pack)
    img_dir = os.path.join(pack, 'img')
    os.makedirs(img_dir, exist_ok=True)
    parts, closed = [], []
    for n, it in enumerate(doc['items']):
        figs = []
        for k, im in enumerate(it.get('images', [])):
            src = im['path'] if os.path.isabs(im['path']) else os.path.join(pack, im['path'])
            name = f"{it['id']}_{k}{os.path.splitext(src)[1] or '.png'}"
            shutil.copyfile(src, os.path.join(img_dir, name))
            figs.append(f"<figure><img src=\"img/{html.escape(name)}\" alt=\"\"><figcaption>{html.escape(im.get('caption', ''))}</figcaption></figure>")
        opts = ''.join(
            f"<button data-item=\"{html.escape(it['id'])}\" data-opt=\"{html.escape(o['id'])}\">{html.escape(o['label'])}</button>"
            for o in it.get('options', DEFAULT_OPTIONS))
        note = f"<p class=\"note\">{html.escape(it['note'])}</p>" if it.get('note') else ''
        cmt = (f"<label class=\"cmt\">Комментарий (необязательно)"
               f"<textarea data-item=\"{html.escape(it['id'])}\" rows=\"2\"></textarea></label>")
        (closed if it.get('done') else parts).append(
            f"<section class=\"item\"><div class=\"card\">{n + 1}. {html.escape(it.get('card', ''))}</div>"
            f"<h2>{html.escape(it['question'])}</h2>{note}{howto_block(it.get('howto'))}<div class=\"imgs\">{''.join(figs)}</div><div class=\"opts\">{opts}</div>{cmt}</section>")
    title = html.escape(doc.get('title', 'Пакет на проверку'))
    setup = (f"<div class=\"howto\"><b>Сначала один раз в терминале</b>{''.join(cmd_block(c) for c in doc['setup'])}</div>"
             if doc.get('setup') else '')
    page = (f"<!doctype html><html lang=\"ru\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">"
            f"<title>{title}</title><style>{CSS}</style></head><body><main><h1>{title}</h1>{setup}{''.join(parts)}"
            f"{f'<details class=\"closed\"><summary>Закрыто ({len(closed)})</summary>{chr(10).join(closed)}</details>' if closed else ''}"
            f"<div class=\"bar\">Отвечено: <b id=\"count\"></b> <button id=\"dl\">Скачать answers.json</button></div></main>"
            f"<script>{JS.replace('%ITEMS%', json.dumps([i['id'] for i in doc['items'] if not i.get('done')]))}</script></body></html>")
    with open(os.path.join(pack, 'index.html'), 'w', encoding='utf-8') as f:
        f.write(page)
    return os.path.join(pack, 'index.html')


def read_answers(pack):
    p = os.path.join(pack, 'answers.json')
    if not os.path.exists(p):
        return {}
    with open(p, encoding='utf-8') as f:
        return json.load(f)


GOOD = ('yes', 'ok', 'new')
BAD = ('no', 'bug', 'old')


def apply(pack):
    """Список действий по ответам: close (карточка принята: close-qa), bug (bug-task с тем же кадром),
    next (перенести в следующий пакет), pending (нет ответа), decide (вариант без толкования).
    Комментарий автора (ключ `id#note`) — в поле 'comment' (пустая строка, если нет)."""
    ans = read_answers(pack)
    out = []
    for it in load(pack)['items']:
        a = ans.get(it['id'])
        good, bad = it.get('good', GOOD), it.get('bad', BAD)
        kind = ('pending' if a is None else 'close' if a in good else 'bug' if a in bad
                else 'next' if a == 'skip' else 'decide')
        out.append({'id': it['id'], 'card': it.get('card', ''), 'answer': a, 'action': kind,
                    'comment': ans.get(it['id'] + '#note', ''),
                    'question': it['question'], 'images': [im['path'] for im in it.get('images', [])]})
    return out


def write_answer(pack, item, answer=None, note=None):
    """Записать ответ (`item`) или комментарий (`item#note`; пустой — удалить ключ)."""
    ans = read_answers(pack)
    if answer is not None:
        ans[item] = answer
    if note is not None:
        if note.strip():
            ans[item + '#note'] = note.strip()
        else:
            ans.pop(item + '#note', None)
    tmp = os.path.join(pack, 'answers.json.tmp')
    with open(tmp, 'w', encoding='utf-8') as f:
        json.dump(ans, f, ensure_ascii=False, indent=1)
    os.replace(tmp, os.path.join(pack, 'answers.json'))


def handler(pack):
    ids = {i['id'] for i in load(pack)['items']}

    class H(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *a, **k):
            super().__init__(*a, directory=pack, **k)

        def do_POST(self):
            try:
                body = json.loads(self.rfile.read(int(self.headers.get('Content-Length', 0))))
                if self.path != '/answer' or body['id'] not in ids:
                    raise ValueError
                if 'answer' in body:
                    write_answer(pack, body['id'], answer=str(body['answer']))
                elif 'note' in body:
                    write_answer(pack, body['id'], note=str(body['note']))
                else:
                    raise ValueError
                self.send_response(204)
            except (ValueError, KeyError, TypeError):
                self.send_response(400)
            self.end_headers()

        def log_message(self, *a):
            pass
    return H


def main(argv):
    if len(argv) < 2 or argv[0] not in ('build', 'serve', 'answers', 'apply'):
        print(__doc__)
        return 2
    cmd, pack = argv[0], argv[1]
    if cmd == 'build':
        print(build(pack))
    elif cmd == 'apply':
        for a in apply(pack):
            print(f"{a['action']:8} {a['id']:12} {a['card']:20} {a['answer']}")
            if a['comment']:
                print(f"         комментарий: {a['comment']}")
    elif cmd == 'answers':
        print(json.dumps(read_answers(pack), ensure_ascii=False, indent=1))
    else:
        port = int(argv[argv.index('--port') + 1]) if '--port' in argv else 8765
        build(pack)
        print(f'http://localhost:{port}/index.html  (ответы: {pack}/answers.json)')
        http.server.ThreadingHTTPServer(('127.0.0.1', port), handler(pack)).serve_forever()
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
