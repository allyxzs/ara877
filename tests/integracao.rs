use ara877::{grafico, nucleo, web};
use std::io::{Read, Write};
use std::net::TcpStream;

#[test]
fn rolagem_deterministica_e_limitada() {
    let a = nucleo::rolar("2d6+3", 42).unwrap();
    let b = nucleo::rolar("2d6+3", 42).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.dados.len(), 2);
    assert!(a.dados.iter().all(|d| (1..=6).contains(d)));
    assert_eq!(a.total, a.dados.iter().sum::<i64>() + 3);
    assert!(nucleo::rolar("banana", 1).is_err());
    assert!(nucleo::rolar("0d6", 1).is_err());
    assert!(nucleo::rolar("1d1", 1).is_err());
    let d20 = nucleo::rolar("d20-1", 7).unwrap();
    assert_eq!(d20.dados.len(), 1);
    assert_eq!(d20.modificador, -1);
}

#[test]
fn ficha_calcula_modificadores_ca_e_pv() {
    assert_eq!(nucleo::modificador(16), 3);
    assert_eq!(nucleo::modificador(9), -1);
    assert_eq!(nucleo::modificador(10), 0);
    assert_eq!(nucleo::bonus_proficiencia(5), 3);
    let grupo = nucleo::grupo_demo();
    let lia = &grupo[0];
    assert_eq!(lia.ca(), 11);
    assert!(lia.pv_estimados() > 30);
    assert!(lia.ficha().contains("FOR 16 (+3)"));
}

#[test]
fn mapa_procedural_deterministico_com_salas() {
    let a = nucleo::gerar_mapa(877, 40, 24);
    let b = nucleo::gerar_mapa(877, 40, 24);
    assert_eq!(a.grade, b.grade);
    assert!(a.salas.len() >= 4, "salas: {}", a.salas.len());
    let texto = a.grade.join("\n");
    assert!(texto.contains('E') && texto.contains('T'));
    let svg = nucleo::mapa_svg(&a);
    assert!(svg.starts_with("<svg") && svg.contains("</svg>"));
    let outro = nucleo::gerar_mapa(123, 40, 24);
    assert_ne!(a.grade, outro.grade);
}

#[test]
fn encontro_balanceia_por_xp_ajustado() {
    let e = nucleo::avaliar_encontro(5, 4, &[450, 450, 200, 200]);
    assert_eq!(e.xp_bruto, 1300);
    assert_eq!(e.xp_ajustado, 2600);
    assert_eq!(e.dificuldade, "médio");
    assert_eq!(nucleo::avaliar_encontro(1, 4, &[25]).dificuldade, "trivial");
    assert_eq!(nucleo::avaliar_encontro(1, 4, &[5000]).dificuldade, "mortal");
    assert_eq!(nucleo::limiares(5), (250, 500, 750, 1100));
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(nucleo::texto_demo(), nucleo::texto_demo());
    assert!(nucleo::texto_demo().contains("Cripta do Farol"));
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    assert!(grafico::grafico_svg().contains("distribuição exata de 2d6"));
}

#[test]
fn campanha_do_exemplo() {
    let texto = std::fs::read_to_string("exemplo/campanha-demo.json").unwrap();
    let rel = nucleo::analisar_campanha(&texto).unwrap();
    assert!(rel.contains("Lia Pedra-lua"));
    assert!(rel.contains("médio"));
    assert!(nucleo::analisar_campanha("{}").is_err());
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    resp
}

#[test]
fn servidor_health_demo_rolar_e_pagina() {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || web::atender(listener));
    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"ok\":true") && health.contains("\"agente\":\"ara877\"") && health.contains("8770"));
    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("Cripta do Farol"));
    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Mesa de RPG") && pagina.contains("dado"));
    let corpo = "{\"notacao\":\"2d6+3\",\"semente\":42}";
    let rol = pedir(porta, &format!("POST /api/rolar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}", corpo.len()));
    assert!(rol.contains("\"total\""), "{rol}");
    let mapa = pedir(porta, "GET /api/mapa?semente=877 HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(mapa.contains("\"salas\"") && mapa.contains("<svg"));
    let nf = pedir(porta, "GET /nada HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(nf.contains("404"));
}
