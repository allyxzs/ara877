//! Núcleo do ARA 877 — RPG de Mesa: fichas, dados com semente,
//! masmorra procedural e balanceamento de encontro. Só stdlib.

#[derive(Debug, Clone)]
pub struct Rng(u64);
impl Rng {
    pub fn novo(semente: u64) -> Self { Rng(if semente == 0 { 0x9E3779B97F4A7C15 } else { semente }) }
    pub fn proximo(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    pub fn faixa(&mut self, min: i64, max: i64) -> i64 {
        if max <= min { return min; }
        min + (self.proximo() % ((max - min + 1) as u64)) as i64
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rolagem { pub notacao: String, pub dados: Vec<i64>, pub modificador: i64, pub total: i64 }

/// Rola notação clássica `NdM+K` (ex.: 2d6+3, 1d20, 4d6-1) com semente:
/// a mesma semente sempre produz os mesmos dados — ótimo para auditar
/// uma rolagem da mesa depois da sessão.
pub fn rolar(notacao: &str, semente: u64) -> Result<Rolagem, String> {
    let t = notacao.trim().to_lowercase().replace(' ', "");
    let pos_d = t.find('d').ok_or_else(|| format!("notação inválida: {notacao} (use NdM+K)"))?;
    let (dados_parte, modificador) = match t[pos_d..].find(['+', '-']) {
        Some(i) => {
            let corte = pos_d + i;
            let m: i64 = t[corte..].parse().map_err(|_| format!("modificador inválido em {notacao}"))?;
            (t[..corte].to_string(), m)
        }
        None => (t.clone(), 0),
    };
    let (n_s, m_s) = dados_parte.split_once('d').ok_or_else(|| format!("notação inválida: {notacao}"))?;
    let n: i64 = if n_s.is_empty() { 1 } else { n_s.parse().map_err(|_| "quantidade de dados inválida".to_string())? };
    let faces: i64 = m_s.parse().map_err(|_| "número de faces inválido".to_string())?;
    if !(1..=100).contains(&n) { return Err("quantidade de dados deve ficar entre 1 e 100".into()); }
    if !(2..=1000).contains(&faces) { return Err("faces devem ficar entre 2 e 1000".into()); }
    let mut rng = Rng::novo(semente);
    let dados: Vec<i64> = (0..n).map(|_| rng.faixa(1, faces)).collect();
    let total = dados.iter().sum::<i64>() + modificador;
    Ok(Rolagem { notacao: t, dados, modificador, total })
}

pub fn modificador(atributo: i64) -> i64 { (atributo - 10).div_euclid(2) }
pub fn bonus_proficiencia(nivel: i64) -> i64 { 2 + (nivel.clamp(1, 20) - 1) / 4 }

#[derive(Debug, Clone)]
pub struct Personagem {
    pub nome: String, pub classe: String, pub nivel: i64,
    /// FOR, DES, CON, INT, SAB, CAR
    pub atributos: [i64; 6],
}
impl Personagem {
    pub fn ca(&self) -> i64 { 10 + modificador(self.atributos[1]) }
    pub fn iniciativa(&self) -> i64 { modificador(self.atributos[1]) }
    pub fn pv_estimados(&self) -> i64 {
        let dado_vida = match self.classe.to_lowercase().as_str() {
            c if c.contains("barbar") => 12,
            c if c.contains("guerreir") || c.contains("paladin") => 10,
            c if c.contains("mago") || c.contains("feiticeir") => 6,
            _ => 8,
        };
        let con = modificador(self.atributos[2]);
        (dado_vida + con + (self.nivel - 1) * (dado_vida / 2 + 1 + con)).max(self.nivel)
    }
    pub fn ficha(&self) -> String {
        let nomes = ["FOR", "DES", "CON", "INT", "SAB", "CAR"];
        let attrs: Vec<String> = nomes.iter().zip(self.atributos.iter())
            .map(|(n, v)| format!("{n} {v} ({:+})", modificador(*v))).collect();
        format!("{} — {} nível {} | PV ~{} | CA {} | iniciativa {:+} | proficiência {:+}\n  {}",
            self.nome, self.classe, self.nivel, self.pv_estimados(), self.ca(),
            self.iniciativa(), bonus_proficiencia(self.nivel), attrs.join(" · "))
    }
}

#[derive(Debug, Clone)]
pub struct Sala { pub x: i64, pub y: i64, pub largura: i64, pub altura: i64 }
impl Sala { fn centro(&self) -> (i64, i64) { (self.x + self.largura / 2, self.y + self.altura / 2) } }

#[derive(Debug, Clone)]
pub struct Mapa { pub largura: i64, pub altura: i64, pub grade: Vec<String>, pub salas: Vec<Sala> }

/// Masmorra procedural: salas retangulares sem sobreposição ligadas por
/// corredores em L. Determinística para a mesma semente.
pub fn gerar_mapa(semente: u64, largura: i64, altura: i64) -> Mapa {
    let largura = largura.clamp(16, 80); let altura = altura.clamp(12, 60);
    let mut rng = Rng::novo(semente);
    let mut celulas = vec![vec!['#'; largura as usize]; altura as usize];
    let mut salas: Vec<Sala> = Vec::new();
    for _ in 0..220 {
        if salas.len() >= 9 { break; }
        let w = rng.faixa(4, 9); let h = rng.faixa(3, 6);
        let x = rng.faixa(1, largura - w - 1); let y = rng.faixa(1, altura - h - 1);
        let nova = Sala { x, y, largura: w, altura: h };
        let colide = salas.iter().any(|s| x - 1 < s.x + s.largura && x + w + 1 > s.x && y - 1 < s.y + s.altura && y + h + 1 > s.y);
        if colide { continue; }
        for yy in y..y + h { for xx in x..x + w { celulas[yy as usize][xx as usize] = '.'; } }
        salas.push(nova);
    }
    for par in salas.windows(2) {
        let (mut x, mut y) = par[0].centro(); let (tx, ty) = par[1].centro();
        while x != tx { celulas[y as usize][x as usize] = '.'; x += (tx - x).signum(); }
        while y != ty { celulas[y as usize][x as usize] = '.'; y += (ty - y).signum(); }
        celulas[y as usize][x as usize] = '.';
    }
    if let Some(s) = salas.first() { let (x, y) = s.centro(); celulas[y as usize][x as usize] = 'E'; }
    if let Some(s) = salas.last() { let (x, y) = s.centro(); celulas[y as usize][x as usize] = 'T'; }
    for s in salas.iter().skip(1).take(3) {
        let (x, y) = s.centro();
        if celulas[y as usize][x as usize] == '.' { celulas[y as usize][x as usize] = 'M'; }
    }
    Mapa { largura, altura, grade: celulas.iter().map(|l| l.iter().collect()).collect(), salas }
}

pub fn mapa_svg(mapa: &Mapa) -> String {
    let c = 18;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#241a12\"/>\n",
        mapa.largura * c, mapa.altura * c, mapa.largura * c, mapa.altura * c);
    for (y, linha) in mapa.grade.iter().enumerate() {
        for (x, ch) in linha.chars().enumerate() {
            let cor = match ch { '#' => "#3a2c1e", 'E' => "#7fb069", 'T' => "#e8b34b", 'M' => "#c0392b", _ => "#e8dcc0" };
            s.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{c}\" height=\"{c}\" fill=\"{cor}\" stroke=\"#241a12\" stroke-width=\"0.5\"/>\n", x as i64 * c, y as i64 * c));
            if !"#. ".contains(ch) {
                s.push_str(&format!("<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"12\" font-weight=\"bold\" text-anchor=\"middle\" fill=\"#241a12\">{ch}</text>\n", x as i64 * c + c / 2, y as i64 * c + 13));
            }
        }
    }
    s.push_str("</svg>\n"); s
}

