//! Gráfico determinístico: distribuição exata de 2d6 e orçamentos de
//! XP de encontro por nível (grupo de 4).

use crate::nucleo::limiares;

pub fn grafico_svg() -> String {
    let (w, h) = (820, 460);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#f3e9d2\"/>\n");
    s.push_str("<text x=\"40\" y=\"42\" font-family=\"Georgia,serif\" font-size=\"22\" font-weight=\"bold\" fill=\"#33241a\">ARA 877 · RPG de Mesa — a curva dos dados e o orçamento do encontro</text>\n");
    s.push_str("<text x=\"40\" y=\"66\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#6b543e\">distribuição exata de 2d6 (36 combinações) · à direita, XP mortal de um grupo de 4 por nível</text>\n");
    // 2d6
    let contagens = [1,2,3,4,5,6,5,4,3,2,1];
    for (i, c) in contagens.iter().enumerate() {
        let x = 50 + i * 34; let altura = c * 26; let y = 360 - altura;
        s.push_str(&format!("<rect x=\"{x}\" y=\"{y}\" width=\"26\" height=\"{altura}\" fill=\"#8a3324\" stroke=\"#33241a\"/>\n"));
        s.push_str(&format!("<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"11\" text-anchor=\"middle\" fill=\"#33241a\">{c}</text>\n", x + 13, y - 6));
        s.push_str(&format!("<text x=\"{}\" y=\"382\" font-family=\"monospace\" font-size=\"12\" text-anchor=\"middle\" fill=\"#33241a\">{}</text>\n", x + 13, i + 2));
    }
    s.push_str("<line x1=\"44\" y1=\"360\" x2=\"430\" y2=\"360\" stroke=\"#33241a\" stroke-width=\"2\"/>\n");
    s.push_str("<text x=\"50\" y=\"408\" font-family=\"Georgia,serif\" font-size=\"13\" font-style=\"italic\" fill=\"#6b543e\">o 7 sai 6 vezes em 36 — a mesa sente isso sem saber a conta</text>\n");
    // XP mortal grupo de 4, níveis 1..10
    let maximo = limiares(10).3 * 4;
    for nivel in 1..=10i64 {
        let mortal = limiares(nivel).3 * 4;
        let y = 110 + (nivel - 1) * 26;
        let largura = (mortal as f64 / maximo as f64 * 240.0) as i64;
        s.push_str(&format!("<text x=\"470\" y=\"{}\" font-family=\"monospace\" font-size=\"11\" fill=\"#33241a\">nv {nivel}</text>\n", y + 12));
        s.push_str(&format!("<rect x=\"516\" y=\"{y}\" width=\"{largura}\" height=\"16\" fill=\"#44583c\" stroke=\"#33241a\"/>\n"));
        s.push_str(&format!("<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"11\" fill=\"#33241a\">{mortal}</text>\n", 522 + largura, y + 12));
    }
    s.push_str("</svg>\n");
    s
}
