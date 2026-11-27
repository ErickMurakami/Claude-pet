# ClaudePet

O caranguejinho do Claude andando em cima da barra de tarefas do Windows. De vez em quando ele mostra
**"Clique em mim para uma dica!"**. Clicando nele, abre um chat onde você pergunta algo sobre a tela.

As respostas vêm da **sua conta Claude (assinatura)** através do Claude Code CLI (`claude -p`), que já está
logado na máquina. Não usa API key: o app remove `ANTHROPIC_API_KEY` e `ANTHROPIC_AUTH_TOKEN` do processo
filho. O uso conta no limite normal da sua assinatura.

> Uso pessoal. O personagem é fan art do mascote do Claude Code.

## Interações
| Ação | O que acontece |
|---|---|
| Clique no pet ou no balão | Abre o chat (já com o print da tela, que você pode desmarcar) |
| Arrastar | Ele fica pendurado, com as perninhas balançando, e cai de volta na barra quando você solta |
| Chacoalhar (arrastar de um lado para o outro rápido) | Fica **zonzo**: olhos em espiral e estrelinhas girando |
| Botão direito | Menu: Abrir chat · Dormir/Acordar · Fechar ClaudePet |
| Clique enquanto dorme | Ele acorda |
| Ícone na bandeja | Abrir chat · Pausar · Abrir config · Recarregar config · Sair |

A janela do pet é uma janela nativa com transparência por pixel: só o mascote aparece, sem nenhum
retângulo, e o mouse atravessa tudo em volta dele. O pet e o chat não aparecem nos prints.

## Baixar e usar (sem compilar)
1. Baixe o `ClaudePet.exe` em [Releases](../../releases/latest).
2. Tenha o [Claude Code](https://claude.com/claude-code) instalado e logado com sua conta Claude.
3. Abra o `ClaudePet.exe`. O caranguejinho aparece em cima da barra de tarefas; para sair, use o
   botão direito nele → **Fechar ClaudePet**.

As sprites já vêm embutidas no `.exe`. Para trocar, coloque `assets/pet.png` e `assets/pet.json` ao lado dele.

## Requisitos (para compilar)
- Windows 10 2004+ / 11
- Rust (o projeto fixa a toolchain `1.100.0-x86_64-pc-windows-gnullvm` em `rust-toolchain.toml`)
- Claude Code instalado e logado com a conta claude.ai (`claude auth status` deve mostrar `"authMethod": "claude.ai"`)

## Rodar
```powershell
cargo run --release
```

## Configuração (`%APPDATA%\ClaudePet\config.toml`)
```toml
model = "haiku"            # haiku | sonnet | opus
tip_interval_min = [3, 8]  # minutos entre os balões de dica
walk_speed = 40            # px/s
scale = 3                  # tamanho na tela (32 px lógicos * scale)
capture_default = true     # chat abre com "Enviar print da tela" marcado
# claude_path = "C:\\...\\claude.exe"
```

## Sprites (gpt-image via Codex)
`assets/pet.png` foi gerado pelo gpt-image através do Codex, usando o login do ChatGPT (sem API key).
Para gerar de novo:
```powershell
powershell -File tools\gerar_sprites.ps1
```
O script faz quatro coisas:
1. Exporta a referência (o sprite desenhado em código).
2. Pede a sprite sheet ao Codex com [tools/codex_prompt.txt](tools/codex_prompt.txt).
3. Roda [tools/import_sprites.py](tools/import_sprites.py), que remove o fundo magenta, recorta a grade 6×8, alinha os pés e o centro dos quadros, aplica a paleta do mascote e grava `assets/pet.png` e `assets/pet.json`.
4. Gera `assets/preview_x6.png` para conferência.

Animações (uma por linha): `walk`, `idle`, `talk`, `think`, `wave`, `held`, `dizzy`, `sleep`.
Sem `assets/pet.png`, o app usa o caranguejinho desenhado em código.

## Depuração
- `cargo run -- --selftest "pergunta"`: tira um print, chama o claude.exe e mostra a resposta, sem interface.
- `cargo run -- --export-sprite arquivo.png`: exporta o sprite desenhado em código.
- `CLAUDEPET_SHOW_IN_CAPTURE=1`: deixa o pet aparecer em prints.
