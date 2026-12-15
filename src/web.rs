//! UI-objeto do ARA 504: um espelho de camarim com lâmpadas ao redor.
//! A agenda do dia aparece "refletida" no espelho; ao lado, os cartões de
//! procedimento e o cartão fidelidade. O interruptor acende/apaga as
//! lâmpadas. Servidor HTTP mínimo só com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::{agenda_demo, demo_json};
use crate::json::{self, escapar};
use crate::nucleo::{atendimento_do_json, testar_agendamento, VERSAO};

pub const PORTA_PADRAO: u16 = 5040;

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 504 — Beleza &amp; Estética · espelho de camarim</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;
background:radial-gradient(ellipse at 50% 18%,#5a3d47,#38252d 78%);color:#4a2c35;
min-height:100vh;padding:26px 14px 42px}
h1{color:#fdf0e6;text-align:center;margin:0;font-size:30px;letter-spacing:1px}
.sub{color:#e8ccd4;text-align:center;margin:6px 0 20px;font-style:italic}
.camarim{max-width:1000px;margin:0 auto;display:flex;gap:20px;flex-wrap:wrap;
align-items:flex-start}
.espelho-moldura{flex:2 1 560px;background:linear-gradient(#8a5a3b,#6e4527);
border:3px solid #4c2e16;border-radius:46% 46% 18px 18px/120px 120px 18px 18px;
padding:34px 40px 26px;position:relative;box-shadow:0 20px 44px rgba(0,0,0,.5)}
.lampadas{position:absolute;inset:8px;pointer-events:none}
.lampada{position:absolute;width:22px;height:22px;border-radius:50%;
background:#6e5a4a;border:2px solid #4c2e16;transition:all .35s}
body.aceso .lampada{background:radial-gradient(circle at 40% 35%,#fffbe8,#ffd97a 70%);
box-shadow:0 0 18px 7px rgba(255,214,110,.75)}
.espelho{background:linear-gradient(160deg,#e9e4da,#cfd8d4 55%,#e6ded2);
border:3px solid #4c2e16;border-radius:44% 44% 12px 12px/110px 110px 12px 12px;
padding:38px 34px 24px;min-height:430px;transition:filter .35s;filter:brightness(.82)}
body.aceso .espelho{filter:brightness(1.06)}
.espelho h2{margin:0 0 2px;text-align:center;font-variant:small-caps;
letter-spacing:3px;font-size:20px}
.resumo{text-align:center;font-style:italic;color:#7a5a62;margin:0 0 14px}
table{width:100%;border-collapse:collapse;font-size:15px}
th{text-align:left;font-variant:small-caps;letter-spacing:1px;color:#7a5a62;
border-bottom:2px solid #a98a92;padding:4px 6px}
td{padding:5px 6px;border-bottom:1px dashed #c4aab0}
tr.concluido td{color:#2e6f5e}tr.cancelado td{color:#a08a90;text-decoration:line-through}
tr.conflito td{background:rgba(179,64,46,.13)}
.alerta{color:#b3402e;font-weight:bold;text-align:center}
.interruptor{text-align:center;margin-top:16px}
.interruptor button{font:inherit;font-size:16px;padding:8px 22px;border-radius:22px;
cursor:pointer;background:#fdf0e6;color:#4a2c35;border:2px solid #c9a86a}
.lado{flex:1 1 270px;display:flex;flex-direction:column;gap:16px}
.cartao{background:#fdf6ee;border:2px solid #d8b8c0;border-radius:10px;
padding:16px 18px;box-shadow:6px 8px 0 rgba(0,0,0,.25);transform:rotate(-.6deg)}
.cartao:nth-child(2){transform:rotate(.7deg)}
.cartao h2{margin:0 0 10px;font-variant:small-caps;letter-spacing:2px;font-size:17px}
.proc{display:flex;justify-content:space-between;border-bottom:1px dotted #d8b8c0;
padding:5px 2px;font-size:15px}
.fiel{display:flex;justify-content:space-between;align-items:center;
border-bottom:1px dotted #d8b8c0;padding:6px 2px;font-size:15px}
.nivel{font-weight:bold;padding:1px 10px;border-radius:12px;font-size:13px;color:#fff}
.Bronze{background:#a9714b}.Prata{background:#8d99a3}.Ouro{background:#c9a227}
.estrelas{color:#c9a227;letter-spacing:2px}
.ficha{max-width:1000px;margin:20px auto 0;background:#fdf6ee;border:2px solid #d8b8c0;
border-radius:12px;padding:16px 22px;box-shadow:6px 8px 0 rgba(0,0,0,.25)}
.ficha h2{margin:0 0 10px;font-variant:small-caps;letter-spacing:2px;font-size:18px}
.ficha label{font-size:15px;margin-right:12px;display:inline-block;margin-bottom:8px}
.ficha input,.ficha select{font:inherit;padding:4px 7px;border:1px solid #d8b8c0;
border-radius:4px;background:#fffdf8}
.ficha button{font:inherit;padding:7px 18px;border-radius:20px;cursor:pointer;
background:#b3546e;color:#fff;border:2px solid #8a3d54}
#resposta{margin-top:10px;font-size:16px;min-height:24px}
.rodape{text-align:center;color:#d8b8c0;margin-top:20px;font-size:13px;font-style:italic}
</style></head><body>
<h1>ARA 504 — Beleza &amp; Estética</h1>
<p class="sub">o espelho de camarim do salão: agenda, procedimentos e fidelização ·
100% local</p>

<div class="camarim">
  <section class="espelho-moldura">
    <div class="lampadas" id="lampadas"></div>
    <div class="espelho">
      <h2>Agenda de hoje</h2>
      <p class="resumo" id="resumo">acendendo as lâmpadas…</p>
      <table><thead><tr><th>hora</th><th>cliente</th><th>procedimento</th>
      <th>com</th><th>valor</th></tr></thead><tbody id="linhas"></tbody></table>
      <p class="alerta" id="avisos"></p>
    </div>
    <div class="interruptor"><button id="interruptor">💡 acender o espelho</button></div>
  </section>

  <aside class="lado">
    <div class="cartao"><h2>Cartões de procedimento</h2><div id="procedimentos"></div></div>
    <div class="cartao"><h2>Cartão fidelidade</h2><div id="fidelidade"></div>
      <p id="reativar" style="font-style:italic"></p></div>
  </aside>
</div>

<section class="ficha">
  <h2>Testar um horário novo</h2>
  <label>cliente <input id="cliente" value="Nova Cliente" size="14"></label>
  <label>procedimento <input id="procedimento" value="escova" size="12"></label>
  <label>profissional <select id="profissional">
    <option>Lívia</option><option>Camila</option><option>Rafa</option></select></label>
  <label>data <input type="date" id="data" value="2026-12-15"></label>
  <label>início <input type="time" id="inicio" value="12:00"></label>
  <label>duração (min) <input type="number" id="duracao" value="45" min="5" max="480" style="width:70px"></label>
  <label>preço <input type="number" id="preco" value="90" min="0" style="width:80px"></label>
  <button id="testar">Consultar a agenda</button>
  <div id="resposta"></div>
</section>

<p class="rodape">organização de agenda e clientes — não orienta procedimento
estético ou de saúde; nenhum dado sai desta máquina</p>
<script>
let dados=null;
const $=id=>document.getElementById(id);
const brl=v=>"R$ "+v.toFixed(2).replace(".",",").replace(/\B(?=(\d{3})+(?!\d))/g,".");
function montarLampadas(){
  const caixa=$("lampadas");caixa.innerHTML="";
  const pontos=[];
  for(let i=0;i<7;i++)pontos.push([6+i*14.5,0]);
  for(let i=0;i<5;i++){pontos.push([0,16+i*17]);pontos.push([97,16+i*17]);}
  for(let i=0;i<7;i++)pontos.push([6+i*14.5,96]);
  pontos.forEach(([x,y])=>{const l=document.createElement("span");
    l.className="lampada";l.style.left=`calc(${x}% - 11px)`;
    l.style.top=`calc(${y}% - 11px)`;caixa.appendChild(l);});
}
async function carregar(){
  montarLampadas();
  document.body.classList.add("aceso");
  dados=await (await fetch("/api/demo")).json();
  const dia=dados.dia;
  $("resumo").textContent=dia.data.split("-").reverse().join("/")+" · "+
    dia.atendimentos+" atendimentos · realizado "+brl(dia.faturamento_realizado)+
    " · previsto "+brl(dia.faturamento_previsto);
  const emConflito=new Set();
  dados.conflitos.forEach(c=>{emConflito.add(c.a.split(" · ")[0]);
    emConflito.add(c.b.split(" · ")[0]);});
  $("linhas").innerHTML=dia.agenda.map(a=>
    `<tr class="${a.status}${emConflito.has(a.cliente)&&a.status==="agendado"?" conflito":""}">
     <td><b>${a.inicio}–${a.fim}</b></td><td>${a.cliente}</td>
     <td>${a.procedimento}</td><td>${a.profissional}</td><td>${brl(a.preco)}</td></tr>`
  ).join("");
  $("avisos").innerHTML=dados.conflitos.map(c=>
    `⚠ conflito de ${c.tipo} (${c.quem}): ${c.a} × ${c.b}`).join("<br>");
  const procs={};
  dados.historico.forEach(a=>{if(a.status!=="cancelado")
    procs[a.procedimento]={preco:a.preco,dur:a.duracao_min};});
  $("procedimentos").innerHTML=Object.entries(procs)
    .sort((a,b)=>b[1].preco-a[1].preco).map(([nome,p])=>
    `<div class="proc"><span>${nome} <small>(${p.dur} min)</small></span>
     <b>${brl(p.preco)}</b></div>`).join("");
  $("fidelidade").innerHTML=dados.fidelidade.slice(0,5).map(f=>
    `<div class="fiel"><span>${f.cliente}<br><small>${f.visitas} visitas · `+
    `${f.pontos} pontos${f.faltam_pontos?` · faltam ${f.faltam_pontos}`:""}</small></span>`+
    `<span class="nivel ${f.nivel}">${f.nivel}</span></div>`).join("");
  $("reativar").textContent=dados.para_reativar.length
    ?"Para convidar de volta: "+dados.para_reativar.map(f=>
      `${f.cliente} (${f.dias_sem_voltar} dias sem voltar)`).join(", ")+".":"";
}
$("interruptor").onclick=()=>{
  const aceso=document.body.classList.toggle("aceso");
  $("interruptor").textContent=aceso?"💡 apagar o espelho":"💡 acender o espelho";
};
$("testar").onclick=async()=>{
  const corpo={cliente:$("cliente").value,procedimento:$("procedimento").value,
    profissional:$("profissional").value,data:$("data").value,
    inicio:$("inicio").value,duracao_min:Number($("duracao").value),
    preco:Number($("preco").value),status:"agendado"};
  const r=await fetch("/api/agendar",{method:"POST",
    headers:{"Content-Type":"application/json"},body:JSON.stringify(corpo)});
  const j=await r.json();
  if(!r.ok){$("resposta").innerHTML='<span class="alerta">'+j.erro+"</span>";return;}
  $("resposta").innerHTML=j.livre
    ?`Horário livre: ${corpo.inicio}–${j.fim} com ${corpo.profissional} pode entrar na agenda.`
    :'<span class="alerta">Conflito: '+j.conflitos.map(c=>
      `${c.a} × ${c.b}`).join("; ")+"</span>";
};
carregar();
</script></body></html>
"#;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 {
        "200 OK"
    } else if codigo == 404 {
        "404 Not Found"
    } else {
        "400 Bad Request"
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos =
                            String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara504\",\"porta\":{PORTA_PADRAO},\"versao\":{}}}",
                escapar(VERSAO)
            ),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/agendar") => {
            let resultado = json::analisar(corpo)
                .and_then(|v| atendimento_do_json(&v))
                .and_then(|pedido| {
                    testar_agendamento(&agenda_demo(), &pedido).map(|(fim, achados)| {
                        let lista: Vec<String> =
                            achados.iter().map(|c| c.json()).collect();
                        format!(
                            "{{\"livre\":{},\"fim\":{},\"conflitos\":[{}]}}",
                            achados.is_empty(),
                            escapar(&fim),
                            lista.join(",")
                        )
                    })
                });
            match resultado {
                Ok(corpo_json) => responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &corpo_json,
                ),
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 504 Beleza & Estética em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
