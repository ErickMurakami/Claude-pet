//! Desenho em software compartilhado entre as plataformas: sprite e formato do balão.
//! Cada plataforma só implementa `Surface` (um buffer BGRA pré-multiplicado) e desenha o texto.

use crate::hats::{self, Hat};
use crate::sprites::Sheet;

/// Enfeites desenhados por cima do sprite.
#[derive(Debug, Clone, Copy, Default)]
pub struct Look {
    pub hat: Hat,
}

/// Imagem RGBA comum (prévia na janela de personalização e testes).
pub struct Raster {
    pub w: i32,
    pub h: i32,
    pub rgba: Vec<u8>,
}

impl Raster {
    pub fn new(w: i32, h: i32) -> Self {
        Self { w, h, rgba: vec![0; (w * h * 4) as usize] }
    }
}

impl Surface for Raster {
    fn size(&self) -> (i32, i32) {
        (self.w, self.h)
    }

    fn put(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h && rgba[3] != 0 {
            let i = ((y * self.w + x) * 4) as usize;
            self.rgba[i..i + 4].copy_from_slice(&rgba);
        }
    }
}

pub trait Surface {
    fn size(&self) -> (i32, i32);
    /// Pinta um pixel RGBA (não pré-multiplicado) por cima do buffer.
    fn put(&mut self, x: i32, y: i32, rgba: [u8; 4]);

    fn fill_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 4]) {
        let (w, h) = self.size();
        for y in y0.max(0)..y1.min(h) {
            for x in x0.max(0)..x1.min(w) {
                self.put(x, y, c);
            }
        }
    }
}

/// Retângulo do sprite dentro da janela (px).
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct SpriteRect {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
}

/// Desenha o frame ancorado embaixo e centralizado. `k`: px de tela por px do quadro.
pub fn draw_sprite<S: Surface>(
    s: &mut S,
    sheet: &Sheet,
    frame: (u32, u32),
    flip: bool,
    k: f32,
    look: &Look,
) -> SpriteRect {
    let (win_w, win_h) = s.size();
    let (fw, fh) = (sheet.fw as i32, sheet.fh as i32);
    let sprite_w = (fw as f32 * k).round() as i32;
    let sprite_h = (fh as f32 * k).round() as i32;
    let sx0 = win_w / 2 - sprite_w / 2;
    let sy0 = win_h - sprite_h;
    let edge = |i: i32| (i as f32 * k).round() as i32;
    for y in 0..fh {
        for x in 0..fw {
            let srcx = if flip { fw - 1 - x } else { x };
            let p = sheet.img.get_pixel(frame.0 + srcx as u32, frame.1 + y as u32).0;
            if p[3] == 0 {
                continue;
            }
            s.fill_rect(sx0 + edge(x), sy0 + edge(y), sx0 + edge(x + 1), sy0 + edge(y + 1), p);
        }
    }
    if look.hat != Hat::None {
        draw_hat(s, sheet, frame, flip, k, look.hat, (sx0, sy0));
    }
    SpriteRect { x0: sx0, y0: sy0, w: sprite_w, h: sprite_h }
}

/// Chapéu sentado no topo da cabeça do quadro atual. Cada pixel da arte vale `fw/32` px do quadro
/// (2 px num quadro de 64), o mesmo "tamanho de pixel" do mascote.
fn draw_hat<S: Surface>(s: &mut S, sheet: &Sheet, frame: (u32, u32), flip: bool, k: f32, hat: Hat, origin: (i32, i32)) {
    let Some((cx, top)) = sheet.head_anchor(frame) else { return };
    let art = hat.art();
    let unit = (sheet.fw as f32 / 32.0).max(1.0);
    let width = art.iter().map(|r| r.chars().count()).max().unwrap_or(0) as f32;
    let cx = if flip { sheet.fw as i32 - 1 - cx } else { cx } as f32;
    // base da arte um pouco para dentro da cabeça (o chapéu "abraça" o topo)
    let base = top as f32 + unit;
    let left = cx - width * unit / 2.0;
    let y0 = base - art.len() as f32 * unit;
    let to_px = |v: f32| (v * k).round() as i32;
    for (ry, row) in art.iter().enumerate() {
        for (rx, ch) in row.chars().enumerate() {
            let Some(c) = hats::color(ch) else { continue };
            let (fx0, fy0) = (left + rx as f32 * unit, y0 + ry as f32 * unit);
            s.fill_rect(
                origin.0 + to_px(fx0),
                origin.1 + to_px(fy0),
                origin.0 + to_px(fx0 + unit),
                origin.1 + to_px(fy0 + unit),
                c,
            );
        }
    }
}

/// Onde o balão ficou (caixa e origem do texto), para a plataforma escrever o texto.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct BubbleLayout {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    /// Fim do rabinho (ponta).
    pub y1: i32,
    pub text_x: i32,
    pub text_y: i32,
}

/// Largura máxima do texto do balão (px), já descontando margens e a lampadinha.
pub fn bubble_max_text_w(win_w: i32, tip: bool, dpi: f32) -> i32 {
    let s = |v: f32| (v * dpi).round() as i32;
    win_w - s(28.0) - if tip { s(14.0) } else { 0 }
}

