//! Easter eggs de nomes: se o nome do pet lembra uma IA conhecida, ele ganha um detalhe discreto.
//!
//! Princípios de desenho: um detalhe só por nome, no tamanho de pixel do próprio mascote, como um
//! crachá no peito (ou óculos, no caso do Copilot). Nada de copiar logo: só a cor e o gesto de cada
//! marca, para parecer um acessório e não um adesivo. Referências: o mascote do IBM Bob é um robozinho
//! com capacete de obra azul e código no peito; o Grok usa um círculo preto cortado por uma barra;
//! as demais seguem a cor de marca mais reconhecível.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Egg {
    Bob,
    Codex,
    Grok,
    Gemini,
    ChatGpt,
    Copilot,
    Claude,
    Cursor,
    Perplexity,
    DeepSeek,
}

/// (apelidos como palavras já normalizadas, easter egg)
const ALIASES: &[(&[&str], Egg)] = &[
    (&["bob", "ibmbob"], Egg::Bob),
    (&["codex"], Egg::Codex),
    (&["grok"], Egg::Grok),
    (&["gemini"], Egg::Gemini),
    (&["chatgpt", "gpt", "gpt4", "gpt5", "openai"], Egg::ChatGpt),
    (&["copilot"], Egg::Copilot),
    (&["claude"], Egg::Claude),
    (&["cursor"], Egg::Cursor),
    (&["perplexity"], Egg::Perplexity),
    (&["deepseek"], Egg::DeepSeek),
];

/// Minúsculas e sem acentos; só letras e números.
fn normalize_word(w: &str) -> String {
    w.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Procura um easter egg no nome: "Bob", "IBM Bob", "meu grok", "Gemini 2" funcionam; "Bobby" e "ClaudePet" não.
pub fn detect(name: &str) -> Option<Egg> {
    let words: Vec<String> = name.split(|c: char| !c.is_alphanumeric()).map(normalize_word).filter(|w| !w.is_empty()).collect();
    // "chat gpt" / "ibm bob" escritos separados
    let joined = words.join("");
    ALIASES
        .iter()
        .find(|(aliases, _)| aliases.iter().any(|a| words.iter().any(|w| w == a) || joined == *a))
        .map(|(_, egg)| *egg)
}

impl Egg {
    /// Crachá no peito (null = nenhum). Cada caractere é um pixel da arte; ver `color`.
    pub fn badge(self) -> Option<&'static [&'static str]> {
        Some(match self {
            // código no peito, em azul IBM
            Egg::Bob => &[".IIIII.", "IIWIWII", "IWIWIWI", "IIWIWII", ".IIIII."],
            // prompt de terminal
            Egg::Codex => &[".kkkkk.", "kWkkkkk", "kkWkkkk", "kWkWWWk", ".kkkkk."],
            // círculo preto cortado por uma barra
            Egg::Grok => &[".kkk.", "kkkWk", "kkWkk", "kWkkk", ".kkk."],
            // estrelinha de quatro pontas azul-roxa
            Egg::Gemini => &[".DDDDD.", "DDDBDDD", "DBBPBBD", "DDDPDDD", ".DDDDD."],
            // nó hexagonal verde
            Egg::ChatGpt => &[".eeeee.", "eeWWWee", "eWeeeWe", "eeWWWee", ".eeeee."],
            Egg::Copilot => return None, // usa óculos
            // estrela de raios, em laranja sobre fundo escuro
            Egg::Claude => &[".DDDDD.", "DADADAD", "DDAAADD", "DADADAD", ".DDDDD."],
            Egg::Cursor => &[".DDDDD.", "DDWWWDD", "DWWgWWD", "DDWWWDD", ".DDDDD."],
            Egg::Perplexity => &[".qqqqq.", "qqWqWqq", "qqqWqqq", "qqWqWqq", ".qqqqq."],
            Egg::DeepSeek => &[".ddddd.", "ddddWdd", "dWWWWWd", "ddWWWdd", ".ddddd."],
        })
    }

    pub fn goggles(self) -> bool {
        self == Egg::Copilot
    }

    /// O IBM Bob usa capacete azul.
    pub fn blue_hard_hat(self) -> bool {
        self == Egg::Bob
    }

    pub fn greeting(self) -> Option<&'static str> {
        match self {
            Egg::Bob => Some("Pronto para construir alguma coisa?"),
            _ => None,
        }
    }
}

