//! Chapéus do mascote: pixel art desenhada em código por cima do sprite, ancorada na cabeça de cada quadro.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hat {
    #[default]
    None,
    Cartola,
    Bone,
    Festa,
    Coroa,
    Natal,
    Bruxo,
}

pub const ALL: [Hat; 7] = [Hat::None, Hat::Cartola, Hat::Bone, Hat::Festa, Hat::Coroa, Hat::Natal, Hat::Bruxo];

impl Hat {
    pub fn label(self) -> &'static str {
        match self {
            Hat::None => "Nenhum",
            Hat::Cartola => "Cartola",
            Hat::Bone => "Boné",
            Hat::Festa => "Chapéu de festa",
            Hat::Coroa => "Coroa",
            Hat::Natal => "Gorro de Natal",
            Hat::Bruxo => "Chapéu de bruxo",
        }
    }

    /// Pixel art (cada caractere = 1 pixel da arte; ver `color`). Linhas de cima para baixo.
    pub fn art(self) -> &'static [&'static str] {
        match self {
            Hat::None => &[],
            Hat::Cartola => &[
                "...LDDDDDDD...",
                "...LDDDDDDD...",
                "...LDDDDDDD...",
                "...LDDDDDDD...",
                "...RRRRRRRR...",
                "...LDDDDDDD...",
                "..DDDDDDDDDD..",
                ".DDDDDDDDDDDD.",
            ],
            Hat::Bone => &[
                "....BBBBBB.....",
                "..BBBBBBBBBB...",
                ".BBBBLLBBBBBB..",
                ".BBBBBBBBBBBBB.",
                "bbbbbbbbbbbbbbb",
                "..........VVVVV",
            ],
            Hat::Festa => &[
                ".....YY.....",
                ".....YY.....",
                "......P.....",
                ".....PPP....",
                ".....PWP....",
                "....PPPPP...",
                "....PWPWP...",
                "...PPPPPPP..",
                "...WPPPPPW..",
                "..PPPPPPPPP.",
                "..bbbbbbbbb.",
            ],
            Hat::Coroa => &[
                "Y....Y....Y",
                "YY...Y...YY",
                "YYY.YYY.YYY",
                "YYYYYYYYYYY",
                "YYRYYBYYRYY",
                "YYYYYYYYYYY",
                "OOOOOOOOOOO",
            ],
            Hat::Natal => &[
                ".........WW.",
                "......RRRRW.",
                "....RRRRRRR.",
                "...RRRRRRRR.",
                "..RRRRRRRRR.",
                "WWWWWWWWWWWW",
                "WWWWWWWWWWWW",
            ],
            Hat::Bruxo => &[
                "......P.....",
                ".....PP.....",
                ".....PPP....",
                ".....PYP....",
                "....PPPPP...",
                "....PPPPPP..",
                "...PPPYPPP..",
                "...PPPPPPPP.",
                "..PPPPPPPPPP",
                "..BBBBBBBBBB",
                "DDDDDDDDDDDDDD",
            ],
        }
    }
}

/// Paleta da arte (RGBA).
pub fn color(ch: char) -> Option<[u8; 4]> {
    Some(match ch {
        'D' => [0x2B, 0x2B, 0x35, 255], // preto
        'L' => [0x4F, 0x4F, 0x5E, 255], // brilho do preto
        'R' => [0xC4, 0x3B, 0x2E, 255], // vermelho
        'B' => [0x3E, 0x6F, 0xC9, 255], // azul
        'b' => [0x2D, 0x52, 0x9C, 255], // azul escuro
        'V' => [0xE8, 0x5D, 0x3A, 255], // aba do boné
        'Y' => [0xF5, 0xC2, 0x2B, 255], // amarelo
        'O' => [0xC8, 0x8E, 0x14, 255], // dourado escuro
        'P' => [0xB0, 0x5C, 0xD6, 255], // roxo
        'W' => [0xFA, 0xFA, 0xFA, 255], // branco
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toda_arte_usa_so_cores_conhecidas() {
        for h in ALL {
            for row in h.art() {
                for ch in row.chars() {
                    assert!(ch == '.' || color(ch).is_some(), "{h:?}: caractere '{ch}' sem cor");
                }
            }
        }
    }

    #[test]
    fn serializa_em_minusculas() {
        #[derive(Serialize, Deserialize)]
        struct W {
            hat: Hat,
        }
        let s = toml::to_string(&W { hat: Hat::Cartola }).unwrap();
        assert_eq!(s.trim(), "hat = \"cartola\"");
        assert_eq!(toml::from_str::<W>("hat = \"bruxo\"").unwrap().hat, Hat::Bruxo);
    }
}
