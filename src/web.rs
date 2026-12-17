use crate::demo::DEMO_JSON;
use crate::json::Value;
use crate::nucleo::plan_json;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 13190;
pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1319</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 500px at 85% -10%,#d96c472,transparent),radial-gradient(700px 420px at -10% 110%,#d96c472,transparent),#171106;color:#f4f1ea;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 20px 46px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;min-width:0}.mark{width:54px;height:54px;border-radius:16px;background:linear-gradient(135deg,#e8b93c,#d96c47);display:grid;place-items:center;font-weight:900;color:#101010;font-size:15px;box-shadow:0 12px 34px #e8b93c55}
h1{font-size:clamp(24px,4vw,40px);margin:0;line-height:1.05;letter-spacing:-.02em}.sub{color:#cfc9bd;margin:6px 0 0;max-width:640px;line-height:1.45}
.langs{display:flex;gap:6px;background:#ffffff14;border:1px solid #ffffff26;padding:5px;border-radius:999px;backdrop-filter:blur(12px)}
.langs button{border:0;background:transparent;color:#e8e2d4;padding:8px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#e8b93c;color:#121212}
.hero{margin-top:26px;display:grid;grid-template-columns:minmax(0,1.35fr) minmax(240px,.85fr);gap:22px;align-items:stretch}
@media(max-width:760px){.hero{grid-template-columns:1fr}}
.glass{background:#ffffff10;border:1px solid #ffffff24;border-radius:26px;padding:24px;backdrop-filter:blur(16px);box-shadow:0 24px 60px #0008}
.hero p{font-size:clamp(17px,2.4vw,23px);line-height:1.5;margin:0 0 18px}
.pill{display:inline-block;padding:6px 12px;border:1px solid #e8b93c88;color:#e8b93c;border-radius:999px;font-size:12.5px;font-weight:700;letter-spacing:.04em;text-transform:uppercase;margin-bottom:14px}
.run{border:0;background:linear-gradient(135deg,#e8b93c,#d96c47);color:#121212;font-weight:900;padding:14px 22px;border-radius:999px;cursor:pointer;font-size:15.5px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:16px;margin-top:22px}
.stat{background:#ffffff0d;border:1px solid #ffffff20;border-radius:22px;padding:20px}.stat b{display:block;font-size:44px;line-height:1;color:#e8b93c}.stat span{color:#cfc9bd;font-size:13.5px}
h2{margin:34px 0 14px;font-size:21px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:16px}
.card{background:linear-gradient(160deg,#ffffff16,#ffffff07);border:1px solid #ffffff22;border-radius:20px;padding:18px;position:relative}
.card{border-radius:8px;transform:rotate(-1.2deg)}.card:nth-child(2n){transform:rotate(1.4deg)}.card:before{content:'';position:absolute;top:-11px;left:38%;width:64px;height:20px;background:#ffffff44;border-radius:3px;transform:rotate(-4deg)}
.card h3{margin:0 0 8px;font-size:16.5px;line-height:1.3}.card p{margin:0;color:#d8d2c4;line-height:1.5;font-size:14px}
.bar{height:8px;background:#ffffff1c;border-radius:99px;margin-top:14px;overflow:hidden}.bar i{display:block;height:100%;background:linear-gradient(90deg,#e8b93c,#d96c47);border-radius:99px}
.score{position:absolute;top:14px;right:16px;font-weight:900;color:#e8b93c}
.notes{background:#ffffff0d;border:1px solid #ffffff20;border-radius:22px;padding:8px 24px}.notes li{margin:12px 0;line-height:1.55;color:#e6e0d2}
footer{margin-top:36px;color:#aaa294;font-size:13.5px;line-height:1.6}
.hero-art{width:100%;height:100%;min-height:190px;color:#e8b93c}
.folders{display:flex;align-items:flex-end;gap:10px;padding:18px}.folders span{flex:1;border-radius:8px 18px 8px 8px;background:linear-gradient(180deg,#e8b93ccc,#e8b93c44);position:relative}.folders span:before{content:'';position:absolute;top:-14px;left:0;width:46%;height:16px;border-radius:8px 12px 0 0;background:inherit}
.folders span:nth-child(1){height:58%}.folders span:nth-child(2){height:82%}.folders span:nth-child(3){height:66%}.folders span:nth-child(4){height:94%}.folders span:nth-child(5){height:74%}
.collage{position:relative;min-height:210px}.collage span{position:absolute;border-radius:6px;box-shadow:0 16px 34px #0009}.collage .p1{width:46%;height:62%;left:4%;top:16%;background:linear-gradient(140deg,#e8b93c,#8a5a12);transform:rotate(-6deg)}.collage .p2{width:40%;height:52%;right:6%;top:6%;background:linear-gradient(140deg,#f3e5c0,#d96c47);transform:rotate(5deg)}.collage .p3{width:38%;height:46%;left:26%;bottom:4%;background:linear-gradient(140deg,#d96c47,#e8b93c);transform:rotate(-2deg)}.collage .p4{width:26%;height:34%;right:16%;bottom:12%;background:#efe7d6;transform:rotate(9deg)}.collage i{position:absolute;width:90px;height:26px;background:#ffffff55;left:38%;top:8%;transform:rotate(-8deg);border-radius:3px}
.wall{display:grid;grid-template-columns:repeat(3,1fr);gap:12px;padding:16px}.wall span{border:7px solid #e9e2d2;border-radius:3px;background:linear-gradient(160deg,#8b7a5c,#3c3428 60%,#191510);min-height:74px;box-shadow:0 14px 28px #0009}.wall span:nth-child(2n){background:linear-gradient(160deg,#c9ccd2,#5c6068 60%,#22242a)}
.tree{padding:8px}
</style>
</head>
<body>
<div class="wrap">
<header>
  <div class="brand"><div class="mark">1319</div><div>
    <h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
  </div></div>
  <nav class="langs" aria-label="Language">
    <button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
  </nav>
</header>
<section class="hero">
  <div class="glass"><span class="pill" data-i18n="local"></span>
    <p data-i18n="hero"></p>
    <button class="run" id="run" data-i18n="run"></button>
    <p id="status" role="status"></p>
  </div>
  <div class="glass"><div class="hero-art collage" aria-hidden="true"><span class="p1"></span><span class="p2"></span><span class="p3"></span><span class="p4"></span><i></i></div></div>
</section>
<section class="stats">
  <div class="stat"><b id="st-total">–</b><span data-i18n="totalLabel"></span></div>
  <div class="stat"><b id="st-score">–</b><span data-i18n="scoreLabel"></span></div>
  <div class="stat"><b id="st-alerts">–</b><span data-i18n="alertLabel"></span></div>
</section>
<h2 data-i18n="items"></h2>
<section class="grid" id="items"></section>
<h2 data-i18n="notes"></h2>
<section class="notes"><ul id="notes"></ul></section>
<footer><span data-i18n="footer"></span> ARA 1319 · 127.0.0.1:13190</footer>
</div>
<script>
const I18N = {"en": {"run": "Run the demo analysis", "items": "Items in focus", "notes": "Notes & next steps", "footer": "Local and private: everything runs on this machine, no data leaves it.", "loading": "Loading the offline demo…", "error": "Could not load the demo. Is the local server running?", "langLabel": "Language", "local": "127.0.0.1 only · zero dependencies · offline demo", "title": "Personal Archive Atelier", "subtitle": "Creates projects inspired by a personal archive — a collage table that picks fragments for variety, colour and story.", "hero": "Spread the fragments on the table: the atelier selects a set that mixes kinds, themes, eras and colours, warns about unknown rights and leaves a making plan.", "totalLabel": "fragments on the table", "scoreLabel": "selection variety score", "alertLabel": "rights / slot warnings"}, "pt": {"run": "Executar a análise de demonstração", "items": "Itens em foco", "notes": "Notas e próximos passos", "footer": "Local e privado: tudo roda nesta máquina, nenhum dado sai dela.", "loading": "Carregando a demonstração offline…", "error": "Não foi possível carregar a demonstração. O servidor local está rodando?", "langLabel": "Idioma", "local": "Só 127.0.0.1 · zero dependências · demonstração offline", "title": "Ateliê de Arquivos Pessoais", "subtitle": "Cria projetos inspirados em arquivos pessoais — uma mesa de colagem que escolhe fragmentos por variedade, cor e história.", "hero": "Espalhe os fragmentos na mesa: o ateliê seleciona um conjunto que mistura tipos, temas, épocas e cores, avisa sobre direitos desconhecidos e deixa um plano de montagem.", "totalLabel": "fragmentos na mesa", "scoreLabel": "nota de variedade da seleção", "alertLabel": "avisos de direitos / espaços"}, "es": {"run": "Ejecutar el análisis de demostración", "items": "Elementos en foco", "notes": "Notas y próximos pasos", "footer": "Local y privado: todo se ejecuta en esta máquina, ningún dato sale de ella.", "loading": "Cargando la demostración sin conexión…", "error": "No se pudo cargar la demostración. ¿Está en marcha el servidor local?", "langLabel": "Idioma", "local": "Solo 127.0.0.1 · cero dependencias · demostración sin conexión", "title": "Atelier de Archivos Personales", "subtitle": "Crea proyectos inspirados en archivos personales: una mesa de collage que elige fragmentos por variedad, color e historia.", "hero": "Extiende los fragmentos sobre la mesa: el atelier selecciona un conjunto que mezcla tipos, temas, épocas y colores, avisa sobre derechos desconocidos y deja un plan de montaje.", "totalLabel": "fragmentos en la mesa", "scoreLabel": "nota de variedad de la selección", "alertLabel": "avisos de derechos / huecos"}};
let lang = localStorage.getItem('ara1319-lang') || 'en';
if (!I18N[lang]) lang = 'en';
function t(k){ return I18N[lang][k] || I18N.en[k] || k; }
function esc(s){ return String(s).replace(/[&<>"']/g, function(c){ return {'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]; }); }
function apply(){
  document.documentElement.lang = lang === 'pt' ? 'pt-BR' : lang;
  document.title = t('title');
  document.querySelectorAll('[data-i18n]').forEach(function(el){ el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll('.langs button').forEach(function(b){ b.classList.toggle('on', b.dataset.lang === lang); });
}
async function load(){
  document.getElementById('status').textContent = t('loading');
  try {
    const r = await fetch('/api/demo?lang=' + lang);
    if (!r.ok) throw new Error(r.status);
    const d = await r.json();
    document.getElementById('status').textContent = '';
    document.getElementById('st-total').textContent = d.total;
    document.getElementById('st-score').textContent = d.score;
    document.getElementById('st-alerts').textContent = d.alerts;
    document.getElementById('items').innerHTML = d.items.map(function(it){
      return '<article class="card"><span class="score">' + it.score + '</span><h3>' + esc(it.title) + '</h3><p>' + esc(it.detail) + '</p><div class="bar"><i style="width:' + Math.max(0, Math.min(100, it.score)) + '%"></i></div></article>';
    }).join('');
    document.getElementById('notes').innerHTML = d.notes.map(function(x){ return '<li>' + esc(x) + '</li>'; }).join('');
  } catch (e) {
    document.getElementById('status').textContent = t('error');
  }
}
document.querySelectorAll('.langs button').forEach(function(b){
  b.addEventListener('click', function(){ lang = b.dataset.lang; localStorage.setItem('ara1319-lang', lang); apply(); load(); });
});
document.getElementById('run').addEventListener('click', load);
apply(); load();
</script>
</body>
</html>
"#;

pub fn health_json() -> String {
    Value::Obj(vec![
        ("ok".into(), Value::Bool(true)),
        ("agente".into(), Value::Str("ara1319".into())),
        ("porta".into(), Value::Num(PORTA as f64)),
    ]).to_json()
}

fn lang_of(path: &str) -> &str {
    if path.contains("lang=pt") { "pt" } else if path.contains("lang=es") { "es" } else { "en" }
}

/// Returns (status, content-type, body). Pure and testable.
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    let route = path.split('?').next().unwrap_or("/");
    match (method, route) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (200, "application/json; charset=utf-8", health_json()),
        ("GET", "/api/demo") => match plan_json(DEMO_JSON, lang_of(path)) {
            Ok(r) => (200, "application/json; charset=utf-8", r.to_value().to_json()),
            Err(e) => (500, "application/json; charset=utf-8", err_json(&e)),
        },
        ("POST", "/api/plan") => match plan_json(body, lang_of(path)) {
            Ok(r) => (200, "application/json; charset=utf-8", r.to_value().to_json()),
            Err(e) => (400, "application/json; charset=utf-8", err_json(&e)),
        },
        _ => (404, "application/json; charset=utf-8", err_json("not found")),
    }
}

fn err_json(msg: &str) -> String {
    Value::Obj(vec![
        ("ok".into(), Value::Bool(false)),
        ("error".into(), Value::Str(msg.to_string())),
    ]).to_json()
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1319 · Personal Archive Atelier at http://127.0.0.1:{PORTA} (local only)");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for line in head.lines() {
                                if let Some(v) = line.strip_prefix("content-length:") {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(end) = header_end {
                        if buf.len() >= end + content_length.min(1_000_000) { break; }
                    }
                    if buf.len() > 1_100_000 { break; }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.lines().next().unwrap_or("").split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (status, ctype, resp) = handle(method, path, body);
        let reason = match status { 200 => "OK", 400 => "Bad Request", 404 => "Not Found", _ => "Error" };
        let _ = write!(stream,
            "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp}",
            resp.len());
    }
    Ok(())
}
