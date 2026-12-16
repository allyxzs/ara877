#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): a mesa de RPG com
mapa quadriculado, fichas e dados; o GIF rola o d20 e move a miniatura."""
import math, os
from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def fonte(t, negrito=False):
    for c in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
              else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(c):
            return ImageFont.truetype(c, t)
    return ImageFont.load_default()

# mini-masmorra fixa para o print (salas e corredores)
SALAS = [(2,2,7,5),(12,2,6,4),(22,3,7,5),(5,10,6,4),(16,9,7,5),(25,11,5,4)]

def cena(quadro=0):
    im = Image.new("RGB", (W, H), (23, 16, 8))
    d = ImageDraw.Draw(im)
    for i in range(0, W, 120):
        d.rectangle([i, 0, i + 120, H], fill=(74, 50, 32) if (i // 120) % 2 == 0 else (67, 45, 29))
    d.rounded_rectangle([18, 14, W - 18, H - 14], 14, outline=(36, 22, 8), width=5)
    d.text((42, 34), "Mesa de RPG · ARA 877", font=fonte(26, True), fill=(243, 233, 210))
    d.text((W - 42, 40), "127.0.0.1:8770", font=fonte(14), fill=(216, 185, 120), anchor="ra")
    # mapa quadriculado
    mx, my, c = 42, 84, 15
    d.rounded_rectangle([mx - 8, my - 8, mx + 32 * c + 8, my + 17 * c + 8], 6, fill=(232, 220, 192), outline=(36, 22, 8), width=3)
    piso = set()
    for (sx, sy, sw, sh) in SALAS:
        for yy in range(sy, sy + sh):
            for xx in range(sx, sx + sw):
                piso.add((xx, yy))
    centros = [(sx + sw // 2, sy + sh // 2) for (sx, sy, sw, sh) in SALAS]
    for (x1, y1), (x2, y2) in zip(centros, centros[1:]):
        x, y = x1, y1
        while x != x2:
            piso.add((x, y)); x += 1 if x2 > x else -1
        while y != y2:
            piso.add((x, y)); y += 1 if y2 > y else -1
        piso.add((x, y))
    for yy in range(17):
        for xx in range(32):
            cor = (243, 233, 210) if (xx, yy) in piso else (58, 44, 30)
            d.rectangle([mx + xx * c, my + yy * c, mx + xx * c + c - 1, my + yy * c + c - 1], fill=cor)
    for (x, y), letra, cor in [(centros[0], "E", (127, 176, 105)), (centros[-1], "T", (232, 179, 75)),
                               (centros[2], "M", (192, 57, 43)), (centros[4], "M", (192, 57, 43))]:
        d.ellipse([mx + x * c + 1, my + y * c + 1, mx + x * c + c - 2, my + y * c + c - 2], fill=cor, outline=(36, 22, 8))
        d.text((mx + x * c + c / 2, my + y * c + c / 2), letra, font=fonte(10, True), fill=(36, 22, 8), anchor="mm")
    # miniatura andando pelo corredor
    caminho = sorted(piso, key=lambda p: (p[0] + p[1]))
    px, py = caminho[min(quadro * 14, len(caminho) - 1)]
    d.ellipse([mx + px * c - 3, my + py * c - 6, mx + px * c + c + 2, my + py * c + c - 1],
              fill=(51, 101, 138), outline=(243, 233, 210), width=2)
    # fichas
    fichas = [("Lia Pedra-lua", "guerreira nv 5 · PV ~44 · CA 11"), ("Tomás Vela", "mago nv 5 · INT 17 (+3)"),
              ("Iara do Brejo", "druida nv 5 · SAB 16 (+3)")]
    for i, (nome, linha) in enumerate(fichas):
        y = 84 + i * 86
        d.rounded_rectangle([548, y, 778, y + 74], 5, fill=(247, 239, 219), outline=(201, 180, 138), width=2)
        d.text((564, y + 12), nome, font=fonte(16, True), fill=(51, 36, 26))
        d.text((564, y + 38), linha, font=fonte(13), fill=(107, 84, 62))
    # dados
    valores = [4, 11, 17, 8, 20, 13, 6, 15]
    v = valores[quadro % len(valores)]
    cx, cy, r = 600, 392, 40
    pts = [(cx + r * math.cos(math.radians(-90 + 60 * k)), cy + r * math.sin(math.radians(-90 + 60 * k))) for k in range(6)]
    d.polygon(pts, fill=(138, 51, 36), outline=(232, 179, 75), width=3)
    d.text((cx, cy), str(v), font=fonte(26, True), fill=(247, 239, 219), anchor="mm")
    d.rounded_rectangle([668, 356, 736, 424], 12, fill=(68, 88, 60), outline=(36, 22, 8), width=3)
    d.text((702, 390), str(1 + quadro % 6), font=fonte(28, True), fill=(247, 239, 219), anchor="mm")
    d.text((42, H - 44), "2d6+3 (semente 42) · encontro médio: XP 2600 ajustado", font=fonte(14), fill=(216, 185, 120))
    return im

if __name__ == "__main__":
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(4).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=220, loop=0)
    print("assets do ARA 877 gerados")