/// Limiar de XP por personagem (fácil/médio/difícil/mortal), tabela
/// simplificada inspirada nos limiares clássicos de encontro.
pub fn limiares(nivel: i64) -> (i64, i64, i64, i64) {
    const T: [(i64, i64, i64, i64); 20] = [
        (25,50,75,100),(50,100,150,200),(75,150,225,400),(125,250,375,500),(250,500,750,1100),
        (300,600,900,1400),(350,750,1100,1700),(450,900,1400,2100),(550,1100,1600,2400),(600,1200,1900,2800),
        (800,1600,2400,3600),(1000,2000,3000,4500),(1100,2200,3400,5100),(1250,2500,3800,5700),(1400,2800,4300,6400),
        (1600,3200,4800,7200),(2000,3900,5900,8800),(2100,4200,6300,9500),(2400,4900,7300,10900),(2800,5700,8500,12700)];
    T[(nivel.clamp(1, 20) - 1) as usize]
}

#[derive(Debug, Clone)]
pub struct Encontro { pub xp_bruto: i64, pub xp_ajustado: i64, pub multiplicador: f64, pub dificuldade: String, pub orcamentos: (i64, i64, i64, i64) }

pub fn avaliar_encontro(nivel_medio: i64, tamanho_grupo: i64, xps_monstros: &[i64]) -> Encontro {
    let bruto: i64 = xps_monstros.iter().sum();
    let mult = match xps_monstros.len() { 0 | 1 => 1.0, 2 => 1.5, 3..=6 => 2.0, 7..=10 => 2.5, 11..=14 => 3.0, _ => 4.0 };
    let ajustado = (bruto as f64 * mult).round() as i64;
    let l = limiares(nivel_medio);
    let g = tamanho_grupo.max(1);
    let orc = (l.0 * g, l.1 * g, l.2 * g, l.3 * g);
    let dificuldade = if ajustado < orc.0 { "trivial" } else if ajustado < orc.1 { "fácil" }
        else if ajustado < orc.2 { "médio" } else if ajustado < orc.3 { "difícil" } else { "mortal" };
    Encontro { xp_bruto: bruto, xp_ajustado: ajustado, multiplicador: mult, dificuldade: dificuldade.into(), orcamentos: orc }
}