/// Capacete de obra azul do Bob (mesma forma do amarelo).
pub const HARD_HAT_BLUE: &[&str] = &[
    ".....II.....",
    "...IIIIII...",
    "..IIiIIIII..",
    ".IIiIIIIIII.",
    ".IIIIIIIIII.",
    "bbbbbbbbbbbb",
];

/// Cores extras (as comuns vêm de `hats::color`).
pub fn color(ch: char) -> Option<[u8; 4]> {
    Some(match ch {
        'I' => [0x0F, 0x62, 0xFE, 255], // azul IBM
        'i' => [0x45, 0x89, 0xFF, 255], // azul IBM claro
        'k' => [0x14, 0x15, 0x18, 255], // preto
        'e' => [0x10, 0xA3, 0x7F, 255], // verde
        'q' => [0x20, 0x80, 0x8D, 255], // azul-petróleo
        'd' => [0x4D, 0x6B, 0xFE, 255], // azul
        _ => return crate::hats::color(ch),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Egg; 10] = [
        Egg::Bob,
        Egg::Codex,
        Egg::Grok,
        Egg::Gemini,
        Egg::ChatGpt,
        Egg::Copilot,
        Egg::Claude,
        Egg::Cursor,
        Egg::Perplexity,
        Egg::DeepSeek,
    ];

    #[test]
    fn reconhece_os_nomes() {
        assert_eq!(detect("Bob"), Some(Egg::Bob));
        assert_eq!(detect("  bob "), Some(Egg::Bob));
        assert_eq!(detect("IBM Bob"), Some(Egg::Bob));
        assert_eq!(detect("GROK"), Some(Egg::Grok));
        assert_eq!(detect("meu codex"), Some(Egg::Codex));
        assert_eq!(detect("Gemini 2"), Some(Egg::Gemini));
        assert_eq!(detect("Chat GPT"), Some(Egg::ChatGpt));
        assert_eq!(detect("chatGPT"), Some(Egg::ChatGpt));
        assert_eq!(detect("Copilot"), Some(Egg::Copilot));
        assert_eq!(detect("Deep-Seek"), Some(Egg::DeepSeek));
    }

    #[test]
    fn nao_confunde_nomes_parecidos() {
        assert_eq!(detect("Bobby"), None);
        assert_eq!(detect("Bobo"), None);
        assert_eq!(detect("ClaudePet"), None, "o nome padrão não dispara nada");
        assert_eq!(detect("Groko"), None);
        assert_eq!(detect(""), None);
    }

    #[test]
    fn capacete_azul_tem_a_mesma_forma_do_amarelo() {
        assert_eq!(HARD_HAT_BLUE.len(), crate::hats::HARD_HAT.len());
        for (a, b) in HARD_HAT_BLUE.iter().zip(crate::hats::HARD_HAT) {
            assert_eq!(a.chars().count(), b.chars().count());
            assert!(a.chars().all(|c| c == '.' || color(c).is_some()));
        }
    }

    #[test]
    fn crachas_tem_formato_e_cores_validos() {
        for egg in ALL {
            let Some(badge) = egg.badge() else {
                assert!(egg.goggles());
                continue;
            };
            let w = badge[0].chars().count();
            assert!(badge.iter().all(|r| r.chars().count() == w), "{egg:?}: linhas de larguras diferentes");
            assert!(badge.len() <= 5, "{egg:?}: não cabe no peito");
            for ch in badge.iter().flat_map(|r| r.chars()) {
                assert!(ch == '.' || color(ch).is_some(), "{egg:?}: '{ch}' sem cor");
            }
        }
    }
}
