pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Ocean Guardian · ARA 1013</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(1000px 500px at 80% -10%,#f9731633,transparent),#12060a;color:#eef2ff}
.wrap{max-width:1120px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{font-size:clamp(28px,5vw,52px);margin:4px 0}.slogan{color:#c7d2fe;max-width:640px}
.pill{display:inline-block;padding:6px 12px;border:1px solid #fb718588;border-radius:999px;color:#fb7185;font-weight:700}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button,.btn{background:#ffffff14;color:#fff;border:1px solid #ffffff33;border-radius:999px;padding:9px 16px;cursor:pointer;font-weight:700}
.langs button[aria-pressed="true"],.btn{background:linear-gradient(90deg,#fb7185,#f97316);color:#081018;border:0}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(240px,100%),1fr));gap:16px;margin-top:18px}
.card{background:linear-gradient(160deg,#ffffff17,#ffffff08);border:1px solid #ffffff24;border-radius:22px;padding:18px;backdrop-filter:blur(10px);box-shadow:0 18px 40px #0008;overflow-wrap:anywhere}
.big{font-size:42px;font-weight:900;color:#fb7185}label{display:block;margin:10px 0 4px;color:#cbd5e1}
input{width:100%;padding:11px;border-radius:12px;border:1px solid #ffffff33;background:#0008;color:#fff}
.hero{margin-top:18px;border-radius:26px;padding:20px;border:1px solid #fb718555;background:linear-gradient(140deg,#fb718522,#ffffff08 55%,#f9731622);overflow:hidden}
.dot{width:16px;height:16px;border-radius:50%;display:inline-block}.muted{color:#aeb9d4}footer{margin:24px 0;color:#93a4c4}
svg{max-width:100%;height:auto}button.card{text-align:left;color:inherit;cursor:pointer;font:inherit;width:100%}
</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 1013 · 10130</span><h1 id="title"></h1><p class="slogan" id="slogan"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="hero"><h2 id="heroTitle"></h2><svg viewBox="0 0 600 90" aria-hidden="true"><path d="M280 85 L300 15 L320 85Z" fill="#fb7185"/><circle cx="300" cy="22" r="10" fill="#fde68a"/><path d="M310 22 L560 45 L310 55Z" fill="#fde68a33"/><path d="M0 82 Q150 68 300 82 T600 82" stroke="#38bdf8" fill="none" stroke-width="4"/></svg><label data-i18n="spill" for="derramamento"></label><input id="derramamento" type="range" min="0" max="100" value="72"><label data-i18n="acid" for="acidificacao"></label><input id="acidificacao" type="range" min="0" max="100" value="55"><label data-i18n="fish" for="sobrepesca"></label><input id="sobrepesca" type="range" min="0" max="100" value="64"><label data-i18n="storm" for="tempestade"></label><input id="tempestade" type="range" min="0" max="100" value="38"><p><button class="btn" id="run" data-i18n="run"></button></p></section>
<main id="out" class="grid"></main>
<footer><p id="local"></p><p id="limits"></p></footer></div>
<script>
const I18N={"en": {"title": "Ocean Guardian", "slogan": "Spot ocean risks early and plan prevention.", "run": "Assess risk", "score": "Overall risk", "spill": "Oil spill", "acid": "Acidification", "fish": "Overfishing", "storm": "Storm", "prevention": "Prevention actions", "level": "Level", "local": "Local & private · 127.0.0.1 only · no external network", "limits": "Planning aid only; not an official environmental alert.", "demo": "Demo scenario", "matrix": "Risk matrix"}, "pt": {"title": "Guardião de Oceanos", "slogan": "Detecte riscos oceânicos cedo e planeje a prevenção.", "run": "Avaliar risco", "score": "Risco geral", "spill": "Derramamento", "acid": "Acidificação", "fish": "Sobrepesca", "storm": "Tempestade", "prevention": "Ações de prevenção", "level": "Nível", "local": "Local e privado · só 127.0.0.1 · sem rede externa", "limits": "Apoio ao planejamento apenas; não é alerta ambiental oficial.", "demo": "Cenário da demo", "matrix": "Matriz de riscos"}, "es": {"title": "Guardián de Océanos", "slogan": "Detecta riesgos oceánicos temprano y planifica la prevención.", "run": "Evaluar riesgo", "score": "Riesgo general", "spill": "Derrame", "acid": "Acidificación", "fish": "Sobrepesca", "storm": "Tormenta", "prevention": "Acciones de prevención", "level": "Nivel", "local": "Local y privado · solo 127.0.0.1 · sin red externa", "limits": "Solo apoyo a la planificación; no es una alerta ambiental oficial.", "demo": "Escenario de la demo", "matrix": "Matriz de riesgos"}};
const DEMO={"agente": "ara1013", "referencia": "2026-12-17", "entrada": {"derramamento": 72, "acidificacao": 55, "sobrepesca": 64, "tempestade": 38}};
let lang=localStorage.getItem("ara1013-lang")||"en"; if(!I18N[lang])lang="en";
const t=k=>I18N[lang][k]||k; const esc=s=>String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
function chrome(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.title=t("title")+" · ARA 1013";
 for(const id of["title","slogan","local","limits"])document.getElementById(id).textContent=t(id);
 document.querySelectorAll("[data-lang]").forEach(b=>b.setAttribute("aria-pressed",b.dataset.lang===lang));
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=t(e.dataset.i18n));}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1013-lang",lang);chrome();render(window._data||DEMO);});
function assess(e){const w={derramamento:.3,acidificacao:.25,sobrepesca:.25,tempestade:.2};
 const score=Math.round(Object.keys(w).reduce((s,k)=>s+e[k]*w[k],0)*10)/10;
 const nivel=score>=70?'critical':score>=50?'high':score>=30?'moderate':'low';
 const sem=v=>v>=70?'#ef4444':v>=45?'#f59e0b':'#22c55e';
 const prev=[];if(e.derramamento>=45)prev.push('containment-booms','port-inspection');if(e.acidificacao>=45)prev.push('co2-monitoring','shellfish-refuges');if(e.sobrepesca>=45)prev.push('quota-review','marine-reserve');if(e.tempestade>=45)prev.push('storm-shelters','fleet-warning');
 return{entrada:e,risco:score,nivel,semaforos:Object.fromEntries(Object.keys(w).map(k=>[k,sem(e[k])])),prevencao:prev};}
function render(d){const r=d.risco!==undefined?d:assess(d.entrada||DEMO.entrada);window._data=r;
 const labels={derramamento:t('spill'),acidificacao:t('acid'),sobrepesca:t('fish'),tempestade:t('storm')};
 document.getElementById('heroTitle').textContent=t('matrix');
 document.getElementById('out').innerHTML=`<article class="card"><p>${t('score')}</p><div class="big">${r.risco}</div><p>${t('level')}: ${esc(r.nivel)}</p></article>`+
  Object.keys(labels).map(k=>`<article class="card"><span class="dot" style="background:${r.semaforos[k]}"></span> <h2>${labels[k]}</h2><div class="big">${r.entrada[k]}</div></article>`).join('')+
  `<article class="card"><h2>${t('prevention')}</h2><ul>${r.prevencao.map(p=>`<li>${esc(p)}</li>`).join('')}</ul></article>`;}
document.getElementById('run').onclick=async()=>{const e={};for(const k of['derramamento','acidificacao','sobrepesca','tempestade'])e[k]=+document.getElementById(k).value;
 try{const r=await fetch('/api/risco',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(e)});render(await r.json());}catch(err){render(assess(e));}};
chrome();render(DEMO);
fetch("/api/demo").then(r=>r.json()).then(d=>{window._data=d;render(d);}).catch(()=>{});
</script></body></html>
"##;
