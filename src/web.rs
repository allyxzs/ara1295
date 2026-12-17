//! Trilingual storefront page for ARA 1295 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1295 — Small Shop Manager</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 10% -10%,#065f46,transparent),radial-gradient(800px 500px at 110% 110%,#022c22,transparent),#04120c;color:#ecfdf5}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#d1fae5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#10b981,#34d399);color:#022c22}
.awning{height:44px;border-radius:22px 22px 6px 6px;margin-top:18px;background:repeating-linear-gradient(90deg,#059669 0 56px,#ecfdf5 56px 112px);box-shadow:0 14px 30px rgba(0,0,0,.35)}
.awning i{display:block;height:100%;background:linear-gradient(180deg,transparent 55%,rgba(0,0,0,.28));border-radius:inherit}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a7f3d0;max-width:740px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(16,185,129,.35);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.panes{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:14px}
.pane{border-radius:20px;padding:18px;background:linear-gradient(160deg,rgba(16,185,129,.22),rgba(255,255,255,.04));border:1px solid rgba(167,243,208,.35)}
.pane small{color:#6ee7b7;font-weight:800;letter-spacing:.08em;text-transform:uppercase}
.pane b{font-size:42px;display:block;margin-top:6px}
.shelf{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:16px}
.tag{cursor:pointer;padding:20px 16px 16px;background:linear-gradient(180deg,#fef9c3,#fde68a);color:#422006;clip-path:polygon(14% 0,86% 0,100% 14%,100% 100%,0 100%,0 14%);border:0;text-align:left;font:inherit}
.tag.sel{outline:3px solid #34d399;outline-offset:3px}
.tag strong{display:block;font-size:17px}.tag b{font-size:38px;display:block}
.tag span{font-weight:700}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);margin:8px 0 14px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#059669,#34d399)}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:6px 26px}
textarea{width:100%;min-height:120px;border-radius:16px;border:1px solid rgba(167,243,208,.35);background:#031a11;color:#ecfdf5;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#10b981,#34d399);color:#022c22;cursor:pointer;margin-top:12px}
.note{color:#86c9ae;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1295</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="awning"><i></i></div>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="window"></h2><div class="panes" id="panes"></div></section>
<section class="card"><h2 data-i18n="shelf"></h2><div class="shelf" id="shelf"></div></section>
<section class="card"><h2><span data-i18n="detail"></span> — <span id="procname">–</span></h2>
<div class="metrics" id="metrics"></div>
<p><strong data-i18n="bottleneck"></strong>: <span id="bottle"></span></p>
<ul id="actions"></ul></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Small Shop Manager",subtitle:"Your shop window with the indicators that matter: margin, conversion, satisfaction, tasks and stock per process, with the bottleneck and next actions — private and offline.",window:"Shop window indicators",shelf:"Process shelf — tap a price tag",detail:"Process detail",try:"Analyze your shop",tryhint:"Paste JSON like the example ({\"processes\":[...]}) and analyze locally.",analyze:"Analyze",limits:"Honest limits: a local organizer based on numbers you provide. It does not replace an accountant or business advisor; check tax and labor rules with a qualified professional.",revenue:"Revenue",cost:"Cost",margin:"Margin",conversion:"Conversion",stock:"Stock days",satisfaction:"Satisfaction",tasks:"Tasks done",health:"Health",thriving:"thriving",stable:"stable",watch:"watch",critical:"critical",best:"Best process",attention:"Need attention",overall_margin:"Overall margin",bottleneck:"Bottleneck",review_prices:"Review prices and discounts",cut_waste:"Cut waste and shrinkage",renegotiate:"Renegotiate supplier terms",improve_display:"Improve the window display",train_pitch:"Train the sales pitch",follow_up:"Follow up with undecided customers",listen_customers:"Listen to customers weekly",fix_complaints:"Fix recurring complaints",reward_loyalty:"Reward loyal customers",daily_checklist:"Use a daily opening/closing checklist",assign_owners:"Assign an owner to each task",clear_backlog:"Clear the oldest backlog first",count_stock:"Count stock and find slow movers",markdown_slow:"Mark down slow-moving items",reorder_fast:"Reorder fast movers before they run out",ok:"Analysis updated.",err:"Invalid JSON or numbers."},
pt:{title:"Gestor de Pequenas Lojas",subtitle:"Sua vitrine com os indicadores que importam: margem, conversão, satisfação, tarefas e estoque por processo, com o gargalo e as próximas ações — privado e offline.",window:"Indicadores da vitrine",shelf:"Prateleira de processos — toque numa etiqueta",detail:"Detalhe do processo",try:"Analise sua loja",tryhint:"Cole JSON como o exemplo ({\"processes\":[...]}) e analise localmente.",analyze:"Analisar",limits:"Limites honestos: organizador local a partir de números que você fornece. Não substitui contador nem consultor de negócios; confira regras fiscais e trabalhistas com um profissional qualificado.",revenue:"Receita",cost:"Custo",margin:"Margem",conversion:"Conversão",stock:"Dias de estoque",satisfaction:"Satisfação",tasks:"Tarefas feitas",health:"Saúde",thriving:"prosperando",stable:"estável",watch:"atenção",critical:"crítico",best:"Melhor processo",attention:"Precisam de atenção",overall_margin:"Margem geral",bottleneck:"Gargalo",review_prices:"Revisar preços e descontos",cut_waste:"Cortar desperdício e perdas",renegotiate:"Renegociar com fornecedores",improve_display:"Melhorar a vitrine",train_pitch:"Treinar a abordagem de vendas",follow_up:"Retomar clientes indecisos",listen_customers:"Ouvir clientes toda semana",fix_complaints:"Resolver reclamações recorrentes",reward_loyalty:"Premiar clientes fiéis",daily_checklist:"Usar checklist diário de abertura/fechamento",assign_owners:"Dar um responsável a cada tarefa",clear_backlog:"Limpar primeiro o acúmulo mais antigo",count_stock:"Contar o estoque e achar itens parados",markdown_slow:"Remarcar itens de giro lento",reorder_fast:"Repor itens rápidos antes de faltarem",ok:"Análise atualizada.",err:"JSON ou números inválidos."},
es:{title:"Gestor de Pequeñas Tiendas",subtitle:"Tu escaparate con los indicadores que importan: margen, conversión, satisfacción, tareas y stock por proceso, con el cuello de botella y las próximas acciones — privado y sin conexión.",window:"Indicadores del escaparate",shelf:"Estantería de procesos — toca una etiqueta",detail:"Detalle del proceso",try:"Analiza tu tienda",tryhint:"Pega JSON como el ejemplo ({\"processes\":[...]}) y analiza localmente.",analyze:"Analizar",limits:"Límites honestos: organizador local a partir de números que aportas. No sustituye a un contador ni a un asesor de negocios; revisa las normas fiscales y laborales con un profesional cualificado.",revenue:"Ingresos",cost:"Costo",margin:"Margen",conversion:"Conversión",stock:"Días de stock",satisfaction:"Satisfacción",tasks:"Tareas hechas",health:"Salud",thriving:"prosperando",stable:"estable",watch:"atención",critical:"crítico",best:"Mejor proceso",attention:"Necesitan atención",overall_margin:"Margen general",bottleneck:"Cuello de botella",review_prices:"Revisar precios y descuentos",cut_waste:"Cortar desperdicio y pérdidas",renegotiate:"Renegociar con proveedores",improve_display:"Mejorar el escaparate",train_pitch:"Entrenar el discurso de ventas",follow_up:"Retomar clientes indecisos",listen_customers:"Escuchar a clientes cada semana",fix_complaints:"Resolver quejas recurrentes",reward_loyalty:"Premiar clientes fieles",daily_checklist:"Usar lista diaria de apertura/cierre",assign_owners:"Asignar un responsable a cada tarea",clear_backlog:"Limpiar primero lo más atrasado",count_stock:"Contar el stock y hallar artículos parados",markdown_slow:"Rebajar artículos de rotación lenta",reorder_fast:"Reponer artículos rápidos antes de que falten",ok:"Análisis actualizado.",err:"JSON o números no válidos."}};
let lang=localStorage.getItem("ara1295-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function pane(label,value){return '<div class="pane"><small>'+label+'</small><b>'+value+'</b></div>';}
function render(){const t=I18N[lang],a=data.ranking[sel];
 document.getElementById("panes").innerHTML=
  pane(t.revenue,"$"+data.total_revenue.toFixed(0))+
  pane(t.overall_margin,data.overall_margin_pct.toFixed(1)+"%")+
  pane(t.health,data.mean_health.toFixed(1))+
  pane(t.attention,data.attention)+pane(t.best,data.best);
 document.getElementById("shelf").innerHTML=data.ranking.map((r,i)=>
  '<button class="tag'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+r.process+'</strong><b>'+r.health.toFixed(1)+'</b><span>'+t.health+' · '+t[r.status]+'</span></button>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 document.getElementById("procname").textContent=a.process;
 const rows=[[t.revenue,"$"+a.revenue.toFixed(0),100],[t.margin,a.margin_pct.toFixed(1)+"%",Math.max(0,Math.min(100,a.margin_pct*2))],
  [t.conversion,a.conversion.toFixed(0)+"%",Math.min(100,a.conversion*2.5)],[t.satisfaction,a.satisfaction.toFixed(1)+"/10",a.satisfaction*10],
  [t.tasks,a.tasks_done+"/"+a.tasks_total,a.task_rate*100],[t.stock,a.stock_days.toFixed(0),Math.max(0,100-Math.max(0,a.stock_days-30))]];
 document.getElementById("metrics").innerHTML=rows.map(r=>'<div><strong>'+r[0]+'</strong> '+r[1]+'<div class="bar"><i style="width:'+r[2]+'%"></i></div></div>').join("");
 document.getElementById("bottle").textContent=t[a.bottleneck];
 document.getElementById("actions").innerHTML=a.actions.map(x=>"<li>"+t[x]+"</li>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1295-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({processes:[{process:"Checkout",revenue:18400,cost:12100,conversion:32,stock_days:12,satisfaction:8.6,tasks_done:18,tasks_total:20}]},null,2);
apply();
</script></body></html>
"#;