// --- leitura mínima de JSON (só o formato do exemplo) ---
pub fn extrair_strs(texto: &str, chave: &str) -> Vec<String> {
    let mut out = Vec::new(); let busca = format!("\"{chave}\"");
    let mut resto = texto;
    while let Some(i) = resto.find(&busca) {
        resto = &resto[i + busca.len()..];
        if let Some(c) = resto.find(':') {
            let depois = resto[c + 1..].trim_start();
            if let Some(sem) = depois.strip_prefix('"') {
                if let Some(fim) = sem.find('"') { out.push(sem[..fim].to_string()); resto = &sem[fim..]; continue; }
            }
        }
        break;
    }
    out
}
pub fn extrair_ints(texto: &str, chave: &str) -> Vec<i64> {
    let mut out = Vec::new(); let busca = format!("\"{chave}\"");
    let mut resto = texto;
    while let Some(i) = resto.find(&busca) {
        resto = &resto[i + busca.len()..];
        if let Some(c) = resto.find(':') {
            let depois = resto[c + 1..].trim_start();
            let num: String = depois.chars().take_while(|ch| ch.is_ascii_digit() || *ch == '-').collect();
            if let Ok(v) = num.parse() { out.push(v); }
        }
    }
    out
}
pub fn extrair_atributos(texto: &str) -> Vec<[i64; 6]> {
    let mut out = Vec::new(); let mut resto = texto;
    while let Some(i) = resto.find("\"atributos\"") {
        resto = &resto[i..];
        if let (Some(a), Some(b)) = (resto.find('['), resto.find(']')) {
            let nums: Vec<i64> = resto[a + 1..b].split(',').filter_map(|p| p.trim().parse().ok()).collect();
            if nums.len() == 6 { out.push([nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]]); }
            resto = &resto[b..];
        } else { break; }
    }
    out
}

