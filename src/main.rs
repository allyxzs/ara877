use ara877::{grafico, nucleo, web};
use std::process::ExitCode;

fn uso() {
    println!("ARA 877 · RPG de Mesa — campanhas, fichas, mapas e mestragem (local, sem nuvem)\n\nUso:\n  ara877 demo                      demonstração determinística\n  ara877 campanha <arquivo.json>   fichas do grupo + encontro do arquivo\n  ara877 rolar <NdM+K> [--semente N]  rolagem auditável com semente\n  ara877 mapa [--semente N] [--svg arquivo.svg]  masmorra procedural\n  ara877 encontro <nivel> <grupo> <xp,xp,...>    balanceamento\n  ara877 grafico [arquivo.svg]     gráfico determinístico\n  ara877 serve [--porta N]         mesa web em 127.0.0.1:8770\n  ara877 --version");
}

fn valor_flag(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == nome).map(|w| w[1].clone())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "-V" => { println!("ara877 1.0.0"); ExitCode::SUCCESS }
        "--help" | "-h" | "ajuda" => { uso(); ExitCode::SUCCESS }
        "demo" => { print!("{}", nucleo::texto_demo()); ExitCode::SUCCESS }
        "campanha" => {
            let Some(arq) = args.get(1) else { eprintln!("uso: ara877 campanha <arquivo.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(arq).map_err(|e| e.to_string()).and_then(|t| nucleo::analisar_campanha(&t)) {
                Ok(t) => { print!("{t}"); ExitCode::SUCCESS }
                Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
            }
        }
        "rolar" => {
            let notacao = args.get(1).map(|s| s.as_str()).unwrap_or("1d20");
            let semente: u64 = valor_flag(&args, "--semente").and_then(|v| v.parse().ok()).unwrap_or(42);
            match nucleo::rolar(notacao, semente) {
                Ok(r) => { println!("{} (semente {}): dados {:?} {:+} = {}", r.notacao, semente, r.dados, r.modificador, r.total); ExitCode::SUCCESS }
                Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
            }
        }
        "mapa" => {
            let semente: u64 = valor_flag(&args, "--semente").and_then(|v| v.parse().ok()).unwrap_or(877);
            let mapa = nucleo::gerar_mapa(semente, 40, 24);
            if let Some(arq) = valor_flag(&args, "--svg") {
                if let Err(e) = std::fs::write(&arq, nucleo::mapa_svg(&mapa)) { eprintln!("erro: {e}"); return ExitCode::FAILURE; }
                println!("mapa da semente {semente} ({} salas) gravado em {arq}", mapa.salas.len());
            } else {
                println!("Masmorra da semente {semente} — {} salas (E entrada, M monstro, T tesouro)", mapa.salas.len());
                for linha in &mapa.grade { println!("{linha}"); }
            }
            ExitCode::SUCCESS
        }
        "encontro" => {
            let nivel: i64 = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(5);
            let grupo: i64 = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(4);
            let xps: Vec<i64> = args.get(3).map(|v| v.split(',').filter_map(|p| p.trim().parse().ok()).collect()).unwrap_or_default();
            let e = nucleo::avaliar_encontro(nivel, grupo, &xps);
            println!("encontro nível {nivel}, grupo de {grupo}, {} monstros: XP {} × {:.1} = {} → {} (fácil/médio/difícil/mortal: {}/{}/{}/{})",
                xps.len(), e.xp_bruto, e.multiplicador, e.xp_ajustado, e.dificuldade,
                e.orcamentos.0, e.orcamentos.1, e.orcamentos.2, e.orcamentos.3);
            ExitCode::SUCCESS
        }
        "grafico" => {
            let svg = grafico::grafico_svg();
            match args.get(1) {
                Some(arq) => match std::fs::write(arq, &svg) {
                    Ok(()) => { println!("gráfico gravado em {arq}"); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
                },
                None => { print!("{svg}"); ExitCode::SUCCESS }
            }
        }
        "serve" => {
            let porta: u16 = valor_flag(&args, "--porta").and_then(|v| v.parse().ok()).unwrap_or(web::PORTA);
            match web::servir(porta) { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE } }
        }
        outro => { eprintln!("comando desconhecido: {outro}\n"); uso(); ExitCode::FAILURE }
    }
}