/// Balão com borda, rabinho apontando para baixo em (`cx`, `bottom`). `text` = tamanho do texto já medido.
pub fn draw_bubble_shape<S: Surface>(
    sf: &mut S,
    tip: bool,
    cx: i32,
    bottom: i32,
    text: (i32, i32),
    dpi: f32,
) -> BubbleLayout {
    let (win_w, _) = sf.size();
    let s = |v: f32| (v * dpi).round() as i32;
    let icon_w = if tip { s(14.0) } else { 0 };
    let (pad_x, pad_y, tail, border) = (s(10.0), s(6.0), s(8.0), s(2.0).max(2));
    let bw = text.0 + icon_w + pad_x * 2;
    let bh = text.1 + pad_y * 2;
    let x0 = (cx - bw / 2).clamp(1, (win_w - bw - 1).max(1));
    let y1 = bottom - tail;
    let y0 = (y1 - bh).max(1);
    let r = s(8.0);

    const FILL: [u8; 4] = [0xFF, 0xF8, 0xF0, 255];
    const EDGE: [u8; 4] = [0x8A, 0x3F, 0x2A, 255];

    let inside = |x: i32, y: i32, x0: i32, y0: i32, x1: i32, y1: i32, r: i32| -> bool {
        if x < x0 || x >= x1 || y < y0 || y >= y1 {
            return false;
        }
        let cx = if x < x0 + r { x0 + r } else if x >= x1 - r { x1 - r - 1 } else { x };
        let cy = if y < y0 + r { y0 + r } else if y >= y1 - r { y1 - r - 1 } else { y };
        let (dx, dy) = (x - cx, y - cy);
        dx * dx + dy * dy <= r * r
    };
    let x1 = x0 + bw;
    for y in y0..y1 {
        for x in x0..x1 {
            if inside(x, y, x0 + border, y0 + border, x1 - border, y1 - border, (r - border).max(1)) {
                sf.put(x, y, FILL);
            } else if inside(x, y, x0, y0, x1, y1, r) {
                sf.put(x, y, EDGE);
            }
        }
    }
    // rabinho
    let tcx = cx.clamp(x0 + r + tail, x1 - r - tail);
    for k in 0..tail + border {
        let half = (tail + border - k) * 3 / 4;
        for x in tcx - half..=tcx + half {
            let edge = x <= tcx - half + border - 1 || x >= tcx + half - border + 1 || k >= tail - 1;
            let y = y1 - border + k;
            if k < border {
                if !edge {
                    sf.put(x, y, FILL);
                }
            } else {
                sf.put(x, y, if edge { EDGE } else { FILL });
            }
        }
    }

    // lampadinha de "dica" em pixel art
    if tip {
        let u = (dpi * 1.5).round().max(1.0) as i32;
        let ix = x0 + pad_x;
        let iy = y0 + (bh - 9 * u) / 2;
        const BULB: [&str; 9] = [
            ".YYY.", "YYYYY", "YYWYY", "YYYYY", ".YYY.", "..Y..", ".GGG.", ".GGG.", "..G..",
        ];
        for (ry, row) in BULB.iter().enumerate() {
            for (rx, ch) in row.chars().enumerate() {
                let c = match ch {
                    'Y' => [0xF5, 0xC2, 0x2B, 255],
                    'W' => [0xFF, 0xFF, 0xFF, 255],
                    'G' => [0x6B, 0x6B, 0x6B, 255],
                    _ => continue,
                };
                let (px, py) = (ix + rx as i32 * u, iy + ry as i32 * u);
                sf.fill_rect(px, py, px + u, py + u, c);
            }
        }
    }

    BubbleLayout { x0, y0, x1, y1: bottom, text_x: x0 + pad_x + icon_w, text_y: y0 + pad_y }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gera uma folha com todos os chapéus em cada animação para conferir no olho:
    /// `CLAUDEPET_DUMP=/tmp/chapeus.png cargo test --release gerar_previa -- --ignored`
    #[test]
    #[ignore]
    fn gerar_previa_dos_chapeus() {
        let Some(out) = std::env::var_os("CLAUDEPET_DUMP") else { return };
        let sheet = Sheet::load();
        const K: f32 = 2.0;
        let (cw, ch) = ((sheet.fw as f32 * K) as i32 + 8, (sheet.fh as f32 * K) as i32 + 30);
        let anims = ["idle", "walk", "wave", "held", "dizzy", "sleep"];
        let mut sheet_img = Raster::new(cw * hats::ALL.len() as i32, ch * anims.len() as i32);
        for (row, anim) in anims.iter().enumerate() {
            for (col, hat) in hats::ALL.iter().enumerate() {
                let mut cell = Raster::new(cw, ch);
                let frame = sheet.frame_origin(anim, 0.3);
                draw_sprite(&mut cell, &sheet, frame, col % 2 == 1, K, &Look { hat: *hat });
                for y in 0..ch {
                    for x in 0..cw {
                        let i = ((y * cw + x) * 4) as usize;
                        let p = [cell.rgba[i], cell.rgba[i + 1], cell.rgba[i + 2], cell.rgba[i + 3]];
                        sheet_img.put(col as i32 * cw + x, row as i32 * ch + y, p);
                    }
                }
            }
        }
        image::RgbaImage::from_raw(sheet_img.w as u32, sheet_img.h as u32, sheet_img.rgba).unwrap().save(out).unwrap();
    }
}
