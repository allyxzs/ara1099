//! Trilingual hub page for ARA 1099 (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1099 — Physical World Supreme Central</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(1000px 520px at 8% -12%,rgba(163,230,53,.28),transparent),radial-gradient(900px 560px at 112% 108%,rgba(34,211,238,.26),transparent),#07130d;color:#ecfdf5}
.wrap{max-width:1240px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 15px;background:transparent;color:#d9f2e3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#a3e635,#22d3ee);color:#052e16}
h1{font-size:clamp(30px,5vw,56px);margin:20px 0 4px;line-height:1.05}.grad{background:linear-gradient(90deg,#a3e635,#22d3ee);-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{color:#a7c4b5;max-width:780px;line-height:1.55}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin:20px 0}
.stat{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:24px;padding:18px;backdrop-filter:blur(14px)}
.stat b{font-size:46px;display:block;line-height:1}.stat span{color:#a7c4b5;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.13);border-radius:28px;padding:20px;backdrop-filter:blur(14px)}
.controls{display:flex;flex-wrap:wrap;gap:12px;align-items:center}
input,select{flex:1 1 220px;min-width:0;border-radius:999px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#ecfdf5;padding:13px 18px;font-size:16px}
.roles{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px}
.roles button{border:1px solid rgba(255,255,255,.2);background:rgba(255,255,255,.06);color:#d9f2e3;border-radius:999px;padding:8px 15px;font-weight:700;cursor:pointer}
.roles button.on{background:linear-gradient(90deg,#a3e635,#22d3ee);color:#052e16;border-color:transparent}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(255px,1fr));gap:14px;margin-top:18px}
.agent{display:block;text-decoration:none;color:inherit;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:22px;padding:17px;transition:transform .15s,border-color .15s}
.agent:hover{transform:translateY(-3px);border-color:#a3e635}
.agent .num{font-size:30px;font-weight:800}.agent h3{margin:6px 0 5px;font-size:17px}.agent p{margin:0;color:#a7c4b5;font-size:14px;line-height:1.45}
.tag{display:inline-block;margin-top:11px;margin-right:6px;font-size:12px;font-weight:700;border-radius:999px;padding:4px 10px;background:rgba(163,230,53,.15);color:#bef264}
.tag.r{background:rgba(34,211,238,.15);color:#67e8f9}.note{color:#8fb3a1;font-size:14px;line-height:1.55;margin-top:18px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1099</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1><span class="grad" data-i18n="title"></span></h1><p class="sub" data-i18n="subtitle"></p>
<section class="stats">
<div class="stat"><b id="st-total">99</b><span data-i18n="agents"></span></div>
<div class="stat"><b>20</b><span data-i18n="themes"></span></div>
<div class="stat"><b>5+1</b><span data-i18n="roles"></span></div>
<div class="stat"><b id="st-shown">99</b><span data-i18n="shown"></span></div>
</section>
<section class="card">
<div class="controls"><input id="q" type="search"><select id="theme"></select></div>
<div class="roles" id="roles"></div>
<div class="grid" id="grid"></div>
<p class="note" id="empty" hidden data-i18n="empty"></p>
</section>
<p class="note" data-i18n="gap"></p>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Physical World Supreme Central",subtitle:"Catalog and hub of the ARA 10xx family — physical world & environment: rivers, forests, oceans, climate, air, soil, water, waste, mobility, bridges, buildings and more. Every card links to its repository.",agents:"agents",themes:"themes",roles:"roles + hub",shown:"shown now",search:"Search name, function or number…",allthemes:"All themes",allroles:"All roles",empty:"No agent matches this search.",gap:"Honest gap: ara1001 is an older repository outside this family map, so the numbering jumps from ara1000 to ara1002 — nothing was invented to fill it.",limits:"Local and private: this hub runs only on 127.0.0.1, offline, with no telemetry. Catalog names and functions follow the family definitions; each agent is a local tool and does not replace official environmental or civil-defense agencies.",role_monitor:"Monitor",role_guide:"Guide",role_atlas:"Atlas",role_guardian:"Guardian",role_lab:"Laboratory",role_hub:"Hub",theme_rios:"Rivers",theme_florestas:"Forests",theme_oceanos:"Oceans",theme_clima_urbano:"Urban climate",theme_qualidade_do_ar:"Air quality",theme_solo:"Soil",theme_biodiversidade:"Biodiversity",theme_energia_solar:"Solar energy",theme_energia_eolica:"Wind energy",theme_agua_potavel:"Drinking water",theme_residuos:"Waste",theme_reciclagem:"Recycling",theme_mobilidade_urbana:"Urban mobility",theme_transporte_publico:"Public transport",theme_estradas:"Roads",theme_pontes:"Bridges",theme_predios:"Buildings",theme_iluminacao_publica:"Public lighting",theme_saneamento:"Sanitation",theme_agricultura_urbana:"Urban agriculture",theme_mundo_fisico:"Physical world"},
pt:{title:"Central Suprema Mundo Físico",subtitle:"Catálogo e hub da família ARA 10xx — mundo físico & ambiente: rios, florestas, oceanos, clima, ar, solo, água, resíduos, mobilidade, pontes, prédios e mais. Cada cartão leva ao repositório do agente.",agents:"agentes",themes:"temas",roles:"papéis + hub",shown:"exibidos agora",search:"Busque nome, função ou número…",allthemes:"Todos os temas",allroles:"Todos os papéis",empty:"Nenhum agente corresponde a esta busca.",gap:"Lacuna honesta: o ara1001 é um repositório antigo fora deste mapa da família, por isso a numeração salta do ara1000 para o ara1002 — nada foi inventado para preencher.",limits:"Local e privado: este hub roda só em 127.0.0.1, offline, sem telemetria. Nomes e funções do catálogo seguem as definições da família; cada agente é uma ferramenta local e não substitui órgãos oficiais de ambiente ou defesa civil.",role_monitor:"Monitor",role_guide:"Guia",role_atlas:"Atlas",role_guardian:"Guardião",role_lab:"Laboratório",role_hub:"Central",theme_rios:"Rios",theme_florestas:"Florestas",theme_oceanos:"Oceanos",theme_clima_urbano:"Clima urbano",theme_qualidade_do_ar:"Qualidade do ar",theme_solo:"Solo",theme_biodiversidade:"Biodiversidade",theme_energia_solar:"Energia solar",theme_energia_eolica:"Energia eólica",theme_agua_potavel:"Água potável",theme_residuos:"Resíduos",theme_reciclagem:"Reciclagem",theme_mobilidade_urbana:"Mobilidade urbana",theme_transporte_publico:"Transporte público",theme_estradas:"Estradas",theme_pontes:"Pontes",theme_predios:"Prédios",theme_iluminacao_publica:"Iluminação pública",theme_saneamento:"Saneamento",theme_agricultura_urbana:"Agricultura urbana",theme_mundo_fisico:"Mundo físico"},
es:{title:"Central Suprema Mundo Físico",subtitle:"Catálogo y centro de la familia ARA 10xx — mundo físico y ambiente: ríos, bosques, océanos, clima, aire, suelo, agua, residuos, movilidad, puentes, edificios y más. Cada tarjeta enlaza al repositorio del agente.",agents:"agentes",themes:"temas",roles:"roles + centro",shown:"mostrados ahora",search:"Busca nombre, función o número…",allthemes:"Todos los temas",allroles:"Todos los roles",empty:"Ningún agente coincide con esta búsqueda.",gap:"Vacío honesto: ara1001 es un repositorio antiguo fuera de este mapa de la familia, por eso la numeración salta de ara1000 a ara1002 — no se inventó nada para llenarlo.",limits:"Local y privado: este centro corre solo en 127.0.0.1, sin conexión y sin telemetría. Los nombres y funciones del catálogo siguen las definiciones de la familia; cada agente es una herramienta local y no sustituye a los organismos oficiales de ambiente o defensa civil.",role_monitor:"Monitor",role_guide:"Guía",role_atlas:"Atlas",role_guardian:"Guardián",role_lab:"Laboratorio",role_hub:"Central",theme_rios:"Ríos",theme_florestas:"Bosques",theme_oceanos:"Océanos",theme_clima_urbano:"Clima urbano",theme_qualidade_do_ar:"Calidad del aire",theme_solo:"Suelo",theme_biodiversidade:"Biodiversidad",theme_energia_solar:"Energía solar",theme_energia_eolica:"Energía eólica",theme_agua_potavel:"Agua potable",theme_residuos:"Residuos",theme_reciclagem:"Reciclaje",theme_mobilidade_urbana:"Movilidad urbana",theme_transporte_publico:"Transporte público",theme_estradas:"Carreteras",theme_pontes:"Puentes",theme_predios:"Edificios",theme_iluminacao_publica:"Iluminación pública",theme_saneamento:"Saneamiento",theme_agricultura_urbana:"Agricultura urbana",theme_mundo_fisico:"Mundo físico"}};
let lang=localStorage.getItem("ara1099-lang")||"en"; if(!I18N[lang])lang="en";
let data=null, role="";
const tk=k=>"theme_"+k.replace(/-/g,"_");
function render(){ if(!data)return; const t=I18N[lang];
 document.getElementById("st-total").textContent=data.total;
 document.getElementById("st-shown").textContent=data.count;
 document.getElementById("empty").hidden=data.count>0;
 document.getElementById("grid").innerHTML=data.agents.map(a=>
  '<a class="agent" href="'+a.url+'" target="_blank" rel="noopener"><span class="num grad">'+a.n+'</span><h3>'+a.name+'</h3><p>'+a.function+'</p><span class="tag">'+(t[tk(a.theme_key)]||a.theme)+'</span><span class="tag r">'+(t["role_"+a.role_key]||a.role)+'</span></a>').join("");}
function controls(){ if(!data)return; const t=I18N[lang];
 const sel=document.getElementById("theme"), cur=sel.value;
 sel.innerHTML='<option value="">'+t.allthemes+'</option>'+data.themes.map(x=>'<option value="'+x.key+'">'+(t[tk(x.key)]||x.label)+' ('+x.count+')</option>').join("");
 sel.value=cur;
 document.getElementById("roles").innerHTML='<button data-role="" class="'+(role===""?"on":"")+'">'+t.allroles+'</button>'+
  data.roles.map(r=>'<button data-role="'+r.key+'" class="'+(role===r.key?"on":"")+'">'+(t["role_"+r.key]||r.label)+' ('+r.count+')</button>').join("");
 document.querySelectorAll("[data-role]").forEach(b=>b.onclick=()=>{role=b.dataset.role;load();});}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("q").placeholder=I18N[lang].search; controls(); render();}
async function load(){const q=document.getElementById("q").value, th=document.getElementById("theme").value;
 const r=await fetch("/api/catalog?q="+encodeURIComponent(q)+"&theme="+encodeURIComponent(th)+"&role="+encodeURIComponent(role));
 data=await r.json(); controls(); render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1099-lang",lang);apply();});
document.getElementById("q").oninput=load;
document.getElementById("theme").onchange=load;
load().then(apply); apply();
</script></body></html>
"##;
