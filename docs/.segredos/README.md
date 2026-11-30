# Segredos

Você achou. Se o **nome** do pet lembra uma IA conhecida, ele ganha um detalhe discreto no visual,
sempre do tamanho de um pixel do mascote, sem copiar logo: só a cor e o gesto de cada marca.
Troque o nome em **Personalizar** (a prévia mostra o efeito enquanto você digita).

![Todos os segredos](img/todos.png)

Vale maiúscula/minúscula, acento, espaço e hífen. Vale também o nome dentro de uma frase
("meu Grok", "IBM Bob", "Gemini 2"), mas não nomes parecidos ("Bobby", "Groko") nem o nome padrão ("ClaudePet").

| Nome | Também vale | O que ganha |
|---|---|---|
| **Bob** | `IBM Bob` | Crachá azul com código (`</>`) no corpo e, quando está trabalhando, **capacete de obra azul** em vez do amarelo. É uma referência ao mascote do IBM Bob, um robozinho com capacete azul e código no peito. Também fala "Pronto para construir alguma coisa?" na saudação do chat. |
| **Codex** | | Crachá escuro com o prompt de terminal (`>_`). |
| **Grok** | | Crachá preto: um círculo cortado por uma barra, como o símbolo do Grok. |
| **Gemini** | | Crachá com a estrelinha de quatro pontas em azul e roxo. |
| **ChatGPT** | `GPT`, `Chat GPT`, `OpenAI` | Crachá verde com o nó hexagonal. |
| **Claude** | | Crachá escuro com a estrela de raios em laranja. |
| **Cursor** | | Crachá escuro com o cubo. |
| **Perplexity** | | Crachá azul-petróleo com o asterisco. |
| **DeepSeek** | `Deep-Seek` | Crachá azul com a baleia. |
| **Copilot** | | Em vez de crachá, **óculos de proteção** (a "máscara" do Copilot) sobre os olhos. |

O crachá fica no canto de baixo do corpo, do lado oposto ao da planta baixa, e acompanha o pet nas animações
(dormir, ser arrastado, sentar na cadeira...).

## Como cada um fica

### Bob
![Bob](img/bob.png)

### Codex
![Codex](img/codex.png)

### Grok
![Grok](img/grok.png)

### Gemini
![Gemini](img/gemini.png)

### ChatGPT
![ChatGPT](img/chatgpt.png)

### Claude
![Claude](img/claude.png)

### Cursor
![Cursor](img/cursor.png)

### Perplexity
![Perplexity](img/perplexity.png)

### DeepSeek
![DeepSeek](img/deepseek.png)

### Copilot
![Copilot](img/copilot.png)

---

## Cooking

Este não depende do nome. Às vezes, quando o pet começa a trabalhar (esperando o Claude, no chat ou num terminal),
ele não pega o capacete e a planta: aparece um balão **"Cooking…"**, ele troca o capacete por um **chapéu de cozinheiro**
e anda de um lado para o outro com uma **frigideira pegando fogo**. A chance é de 15% a cada vez que ele começa a
trabalhar e é sorteada de novo a cada 45–90 s de trabalho, então ele pode mudar de ideia no meio. Por cima de um chapéu
escolhido, o chapéu de cozinheiro se equilibra como o capacete (inclinado em chapéus duros).

![Cooking](img/cooking.png)

---

Para desligar tudo isso (inclusive o cooking): `easter_eggs = false` no `config.toml`.
Os nomes e desenhos ficam em [`src/easter.rs`](../../src/easter.rs); para adicionar um novo, inclua o apelido em `ALIASES`
e o crachá (pixel art de até 5 linhas) em `Egg::badge`.

As imagens desta pasta são geradas pelo próprio código:
`CLAUDEPET_DOCS=/tmp/img cargo test gerar_imagens_da_documentacao -- --ignored`.
