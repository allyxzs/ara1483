//! Trilingual web page.
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title data-i18n="title"></title>
<style>
*{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(1100px 600px at 85% -10%,#facc1533,transparent),radial-gradient(900px 500px at -10% 110%,#38bdf82b,transparent),#07090f;color:#eef1f8}
.wrap{max-width:1180px;margin:0 auto;padding:22px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}
.logo{width:54px;height:54px;border-radius:16px;background:linear-gradient(135deg,#facc15,#38bdf8);display:grid;place-items:center;font-weight:900;color:#0b0d14;font-size:15px;box-shadow:0 10px 34px #facc1555}
h1{margin:0;font-size:clamp(24px,4vw,38px);letter-spacing:-.02em}
.sub{color:#a7aec4;margin-top:3px;max-width:640px}
.pills{display:flex;gap:8px;flex-wrap:wrap}
.pill{border:1px solid #ffffff2a;background:#ffffff10;color:#dfe5f2;border-radius:999px;padding:7px 14px;cursor:pointer;font-weight:700}
.pill.on{background:#facc15;color:#0b0d14;border-color:#facc15}
.hero{margin-top:20px;border:1px solid #ffffff1f;background:linear-gradient(160deg,#ffffff14,#ffffff05);backdrop-filter:blur(14px);border-radius:26px;padding:20px;overflow:hidden}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(230px,1fr));gap:14px;margin-top:16px}
.card{border:1px solid #ffffff1c;background:#ffffff0a;border-radius:20px;padding:16px;backdrop-filter:blur(10px)}
.big{font-size:clamp(30px,4.4vw,46px);font-weight:900;letter-spacing:-.03em;color:#facc15}
.lbl{color:#a7aec4;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
label{display:block;color:#c6cce0;font-size:13px;margin:10px 0 4px}
input,select{width:100%;background:#0c0f18;border:1px solid #ffffff26;color:#eef1f8;border-radius:12px;padding:10px 12px;font-size:15px}
button.act{margin-top:14px;background:linear-gradient(135deg,#facc15,#38bdf8);border:0;color:#0b0d14;font-weight:900;border-radius:999px;padding:12px 22px;cursor:pointer;font-size:15px}
.bar{height:10px;border-radius:99px;background:#ffffff17;overflow:hidden} .bar i{display:block;height:100%;background:linear-gradient(90deg,#38bdf8,#facc15);border-radius:99px}
table{width:100%;border-collapse:collapse;font-size:14px} th,td{text-align:left;padding:8px 6px;border-bottom:1px solid #ffffff14;overflow-wrap:anywhere}
.tag{display:inline-block;border:1px solid #facc1588;color:#facc15;border-radius:999px;padding:1px 9px;font-size:12px;font-weight:700}
footer{color:#8b93ab;font-size:13px;margin-top:26px}
@media(max-width:560px){.wrap{padding:16px 12px 36px} .hero{padding:14px}}
</style>
</head>
<body>
<div class="wrap">
<header>
<div class="brand"><div class="logo" id="logoTxt"></div><div><h1 data-i18n="title"></h1><div class="sub" data-i18n="subtitle"></div></div></div>
<nav class="pills" aria-label="Language">
<button class="pill" data-lang="en">EN</button><button class="pill" data-lang="pt">PT</button><button class="pill" data-lang="es">ES</button>
</nav>
</header>
<section class="hero"><div class="lbl" data-i18n="fleet"></div>
<div class="grid" id="stats"></div></section>
<section class="grid">
<div class="card"><label data-i18n="band"></label><select id="band"><option value="" data-i18n="all"></option><option>optical</option><option>infrared</option><option>ultraviolet</option><option>xray</option><option>gamma</option><option>microwave</option></select>
<label data-i18n="status"></label><select id="status"><option value="" data-i18n="all"></option><option value="active" data-i18n="active"></option><option value="retired" data-i18n="retired"></option></select>
<label data-i18n="search"></label><input id="q" type="text" placeholder="Hubble, ESA…">
<label data-i18n="minap"></label><input id="minap" type="number" value="0" min="0" step="0.1">
<button class="act" id="go" data-i18n="apply"></button></div>
</section>
<section class="grid" id="cards"></section>
<footer data-i18n="footer"></footer>
</div>
<script>
const I18N={"en": {"title": "Space Telescope Atlas", "subtitle": "The great space telescopes from Hubble to JWST — fleet cards, bands, orbits and apertures, computed locally.", "band": "Wavelength band", "all": "All", "status": "Status", "active": "Active", "retired": "Retired", "search": "Search name or agency", "minap": "Min. aperture (m)", "apply": "Filter fleet", "fleet": "Telescope fleet", "total": "Telescopes", "largest": "Largest aperture", "oldest": "Oldest launch", "footer": "ARA 1483 · local-first · catalogue snapshot 2026-12-18, check agency pages for live status · 127.0.0.1:14830", "launched": "Launched", "orbit": "Orbit", "aperture": "Aperture", "agency": "Agency"}, "pt": {"title": "Atlas de Telescópios Espaciais", "subtitle": "Os grandes telescópios espaciais, do Hubble ao JWST — cartões da frota, faixas, órbitas e aberturas, calculado localmente.", "band": "Faixa de comprimento de onda", "all": "Todas", "status": "Situação", "active": "Ativo", "retired": "Aposentado", "search": "Buscar nome ou agência", "minap": "Abertura mín. (m)", "apply": "Filtrar frota", "fleet": "Frota de telescópios", "total": "Telescópios", "largest": "Maior abertura", "oldest": "Lançamento mais antigo", "footer": "ARA 1483 · local e privado · catálogo de 2026-12-18, confira as agências para a situação atual · 127.0.0.1:14830", "launched": "Lançado em", "orbit": "Órbita", "aperture": "Abertura", "agency": "Agência"}, "es": {"title": "Atlas de Telescopios Espaciales", "subtitle": "Los grandes telescopios espaciales, del Hubble al JWST — tarjetas de la flota, bandas, órbitas y aperturas, calculado localmente.", "band": "Banda de longitud de onda", "all": "Todas", "status": "Estado", "active": "Activo", "retired": "Retirado", "search": "Buscar nombre o agencia", "minap": "Apertura mín. (m)", "apply": "Filtrar flota", "fleet": "Flota de telescopios", "total": "Telescopios", "largest": "Mayor apertura", "oldest": "Lanzamiento más antiguo", "footer": "ARA 1483 · local y privado · catálogo del 2026-12-18, consulta las agencias para el estado actual · 127.0.0.1:14830", "launched": "Lanzado en", "orbit": "Órbita", "aperture": "Apertura", "agency": "Agencia"}};
let lang=localStorage.getItem('ara-lang')||'en'; if(!I18N[lang])lang='en';
function t(k){return I18N[lang][k]||I18N.en[k]||k}
function applyLang(){
 document.documentElement.lang=lang==='pt'?'pt-BR':lang;
 document.querySelectorAll('[data-i18n]').forEach(e=>{e.textContent=t(e.dataset.i18n)});
 document.querySelectorAll('[data-lang]').forEach(b=>b.classList.toggle('on',b.dataset.lang===lang));
 localStorage.setItem('ara-lang',lang);
 if(window.onLang)window.onLang();
}
document.querySelectorAll('[data-lang]').forEach(b=>b.addEventListener('click',()=>{lang=b.dataset.lang;applyLang()}));
document.getElementById('logoTxt').textContent='1483';
let last=null;
async function load(){
 const body={band:document.getElementById('band').value,status:document.getElementById('status').value,query:document.getElementById('q').value,min_aperture:+document.getElementById('minap').value};
 const r=await fetch('/api/filter',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
 last=await r.json(); render();
}
function render(){
 if(!last)return;
 const s=document.getElementById('stats'); s.innerHTML='';
 [[last.stats.total,t('total')],[last.stats.active,t('active')],[last.stats.largest_aperture_m+' m',t('largest')],[last.stats.oldest_launch,t('oldest')]].forEach(p=>{
  const d=document.createElement('div');d.className='card';d.innerHTML='<div class="big">'+p[0]+'</div><div class="lbl">'+p[1]+'</div>';s.appendChild(d)});
 const c=document.getElementById('cards'); c.innerHTML='';
 last.telescopes.forEach(x=>{
  const d=document.createElement('div');d.className='card';
  d.innerHTML='<div style="display:flex;justify-content:space-between;gap:8px;flex-wrap:wrap"><strong style="font-size:20px">'+x.name+'</strong><span class="tag">'+t(x.status)+'</span></div>'
  +'<div class="big">'+x.aperture_m+' m</div><div class="lbl">'+t('aperture')+' · '+x.band+'</div>'
  +'<p>'+(x.highlight[lang]||x.highlight.en)+'</p>'
  +'<div>'+t('launched')+' <strong>'+x.launch+'</strong> · '+t('orbit')+' <strong>'+x.orbit+'</strong></div>'
  +'<div>'+t('agency')+' <strong>'+x.agency+'</strong></div>';
  c.appendChild(d)});
}
window.onLang=render;
document.getElementById('go').addEventListener('click',load);
load();
applyLang();
</script>
</body>
</html>
"##;
