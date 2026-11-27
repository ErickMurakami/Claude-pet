"""Importa uma sprite sheet gerada no ChatGPT (gpt-image) para o formato do ClaudePet.

Uso:
    python tools/import_sprites.py caminho/da/imagem.png [--cols 6] [--rows 5]

Entrada esperada: grade de 6 colunas x 8 linhas, fundo magenta (#FF00FF) ou transparente,
personagem virado para a direita. O script:
  1. remove o fundo magenta (com tolerância para bordas suavizadas);
  2. corta cada célula e acha o personagem dentro dela;
  3. reduz tudo na MESMA escala (calibrada pelo 1º quadro "parado") para frames de 32x32;
  4. alinha os pés na linha 29 e o centro do corpo em x=16 (sem tremer entre quadros);
  5. grava assets/pet.png, assets/pet.json e assets/preview_x6.png (para conferência).
"""

import argparse
import json
from pathlib import Path

from PIL import Image

FRAME = 64             # tamanho do quadro gerado (o app escala para o tamanho configurado)
BASELINE = FRAME - FRAME // 16 - 1   # última linha dos pés (o app deixa FRAME/16 de folga)
TARGET_W = FRAME * 3 // 4            # largura do personagem parado (garra a garra)
PALETTE = 12           # cores da paleta única (pixel art limpa)
ANIMS = [              # (nome, quadros, fps) — na ordem das linhas (igual a sprites::ANIM_ORDER)
    ("walk", 6, 10.0),
    ("idle", 4, 2.0),
    ("talk", 4, 6.0),
    ("think", 4, 2.5),
    ("wave", 4, 6.0),
    ("held", 4, 8.0),
    ("dizzy", 6, 8.0),
    ("sleep", 4, 1.2),
]

ROOT = Path(__file__).resolve().parent.parent


def key_out_background(im: Image.Image) -> Image.Image:
    im = im.convert("RGBA")
    px = im.load()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            # magenta e tons rosados de borda (r e b altos, g baixo)
            dist = ((255 - r) ** 2 + g ** 2 + (255 - b) ** 2) ** 0.5
            if a < 128 or dist < 140 or (r > 180 and b > 180 and g < 110):
                px[x, y] = (0, 0, 0, 0)
    return im


def bbox_alpha(im: Image.Image):
    return im.getchannel("A").point(lambda v: 255 if v > 0 else 0).getbbox()


def body_center_x(im: Image.Image) -> float:
    """Centro horizontal estável: centro de massa dos pixels opacos dos 60% inferiores
    (ignora bolinhas de "pensando" e garras levantadas no topo)."""
    w, h = im.size
    a = im.getchannel("A").load()
    xs = [x + 0.5 for y in range(int(h * 0.4), h) for x in range(w) if a[x, y] > 0]
    return sum(xs) / len(xs) if xs else w / 2


# Paleta fixa do mascote: cada pixel opaco vira a cor mais próxima (tira ruído do gerador
# sem perder cores raras como o preto dos olhos, o branco dos "Z" e o amarelo das estrelas).
FIXED_PALETTE = [
    (0xD9, 0x77, 0x57),  # corpo
    (0xB8, 0x5F, 0x44),  # pernas/sombra
    (0x1A, 0x1A, 0x1A),  # olhos
    (0xF4, 0xF4, 0xF4),  # branco (brilho, Z, bolinhas)
    (0xFF, 0xD5, 0x4A),  # estrelas
    (0x55, 0x55, 0x55),  # contorno cinza
]


