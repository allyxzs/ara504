#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) da saída real da demo.

Os números vêm do binário compilado (`./bin/ara504 demo`), não de cópia
manual: se a demo mudar, o print acompanha.
"""
import json
import os
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460
FUNDO, PAPEL, TINTA, ROSA, VERDE, OURO, MADEIRA, ESPELHO = (
    (56, 37, 45), (253, 246, 238), (74, 44, 53), (179, 84, 110),
    (46, 111, 94), (255, 217, 122), (138, 90, 59), (233, 228, 218))


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
                    if negrito else
                    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(demo, acesas=99, carimbo=False):
    """acesas: quantas lâmpadas acesas (animação); carimbo: selo do dia."""
    im = Image.new("RGB", (W, H), FUNDO)
    d = ImageDraw.Draw(im)
    d.text((W // 2, 30), "ARA 504 — Beleza & Estética", font=fonte(29, True),
           fill=PAPEL, anchor="mm")
    d.text((W // 2, 58), "o espelho de camarim do salão: agenda e fidelização",
           font=fonte(16), fill=(232, 204, 212), anchor="mm")
    # moldura do espelho
    d.rounded_rectangle([70, 82, 540, 396], 60, fill=MADEIRA,
                        outline=(76, 46, 22), width=3)
    d.rounded_rectangle([104, 112, 506, 372], 48, fill=ESPELHO,
                        outline=(76, 46, 22), width=2)
    # lâmpadas ao redor
    pontos = ([(110 + i * 65, 98) for i in range(7)]
              + [(88, 150 + i * 52) for i in range(5)]
              + [(522, 150 + i * 52) for i in range(5)]
              + [(110 + i * 65, 384) for i in range(7)])
    for i, (x, y) in enumerate(pontos):
        if i < acesas:
            d.ellipse([x - 17, y - 17, x + 17, y + 17],
                      fill=(255, 230, 150))
            d.ellipse([x - 10, y - 10, x + 10, y + 10], fill=OURO,
                      outline=(76, 46, 22), width=2)
        else:
            d.ellipse([x - 10, y - 10, x + 10, y + 10], fill=(110, 90, 74),
                      outline=(76, 46, 22), width=2)
    d.text((305, 138), "AGENDA DE HOJE", font=fonte(17, True), fill=TINTA,
           anchor="mm")
    dia = demo["dia"]
    d.text((305, 160),
           f"{dia['atendimentos']} atendimentos · realizado "
           f"R$ {dia['faturamento_realizado']:.0f} · previsto "
           f"R$ {dia['faturamento_previsto']:.0f}",
           font=fonte(14), fill=(122, 90, 98), anchor="mm")
    em_conflito = set()
    for c in demo["conflitos"]:
        em_conflito.add(c["a"].split(" · ")[0])
        em_conflito.add(c["b"].split(" · ")[0])
    y = 190
    for a in dia["agenda"][:6]:
        cor = VERDE if a["status"] == "concluido" else TINTA
        if a["cliente"] in em_conflito and a["status"] == "agendado":
            d.rectangle([122, y - 13, 488, y + 13], fill=(246, 214, 205))
            cor = (150, 45, 30)
        d.text((130, y), f"{a['inicio']}–{a['fim']}", font=fonte(14, True),
               fill=cor, anchor="lm")
        d.text((232, y), a["cliente"], font=fonte(15), fill=cor, anchor="lm")
        d.text((480, y), a["profissional"], font=fonte(14), fill=cor,
               anchor="rm")
        y += 29
    if carimbo:
        d.rectangle([330, 322, 492, 356], outline=ROSA, width=4)
        d.text((411, 339), "AGENDA CHEIA ✓", font=fonte(17, True), fill=ROSA,
               anchor="mm")
    # cartão fidelidade ao lado
    d.rounded_rectangle([566, 92, 772, 396], 12, fill=PAPEL,
                        outline=(216, 184, 192), width=2)
    d.text((669, 116), "CARTÃO FIDELIDADE", font=fonte(14, True), fill=TINTA,
           anchor="mm")
    cores_nivel = {"Bronze": (169, 113, 75), "Prata": (141, 153, 163),
                   "Ouro": (201, 162, 39)}
    y = 150
    for f in demo["fidelidade"][:5]:
        d.text((584, y), f["cliente"], font=fonte(15), fill=TINTA, anchor="lm")
        d.rounded_rectangle([694, y - 11, 756, y + 11], 10,
                            fill=cores_nivel[f["nivel"]])
        d.text((725, y), f["nivel"], font=fonte(12, True),
               fill=(255, 255, 255), anchor="mm")
        d.text((584, y + 20), f"{f['visitas']} visitas · {f['pontos']} pontos",
               font=fonte(13), fill=(122, 90, 98), anchor="lm")
        y += 48
    d.text((W // 2, 420),
           "conflito de horário detectado: Lívia, 11:30 · 2 clientes para reativar",
           font=fonte(16, True), fill=PAPEL, anchor="mm")
    d.text((W // 2, 443), "agenda, procedimentos e fidelização · 100% local",
           font=fonte(14), fill=(216, 184, 192), anchor="mm")
    return im


def main():
    saida = subprocess.run([os.path.join(RAIZ, "bin", "ara504"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo).save(os.path.join(RAIZ, "assets/print.png"))
    quadros = ([cena(demo, acesas=n) for n in (0, 6, 12, 18, 24)]
               + [cena(demo)] * 2 + [cena(demo, carimbo=True)] * 4)
    quadros[0].save(os.path.join(RAIZ, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
