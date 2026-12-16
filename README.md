# 🎲 ARA 877 · RPG de Mesa

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 877">

**Campanhas, fichas, mapas e mestragem — a mesa inteira roda na sua máquina, sem nuvem.**

O ARA 877 é o kit local do mestre: fichas de personagem com modificadores, CA, PV estimado e proficiência calculados; rolagem de dados em notação clássica (`2d6+3`, `1d20-1`) **com semente**, para auditar depois da sessão o que caiu na mesa; masmorra procedural em grade (salas ligadas por corredores, entrada, monstros e tesouro) exportável em SVG; e balanceamento de encontro por orçamento de XP ajustado pelo número de monstros.

![print da mesa](assets/print.png)

## O que ele faz

- **Fichas** — atributos FOR/DES/CON/INT/SAB/CAR com modificadores, CA por destreza, PV estimado por classe e nível, iniciativa e bônus de proficiência.
- **Dados auditáveis** — `rolar 2d6+3 --semente 42` sempre devolve os mesmos dados; a mesa confere a rolagem sem discussão.
- **Masmorra procedural** — salas sem sobreposição ligadas por corredores em L; mesma semente, mesmo mapa (texto ou SVG para imprimir).
- **Encontro balanceado** — XP bruto × multiplicador de quantidade comparado aos orçamentos fácil/médio/difícil/mortal do grupo: trivial, fácil, médio, difícil ou mortal.
- **Mesa web** — mapa quadriculado com miniaturas, fichas de papel ao lado e dados poliédricos que rolam, em `127.0.0.1:8770`.

![gráfico](assets/grafico.svg)

## Exemplo (saída real da demo)

```text
$ ./bin/ara877 demo
ARA 877 · RPG de Mesa — demo (dados fictícios, 2026-12-16)
Campanha: A Cripta do Farol Apagado

Fichas do grupo:
  Lia Pedra-lua — guerreira nível 5 | PV ~44 | CA 11 | iniciativa +1 | proficiência +3
  FOR 16 (+3) · DES 13 (+1) · CON 15 (+2) · INT 10 (+0) · SAB 12 (+1) · CAR 9 (-1)
  Tomás Vela — mago nível 5 | PV ~27 | CA 12 | iniciativa +2 | proficiência +3
  …
Rolagem auditável 2d6+3 (semente 42): dados [1, 3] +3 = 7
Masmorra procedural (semente 877): 40x24, 9 salas — E entrada, M monstro, T tesouro
  …
Encontro: 2 ogros (450 XP) + 2 goblins xamãs (200 XP)
  XP bruto 1300 × 2.0 = 2600 ajustado → dificuldade médio (orçamentos fácil/médio/difícil/mortal: 1000/2000/3000/4400)
```

## Como rodar

Pré-requisito: Rust (cargo). Zero crates externas — só a biblioteca padrão.

```sh
./bin/ara877 demo                                  # demonstração determinística
./bin/ara877 campanha exemplo/campanha-demo.json   # fichas + encontro do arquivo
./bin/ara877 rolar 1d20+5 --semente 42             # rolagem auditável
./bin/ara877 mapa --semente 877 --svg mapa.svg     # masmorra para imprimir
./bin/ara877 encontro 5 4 450,450,200,200          # balanceamento rápido
./bin/ara877 grafico assets/grafico.svg            # gráfico determinístico
./bin/ara877 serve                                 # mesa em http://127.0.0.1:8770
make check                                         # testes + gráfico byte a byte
```

O arquivo de campanha é um JSON com `campanha`, `grupo` (nome, classe, nível, atributos) e `monstros` (nome, xp) — veja `exemplo/campanha-demo.json`.

## API local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara877","porta":8770}` |
| `GET /api/demo` | texto da demonstração |
| `GET /api/mapa?semente=N` | masmorra em SVG + fichas + encontro de exemplo |
| `POST /api/rolar` | `{"notacao":"2d6+3","semente":42}` → dados e total |
| `POST /api/campanha` | JSON da campanha → relatório de fichas e encontro |

## Testes

```sh
cargo test   # 7 testes: dados, ficha, mapa, encontro, demo/gráfico, exemplo e servidor
```

## Privacidade

Tudo local e privado: o servidor escuta **só em 127.0.0.1**, sem rede externa, sem CDN, sem telemetria e sem log de acesso. Suas campanhas não saem da máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
