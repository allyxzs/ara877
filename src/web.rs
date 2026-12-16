//! UI-objeto do ARA 877: a mesa de RPG vista de cima — mapa quadriculado
//! com miniaturas, fichas de papel ao lado e dados poliédricos que rolam.
//! Tudo inline, sem CDN; servidor só em 127.0.0.1.

use crate::nucleo;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub const PORTA: u16 = 8770;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 877 · RPG de Mesa — a mesa do mestre</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#171008;color:#f3e9d2;font-family:Georgia,serif;padding:18px}
.mesa{max-width:1020px;margin:0 auto;background:repeating-linear-gradient(90deg,#4a3220 0 120px,#43301e 120px 240px);
border:6px solid #241608;border-radius:14px;padding:20px 24px 24px;box-shadow:0 22px 46px #000c}
h1{margin:0;font-size:27px;letter-spacing:.5px}.sub{color:#d8b978;font-style:italic;font-size:14px}
.tabuleiro{display:grid;grid-template-columns:1.65fr 1fr;gap:18px;margin-top:16px}
@media(max-width:760px){.tabuleiro{grid-template-columns:1fr}}
.mapa{background:#e8dcc0;border:3px solid #241608;border-radius:6px;padding:8px;box-shadow:inset 0 0 30px #0003}
.mapa svg{width:100%;height:auto;display:block}
.ficha{background:#f7efdb;color:#33241a;border:1px solid #c9b48a;border-radius:4px;padding:12px 14px;
margin-bottom:12px;transform:rotate(-.6deg);box-shadow:0 6px 14px #0008;font-size:14px;line-height:1.5}
.ficha:nth-child(2){transform:rotate(.8deg)}.ficha b{font-size:16px}
.dados{display:flex;gap:14px;align-items:center;margin-top:18px;flex-wrap:wrap}
.dado{width:74px;height:74px;display:grid;place-items:center;font-size:30px;font-weight:bold;color:#f7efdb;
background:#8a3324;clip-path:polygon(50% 0,93% 25%,93% 75%,50% 100%,7% 75%,7% 25%);text-shadow:0 2px 2px #000}
.dado.d6{background:#44583c;clip-path:none;border-radius:12px;border:3px solid #241608}
.dado.rolando{animation:rola .55s ease}
@keyframes rola{0%{transform:rotate(0) translateY(0)}35%{transform:rotate(160deg) translateY(-16px)}100%{transform:rotate(360deg) translateY(0)}}
button{background:#e8b34b;color:#33241a;border:2px solid #241608;border-radius:8px;padding:11px 18px;
font:inherit;font-weight:bold;cursor:pointer;box-shadow:0 4px 0 #241608}
button:active{transform:translateY(3px);box-shadow:0 1px 0 #241608}
input,select{background:#241608;color:#f3e9d2;border:1px solid #d8b978;border-radius:5px;padding:8px;font:inherit}
label{font-size:13px;color:#d8b978;display:flex;flex-direction:column;gap:4px}
#registro{background:#241608;border:1px dashed #d8b978;border-radius:6px;padding:12px 14px;margin-top:16px;
font-family:monospace;font-size:13.5px;white-space:pre-wrap;min-height:64px}
.rodape{margin-top:12px;color:#d8b978;font-size:13px;font-style:italic}
</style></head><body>
<div class="mesa">
 <h1>🎲 Mesa de RPG · ARA 877</h1>
 <div class="sub">campanhas, fichas, mapas e mestragem — só nesta máquina, 127.0.0.1:8770</div>
 <div class="tabuleiro">
  <div class="mapa" id="mapa">desenhando a masmorra…</div>
  <div id="fichas"></div>
 </div>
 <div class="dados">
  <div class="dado" id="d20">20</div><div class="dado d6" id="d6">6</div>
  <label>notação <input id="notacao" value="2d6+3" size="9"></label>
  <label>semente <input id="semente" type="number" value="42" style="width:90px"></label>
  <button id="rolar">ROLAR OS DADOS</button>
  <button id="nova">NOVA MASMORRA</button>
 </div>
 <div id="registro">o mestre espera… role os dados ou gere uma masmorra.</div>
 <div class="rodape">a mesma semente sempre rola os mesmos dados e desenha a mesma masmorra — a mesa pode auditar depois. E entrada · M monstro · T tesouro.</div>
</div>
<script>
const $=id=>document.getElementById(id);
async function carregar(semente){
  const r=await fetch("/api/mapa?semente="+semente); const d=await r.json();
  $("mapa").innerHTML=d.svg;
  $("fichas").innerHTML=d.fichas.map(f=>`<div class="ficha">${f.replace(/\n/g,"<br>")}</div>`).join("");
  $("registro").textContent=`masmorra da semente ${semente}: ${d.salas} salas ligadas por corredores.\n${d.encontro}`;
}
$("rolar").onclick=async()=>{
  for(const id of ["d20","d6"]){const e=$(id);e.classList.remove("rolando");void e.offsetWidth;e.classList.add("rolando");}
  const r=await fetch("/api/rolar",{method:"POST",headers:{"content-type":"application/json"},
    body:JSON.stringify({notacao:$("notacao").value,semente:+$("semente").value})});
  const d=await r.json();
  if(d.ok){$("d20").textContent=d.total;$("d6").textContent=d.dados[0];
    $("registro").textContent=`${d.notacao} (semente ${$("semente").value}): dados [${d.dados.join(", ")}] ${d.modificador>=0?"+":""}${d.modificador} = ${d.total}`;}
  else $("registro").textContent="erro: "+d.erro;
};
$("nova").onclick=()=>{const s=Math.floor(Math.random()*100000);$("semente").value=s;carregar(s);};
carregar(877);
</script></body></html>
"##;

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resp = format!("HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len());
    let _ = stream.write_all(resp.as_bytes());
}

fn tratar(mut stream: TcpStream) {
    let mut buf = [0u8; 16384];
    let n = match stream.read(&mut buf) { Ok(n) if n > 0 => n, _ => return };
    let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let mut corpo = partes.next().unwrap_or("").to_string();
    // corpo pode vir em mais de um pacote
    let tamanho: usize = cabecalho.lines()
        .find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
        .unwrap_or(0);
    while corpo.len() < tamanho {
        let mut mais = [0u8; 8192];
        match stream.read(&mut mais) { Ok(0) | Err(_) => break, Ok(m) => corpo.push_str(&String::from_utf8_lossy(&mais[..m])) }
    }
    let linha = cabecalho.lines().next().unwrap_or("");
    let mut it = linha.split_whitespace();
    let metodo = it.next().unwrap_or(""); let caminho = it.next().unwrap_or("/");
    let (rota, consulta) = caminho.split_once('?').unwrap_or((caminho, ""));
    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html", PAGINA),
        ("GET", "/api/health") => responder(&mut stream, "200 OK", "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara877\",\"porta\":{PORTA}}}")),
        ("GET", "/api/demo") => responder(&mut stream, "200 OK", "application/json",
            &format!("{{\"ok\":true,\"demo\":\"{}\"}}", nucleo::escapar_json(&nucleo::texto_demo()))),
        ("GET", "/api/mapa") => {
            let semente: u64 = consulta.split('&').find_map(|p| p.strip_prefix("semente="))
                .and_then(|v| v.parse().ok()).unwrap_or(877);
            let mapa = nucleo::gerar_mapa(semente, 40, 24);
            let fichas: Vec<String> = nucleo::grupo_demo().iter()
                .map(|p| format!("\"{}\"", nucleo::escapar_json(&p.ficha()))).collect();
            let enc = nucleo::avaliar_encontro(5, 4, &[450, 450, 200, 200]);
            responder(&mut stream, "200 OK", "application/json", &format!(
                "{{\"ok\":true,\"salas\":{},\"svg\":\"{}\",\"fichas\":[{}],\"encontro\":\"encontro de exemplo: XP {} ajustado → {}\"}}",
                mapa.salas.len(), nucleo::escapar_json(&nucleo::mapa_svg(&mapa)),
                fichas.join(","), enc.xp_ajustado, enc.dificuldade));
        }
        ("POST", "/api/rolar") => {
            let notacao = nucleo::extrair_strs(&corpo, "notacao").into_iter().next().unwrap_or_else(|| "1d20".into());
            let semente = nucleo::extrair_ints(&corpo, "semente").into_iter().next().unwrap_or(42) as u64;
            match nucleo::rolar(&notacao, semente) {
                Ok(r) => responder(&mut stream, "200 OK", "application/json", &format!(
                    "{{\"ok\":true,\"notacao\":\"{}\",\"dados\":[{}],\"modificador\":{},\"total\":{}}}",
                    r.notacao, r.dados.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(","), r.modificador, r.total)),
                Err(e) => responder(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"ok\":false,\"erro\":\"{}\"}}", nucleo::escapar_json(&e))),
            }
        }
        ("POST", "/api/campanha") => match nucleo::analisar_campanha(&corpo) {
            Ok(t) => responder(&mut stream, "200 OK", "application/json",
                &format!("{{\"ok\":true,\"relatorio\":\"{}\"}}", nucleo::escapar_json(&t))),
            Err(e) => responder(&mut stream, "400 Bad Request", "application/json",
                &format!("{{\"ok\":false,\"erro\":\"{}\"}}", nucleo::escapar_json(&e))),
        },
        _ => responder(&mut stream, "404 Not Found", "application/json", "{\"ok\":false,\"erro\":\"rota não encontrada\"}"),
    }
}

pub fn atender(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream { std::thread::spawn(move || tratar(s)); }
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 877 — mesa posta em http://127.0.0.1:{porta} (só nesta máquina; Ctrl+C recolhe os dados)");
    atender(listener);
    Ok(())
}
