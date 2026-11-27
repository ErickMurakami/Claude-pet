# Gera as sprites do caranguejinho com o gpt-image via Codex (usa o login do ChatGPT,
# sem API key) e importa para assets/. Uso:  powershell -File tools\gerar_sprites.ps1

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# 1) Codex: PATH ou o binário que vem com a extensão do VS Code
$codex = (Get-Command codex -ErrorAction SilentlyContinue).Source
if (-not $codex) {
    $codex = Get-ChildItem "$env:USERPROFILE\.vscode\extensions\openai.chatgpt-*\bin\windows-x86_64\codex.exe" -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1 -ExpandProperty FullName
}
if (-not $codex) { throw "Codex não encontrado (instale a extensão do Codex ou 'npm i -g @openai/codex')." }

# 2) Referência atualizada (sprite desenhado em código, fundo magenta, 8x)
cargo run -q --bin export_sprite -- tools\_ref.png
python -c "from PIL import Image; im=Image.open('tools/_ref.png').convert('RGBA'); bg=Image.new('RGBA',im.size,(255,0,255,255)); bg.alpha_composite(im); bg.resize((im.width*8,im.height*8),Image.NEAREST).save('tools/referencia_chatgpt.png')"
Remove-Item tools\_ref.png

# 3) Geração (gpt-image) — o prompt está em tools\codex_prompt.txt
Get-Content tools\codex_prompt.txt -Raw | & $codex exec -C $root -s workspace-write --skip-git-repo-check `
    -i tools\referencia_chatgpt.png -o tools\codex_last_message.txt - | Out-File tools\codex_run.log
if (-not (Test-Path tools\codex_sheet.png)) { throw "O Codex não gravou tools\codex_sheet.png (veja tools\codex_run.log)." }

# 4) Importa: remove o magenta, recorta, alinha, aplica a paleta e grava assets\pet.png + pet.json
python tools\import_sprites.py tools\codex_sheet.png
Write-Host "Pronto. Prévia em assets\preview_x6.png"