def quantize(sheet: Image.Image, colors: int = 0) -> Image.Image:
    px = sheet.load()
    w, h = sheet.size
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if not a:
                continue
            best = min(FIXED_PALETTE, key=lambda c: (c[0] - r) ** 2 * 2 + (c[1] - g) ** 2 * 4 + (c[2] - b) ** 2 * 3)
            px[x, y] = (*best, 255)
    # remove pixels soltos (sem vizinhos opacos) — sujeira de borda do gerador
    alpha = sheet.getchannel("A").load()
    for y in range(h):
        for x in range(w):
            if not alpha[x, y]:
                continue
            n = sum(1 for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
                    if 0 <= x + dx < w and 0 <= y + dy < h and alpha[x + dx, y + dy])
            if n == 0:
                px[x, y] = (0, 0, 0, 0)
    return sheet


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("imagem")
    ap.add_argument("--cols", type=int, default=6)
    ap.add_argument("--rows", type=int, default=8)
    ap.add_argument("--out", default=str(ROOT / "assets"), help="pasta de saída (padrão: assets/)")
    args = ap.parse_args()
    out = Path(args.out)

    src = key_out_background(Image.open(args.imagem))
    cw, ch = src.width / args.cols, src.height / args.rows

    # recorta personagens de cada célula
    cells = {}
    for row, (name, frames, _) in enumerate(ANIMS[: args.rows]):
        for col in range(min(frames, args.cols)):
            box = (round(col * cw), round(row * ch), round((col + 1) * cw), round((row + 1) * ch))
            cell = src.crop(box)
            bb = bbox_alpha(cell)
            if bb is None:
                print(f"aviso: célula vazia em {name}[{col}]")
                continue
            cells[(row, col)] = cell.crop(bb)

    ref = cells.get((1, 0)) or next(iter(cells.values()))
    scale = TARGET_W / ref.width
    print(f"escala: {scale:.4f} (personagem parado tem {ref.width}px de largura na imagem)")

    cols = max(f for _, f, _ in ANIMS)
    sheet = Image.new("RGBA", (cols * FRAME, len(ANIMS) * FRAME), (0, 0, 0, 0))
    for (row, col), sprite in cells.items():
        w = max(1, round(sprite.width * scale))
        h = max(1, round(sprite.height * scale))
        # NEAREST = amostra o centro de cada "pixelzão" da arte (sem misturar cores)
        small = sprite.resize((w, h), Image.NEAREST)
        # alpha binário = pixel art nítida
        a = small.getchannel("A").point(lambda v: 255 if v >= 128 else 0)
        small.putalpha(a)
        bb = bbox_alpha(small)
        if bb is None:
            continue
        small = small.crop(bb)
        cx = body_center_x(small)
        x = round(FRAME / 2 - cx)
        y = BASELINE + 1 - small.height
        if small.width > FRAME or y < 0:
            print(f"aviso: {ANIMS[row][0]}[{col}] não cabe no quadro {FRAME}x{FRAME} ({small.size}); será cortado")
        frame = Image.new("RGBA", (FRAME, FRAME), (0, 0, 0, 0))
        frame.paste(small, (x, y), small)  # paste corta o que sair do quadro
        sheet.alpha_composite(frame, (col * FRAME, row * FRAME))

    sheet = quantize(sheet, PALETTE)
    out.mkdir(parents=True, exist_ok=True)
    sheet.save(out / "pet.png")
    meta = {
        "frame_w": FRAME,
        "frame_h": FRAME,
        "animations": {n: {"row": i, "frames": f, "fps": fps} for i, (n, f, fps) in enumerate(ANIMS)},
    }
    (out / "pet.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")

    prev = Image.new("RGBA", sheet.size, (40, 44, 52, 255))
    prev.alpha_composite(sheet)
    # linha guia da base dos pés
    for r in range(len(ANIMS)):
        for x in range(sheet.width):
            if prev.getpixel((x, r * FRAME + BASELINE + 1))[3] == 255 and sheet.getpixel((x, r * FRAME + BASELINE + 1))[3] == 0:
                prev.putpixel((x, r * FRAME + BASELINE + 1), (70, 80, 95, 255))
    prev.resize((prev.width * 6, prev.height * 6), Image.NEAREST).save(out / "preview_x6.png")
    print(f"ok: {out / 'pet.png'} + pet.json + preview_x6.png ({len(cells)} quadros)")


if __name__ == "__main__":
    main()