pub fn grupo_demo() -> Vec<Personagem> {
    vec![
        Personagem { nome: "Lia Pedra-lua".into(), classe: "guerreira".into(), nivel: 5, atributos: [16, 13, 15, 10, 12, 9] },
        Personagem { nome: "Tomás Vela".into(), classe: "mago".into(), nivel: 5, atributos: [8, 14, 12, 17, 13, 10] },
        Personagem { nome: "Iara do Brejo".into(), classe: "druida".into(), nivel: 5, atributos: [11, 12, 14, 13, 16, 12] },
        Personagem { nome: "Rui Passo-leve".into(), classe: "ladino".into(), nivel: 5, atributos: [10, 17, 13, 14, 11, 15] },
    ]
}

pub fn texto_demo() -> String {
    let grupo = grupo_demo();
    let mapa = gerar_mapa(877, 40, 24);
    let rol = rolar("2d6+3", 42).unwrap();
    let enc = avaliar_encontro(5, 4, &[450, 450, 200, 200]);
    let mut s = String::from("ARA 877 · RPG de Mesa — demo (dados fictícios, 2026-12-16)\n");
    s.push_str("Campanha: A Cripta do Farol Apagado\n\nFichas do grupo:\n");
    for p in &grupo { s.push_str(&format!("  {}\n", p.ficha())); }
    s.push_str(&format!("\nRolagem auditável 2d6+3 (semente 42): dados {:?} {:+} = {}\n", rol.dados, rol.modificador, rol.total));
    s.push_str(&format!("Masmorra procedural (semente 877): {}x{}, {} salas — E entrada, M monstro, T tesouro\n", mapa.largura, mapa.altura, mapa.salas.len()));
    for linha in &mapa.grade { s.push_str(&format!("  {linha}\n")); }
    s.push_str(&format!("\nEncontro: 2 ogros (450 XP) + 2 goblins xamãs (200 XP)\n  XP bruto {} × {:.1} = {} ajustado → dificuldade {} (orçamentos fácil/médio/difícil/mortal: {}/{}/{}/{})\n",
        enc.xp_bruto, enc.multiplicador, enc.xp_ajustado, enc.dificuldade,
        enc.orcamentos.0, enc.orcamentos.1, enc.orcamentos.2, enc.orcamentos.3));
    s
}

pub fn analisar_campanha(texto: &str) -> Result<String, String> {
    let nomes = extrair_strs(texto, "nome");
    let classes = extrair_strs(texto, "classe");
    let niveis = extrair_ints(texto, "nivel");
    let attrs = extrair_atributos(texto);
    let xps = extrair_ints(texto, "xp");
    if classes.is_empty() || attrs.is_empty() { return Err("JSON sem grupo: esperado \"grupo\" com nome/classe/nivel/atributos".into()); }
    let campanha = extrair_strs(texto, "campanha").into_iter().next().unwrap_or_else(|| "sem nome".into());
    let mut s = format!("Campanha: {campanha}\n\nFichas:\n");
    let n = classes.len().min(attrs.len());
    let mut soma_nivel = 0;
    for i in 0..n {
        let nivel = niveis.get(i).copied().unwrap_or(1); soma_nivel += nivel;
        let p = Personagem { nome: nomes.get(i).cloned().unwrap_or_else(|| format!("personagem {}", i + 1)),
            classe: classes[i].clone(), nivel, atributos: attrs[i] };
        s.push_str(&format!("  {}\n", p.ficha()));
    }
    if !xps.is_empty() {
        let medio = (soma_nivel as f64 / n as f64).round() as i64;
        let enc = avaliar_encontro(medio, n as i64, &xps);
        s.push_str(&format!("\nEncontro ({} monstros, grupo nível médio {}): XP {} × {:.1} = {} → {}\n",
            xps.len(), medio, enc.xp_bruto, enc.multiplicador, enc.xp_ajustado, enc.dificuldade));
    }
    Ok(s)
}

pub fn escapar_json(t: &str) -> String {
    t.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
