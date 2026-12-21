<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="O caranguejo do Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Verifique um port para Rust contra o programa que ele substitui.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="Versão no crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="Versão no npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="Estrelas no GitHub"></a>
<a href="#licença"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="Licença MIT"></a>
</p>

O Rust Anything grava o que um programa faz, reproduz as mesmas entradas contra Rust e mostra onde os dois diferem. Execute-o localmente, com ou sem um agente de programação. Sem conta nem telemetria.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
A CLI gratuita e de código aberto. Grave o original, reproduza-o contra Rust e passe o resultado pelo gate.<br>
<a href="#instalação">Instalar</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Vale a pena passar para Rust? Um intervalo realista de aceleração e o custo em tokens de cada plano, mais 52 skills de migração.<br>
<a href="https://rustanything.ai/pro">Ver o Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
A app para Mac. Avalie um projeto e depois migre uma função, uma CLI ou um servidor HTTP.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Transferir para Mac</a>
</td>
</tr>
</table>

[Instalação](#instalação) · [Vale a pena passar para Rust?](#vale-a-pena-passar-para-rust) · [Experimente](#experimente) · [Resultados](#resultados) · [Linguagens](#linguagens) · [Comandos](#comandos) · [Privacidade](#segurança-e-privacidade) · [Documentação](https://rustanything.ai/) · [Traduções](translations.md)

## Instalação

Com o Cargo instalado, execute estes comandos um de cada vez num projeto em que confie.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` verifica as suas ferramentas. Se só reportar a configuração do agente em falta, pode mesmo assim executar `analyze` e experimentar o exemplo abaixo. `analyze` [ordena os candidatos por dependência em tempo de execução](how-it-works.md#reading-a-recommendation) e assinala riscos sem usar um modelo nem alterar o seu código.

[npm, Homebrew, Scoop, Debian e Nix](install.md) · [Ligue o seu agente de programação](install.md#agents) · [Documentação](https://rustanything.ai/) · [Referência para agentes](https://rustanything.ai/llms.txt)

## Vale a pena passar para Rust?

Antes de migrar qualquer coisa, meça uma execução real. `worth-it` faz o perfil dela e responde a partir do teto: o máximo que a execução inteira poderia acelerar se uma função não levasse tempo nenhum.

```sh
rust-anything worth-it . -- python3 bench.py
```

```text
# Is Rust worth it? Worth a closer look

Porting levenshtein (text.py:1) alone could make the whole run up to 9.34x faster,
at or above the 1.30x target. That is a ceiling: a real port lands below it.

- Best single function: levenshtein (text.py:1), 89% of the run including the calls
  it makes, ceiling 9.34x
- Rough agent cost per function: 0.3M to 3.9M tokens (middle 1.1M); 21 of 32
  recorded ports passed
```

Quando nem migrar todo o código próprio do projeto conseguiria atingir o alvo, a resposta é **mantenha o original**. O custo em tokens vem do conjunto de 32 ports feitos por agentes que gravámos. [Como a resposta é calculada](https://rustanything.ai/docs/concepts/worth-it)

O [Pro](https://rustanything.ai/pro#worth-it) transforma a mesma medição num intervalo realista de aceleração e no custo em tokens e na taxa de aprovação de cada plano, a partir de ports gravados. Só são enviados refs, números e nomes de pacotes públicos; os nomes de funções e ficheiros ficam no seu computador. O [Rustify](https://github.com/erkamyaman/rustify) faz as duas coisas na sua página Assess.

Guias (em inglês): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Reescrever passo a passo](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Custo e aceleração](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Comparação com PyO3, napi-rs, Hurl e outros](https://rustanything.ai/docs/compare/overview)

## Experimente

### Um port consegue passar decorando as respostas?

Com Node.js 22.6+, Rust, Cargo, rustfmt e Clippy, execute esta experiência integrada. Ela cria um projeto temporário.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Na nossa execução com a v6.1.0, o primeiro port copiou **35 valores gravados** para o seu código-fonte. O gate apanhou-o. O port correto passou. [Veja o teste](../tests/selftest.rs).

### Apanhe um erro no seu próprio port

Uma função TypeScript verifica se uma string contém `@`. O primeiro port para Rust usa `starts_with`. Compila e rejeita corretamente `"plain"`, mas falha `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Altere uma linha e reproduza a **mesma gravação**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Execute o exemplo do zero](examples/first-port.md) sem um agente. Os excertos acima mostram as duas chamadas gravadas e as 100 comparações adicionais de uma execução do gate.

**O que significa passar.** `diff` compara o port com a gravação segundo as regras escolhidas. Um `gate` aprovado significa que o port passou as verificações configuradas de comportamento, qualidade da build e testes. Onde é suportado, `gate` também experimenta entradas novas. Consulte no relatório as [diferenças aceites, as falhas conhecidas e as entradas ignoradas](how-it-works.md#what-loosens-a-verdict). Quando passa, a primeira linha indica o que estes testes não mostraram, como um caminho de erro que nenhuma chamada gravada alcançou. Entradas não testadas ainda podem comportar-se de forma diferente.

[Veja o que a gravação deixou escapar](verification-confidence.md) com `rust-anything coverage rust/check-rs`. Execute `rust-anything confidence rust/check-rs` para rever as provas.

No seu próprio projeto, `rust-anything setup` liga o seu agente. Se faz benchmarks com `node bench.mjs`, por exemplo, `rust-anything go -- node bench.mjs` faz o perfil dessa carga de trabalho e prepara uma tarefa de migração. Adicione `--agent codex` antes de `--` para [executar o fluxo completo](how-it-works.md#the-loop), que pode passar os chamadores para Rust nos projetos suportados.

## Por onde começo?

| A sua pergunta | Primeiro passo |
| --- | --- |
| Vale a pena passar o meu projeto para Rust? | Execute `rust-anything worth-it . -- <your workload>`. Mede uma execução real e diz quando manter o original. |
| Que módulo devo mover primeiro? | [Leia o plano de migração](how-it-works.md#reading-a-recommendation) de `rust-anything analyze .`. |
| Posso começar antes de escrever Rust? | [Capture tráfego HTTP local](#aplicações-inteiras). Guarde pedidos e respostas completos apenas com dados sintéticos. |
| Os dois servidores devolveram 200. A resposta mudou? | [Veja um título alterado fazer o replay falhar](https://rustanything.ai/verify#replay) e depois [execute a mesma verificação](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Quanto ainda corre no original? | [Compare correspondências com fallbacks](#resultados) antes de o remover. |
| O Rust vai acelerar um ciclo apertado? | [Meça o custo de atravessar a fronteira entre linguagens](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Porquê

As duas chamadas acima executaram todas as linhas da função TypeScript. Troque `"a@b"` por `"@ab"` e o port errado passa os dois casos com a mesma cobertura de linhas. A parte difícil de uma migração é decidir **que comportamento tem de se manter igual** e escolher entradas que apanhem uma mudança.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/pt-dark.svg">
    <img src="assets/how-it-works/pt-light.svg" width="880" alt="Analise o projeto, grave o original, migre uma unidade e verifique o resultado">
  </picture>
</p>

## Resultados

Uma porta de entrada em Rust pode devolver um pedido ao programa original. Esse pedido pode mesmo assim corresponder à gravação. **Só Rust** conta as execuções concluídas sem esse fallback.

| Projeto | Correspondências gravadas | Só Rust | Fallback para o original |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

O Prettier produziu uma saída idêntica byte a byte. O ESLint correspondeu em stdout, stderr e códigos de saída. O binário final do json-server serviu todos os 514 pedidos HTTP gravados sem Node.

Um título de post alterado ainda devolvia 200, e o replay assinalou o corpo na linha 4, coluna 17. [Veja o replay falhado e a recuperação](https://rustanything.ai/verify#replay).

**A velocidade depende da carga de trabalho.** A CLI do Prettier levou 0.20 s contra 3.63 s em 59 ficheiros do repositório (**18×**). A maior parte desse ganho veio de evitar o arranque do Node. Num benchmark separado, já aquecido, sobre 2,360 ficheiros, a aceleração mediana por ficheiro foi de cerca de **7×**. Com 50 ligações, o json-server serviu 115,000 contra 19,700 pedidos `GET /posts` por segundo numa execução.

| Biblioteca | Correspondentes / gravados | O que as execuções mostraram |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | As 467 chamadas restantes tinham comportamento indefinido em C. O driver ignorou-as e incluiu-as na sua contagem de aprovações. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | A pesquisa difusa em 50,000 strings foi **32×** mais rápida em todos os núcleos e 5.3× num só. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | Analisar um lote de 100,000 strings foi **18×** mais rápido em todos os núcleos, 3.4× incluindo a transferência inicial. |
| [Three-rs math](case-studies.md#three-rs) de [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Num Apple M4, o binding Rust personalizado bateu o JS em 0/15 pares de medições com uma curva por chamada, 2/15 com 20 e 14/15 com 50. [Todos os 150 pares](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Outras 964 entradas held-out corresponderam. Uma máscara numérica foi **7.6×** mais rápida por chamada. Um padrão de telefone (0.52×) e `parseDate` (0.72×) foram mais lentos do que JavaScript. |

Use `bench` para medir o custo de atravessar a fronteira entre linguagens. Para funções pequenas, agrupar chamadas pode importar mais do que a velocidade de uma chamada. [Execuções completas, comandos e limitações](real-world.md)

## Como funciona

Para uma única unidade, `bridge` cria o crate Rust e os seus bindings. Execute `record` contra o original, implemente `src/port.rs` e depois execute `build`, `diff` e `gate`. Use `bench` para verificar se os chamadores beneficiam de facto. [Veja os comandos por ordem](how-it-works.md#the-loop).

<details>
<summary>Lista de verificação da migração</summary>

1. **Grave primeiro o original.** Comece com testes de integração, ficheiros golden ou exemplos anonimizados de pedidos reais. Use `record --from-tests` onde for suportado. Inclua falhas e [efeitos secundários observáveis](how-it-works.md#what-a-call-is-compared-on).
2. **Mova uma fatia de cada vez.** Escolha um módulo e os seus endpoints que possa reverter de forma independente. Mantenha as duas versões a correr. Onde for suportado, `shadow` compara chamadas enquanto o original continua a responder.
3. **Torne a interface explícita.** Use bindings de linguagem, uma ABI C ou um esquema partilhado de pedido e resposta. Use [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) para verificar a gravação original e reproduzir os mesmos casos através dos bindings Rust compilados.
4. **Automatize as edições repetíveis.** Para mudanças recorrentes, como renomear símbolos, reveja uma vez um script determinístico, teste-o em fixtures e reproduza a sua saída na CI. As [regras do projeto](how-it-works.md#port-rules) orientam os agentes. Os testes impõem o comportamento.
5. **Escolha quando usar IA.** Deixe os bindings a um gerador. Peça a um agente que esboce código pouco familiar ou sugira casos-limite quando isso ajudar. Pode escrever o port e executar todas as verificações sem um modelo.
6. **Reveja antes de lançar.** Peça a uma pessoa que reveja o código gerado, as diferenças sem explicação e as exceções propostas. Para um serviço, [teste o rollback](rollout.md#exercise-the-kill-switch-before-anything-moves) e depois use o seu proxy para enviar uma pequena parte do tráfego para Rust e comparar resultados.
7. **Defina uma data de retirada.** Nomeie o responsável e acordem as provas necessárias para apagar o caminho antigo. Antes da mudança definitiva, verifique o tráfego real, resolva os fallbacks restantes e confirme o plano de rollback.

**Vai atualizar um port existente?** Se o último gate guardou apenas o número de entradas de `known-diffs.jsonl`, reveja essas entradas uma vez. Se ainda as aceitar, volte a executar `gate` com o `--accept-known-diffs N` que ele imprime. Substituir uma exceção já revista passa agora a exigir uma nova revisão, mesmo que a contagem se mantenha.

</details>

### Aplicações inteiras

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Grave pedidos reais, mova unidades para Rust e verifique os fallbacks restantes antes de remover o original">
  </picture>
</p>

**Só tem o servidor original?** [Capture tráfego HTTP local](whole-apps.md#capture-http-traffic-from-one-server) antes de escrever Rust. Isto grava tempos, códigos de estado e tamanhos dos corpos. Adicione `--save-cases` apenas com dados de teste sintéticos, para guardar pedidos e respostas em texto simples para replay.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Para uma CLI ou um servidor, `app record` capta interações reais. Inclua os efeitos secundários que lhe interessam, como [webhooks, email ou alterações à base de dados](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` deixa o Rust tratar alguns pedidos e encaminha os restantes. Use `app replay` para acompanhar tanto as correspondências como os fallbacks à medida que migra cada rota.

Execute `rust-anything obligations . --check` para encontrar lacunas e rever as isenções propostas. Quando o replay passar com zero fallbacks e cada unidade passar o seu gate, `app lift` pode produzir uma app Rust autónoma. [Guia de aplicações inteiras](whole-apps.md) · [Lançamento e rollback](rollout.md) · [Limites da verificação](how-it-works.md#what-it-cant-catch)

## Estudos de caso

- **[Three-rs](case-studies.md#three-rs)**: um port para Rust do Three.js cujas luzes se moviam duas vezes mais depressa. Quatro cargas de trabalho de CPU reproduzidas e correspondentes; um atalho plantado passou 4,308 verificações até 504 entradas novas o apanharem.
- **[Como a Anthropic fez](case-studies.md#how-anthropic-did-it)**: execute o modelo uma vez e reproduza a sua saída nas duas versões. Cerca de 70% menos CPU por pedido depois de passar a Messages API para Rust.
- **[Como a Shopify fez](case-studies.md#how-shopify-did-it)**: o Storefront Renderer, de Ruby para Rust em cerca de 90 dias, com exemplos guardados a avaliar cada mudança. Metade do CPU e metade do tempo de resposta mediano.

## Linguagens

| Linguagem | Estado | Validado em |
| --- | --- | --- |
| TypeScript/JavaScript | Verificado | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Verificado | `colorsys` do CPython (2,400/2,400 casos) |
| Go | Verificado | `path` do Go (2,642/2,642) |
| Ruby | Verificado | `shellwords` do Ruby 3.3 (1,617/1,617) |
| Java | Verificado | JDK 21 atrás de uma fachada (4,492/4,492) |
| C | Verificado | libavutil do ffmpeg, glibc |
| C# | Verificado | Google.Protobuf (2,941/2,941) |
| PHP | Verificado | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Testado | as fixtures deste repositório; Android numa TV, 279 de 291 casos coincidiram, 12 ainda não investigados |
| PowerShell | Testado | as fixtures deste repositório |
| Swift | Testado | as fixtures deste repositório |

**Verificado** significa migrado de ponta a ponta em código real escrito por outra pessoa; **Testado** significa coberto pelos testes deste repositório em fixtures. Cada execução, com datas e a forma como foi verificada: [STATUS.md](STATUS.md).

## Comandos

<details>
<summary>Mostrar a referência de comandos</summary>

| Comando | O que faz |
| --- | --- |
| `rust-anything go -- <workload>` | Faz o perfil de uma carga de trabalho e prepara um port. Adicione `--agent` para levar um agente até à verificação e ao benchmark. |
| `rust-anything worth-it <repo> -- <workload>` | Vale a pena migrar? O teto medido, a melhor função para migrar e um custo aproximado em tokens (`--target 1.5`) |
| `rust-anything projects <folder>` | Lista os projetos de uma pasta: a linguagem, quantas unidades parecem portáveis e os resultados salvos do `worth-it` (`--results`). Só lê: não executa código dos projetos |
| `rust-anything analyze <repo>` | Plano de migração ordenado: unidades, prontidão, riscos, dependências |
| `rust-anything profile <repo> -- <workload>` | O que está quente sob uma carga real, e o que migrar ou agrupar |
| `rust-anything bridge <repo> <unit>` | Crate Rust com bindings para uma unidade, stubs em `src/port.rs` |
| `rust-anything record <crate>` | Grava o que o original devolve, lança e imprime (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Cada estado que uma classe alcança, cada um pela sua sequência de chamadas mais curta (`--dot` desenha o grafo) |
| `rust-anything diff <crate>` | Compara o port com a gravação e mostra as diferenças |
| `rust-anything bench <crate> --batch-sweep <function>` | Para um lote N-API JS/TS gerado, encontra o menor tamanho testado com uma vantagem sustentada sobre o JS. [Método e limites](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Mede o original e o Rust nos casos gravados, ponte incluída; indica a carga média e a versão do Node e avisa quando alguma delas está fora do normal |
| `rust-anything fuzz <crate>` | Entradas novas pelos dois lados: o que a gravação não cobriu |
| `rust-anything gate <crate>` | Verifica a gravação, o comportamento, a build, os testes e as decisões de revisão |
| `rust-anything selftest` | Planta ports errados numa pasta temporária e verifica que `diff` e `gate` recusam cada um |
| `rust-anything enable` / `disable <crate>` | Muda os chamadores para Rust, ou de volta |
| `rust-anything report <crate>` | `REPORT.md` e um cartão para um pull request |
| `rust-anything contract` | Verifica de forma independente a [gravação original e a ponte compilada](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | Filtra [traces HTTP offline](whole-apps.md#inspect-a-capture-offline) por estado, método e latência |
| `rust-anything app shadow-replay` | [Reproduz por ordem as chamadas gravadas a dependências](shadow-replay.md) e localiza a primeira divergência. |
| `rust-anything app client-check` | [Verifica o comportamento do cliente](shadow-replay.md#check-a-client-port) contra sete planos de teste offline. |
| `rust-anything app shadow` | Compara [cada N-ésimo pedido de leitura numa rota](whole-apps.md#shadow-live-traffic) enquanto o original responde |
| `rust-anything app capture` | Faz o trace de um servidor local e, opcionalmente, guarda casos HTTP para replay |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Migra uma CLI ou um servidor inteiro |
| `rust-anything app handoff <repo> --build <binary>` | Verifica se o original e o port leem os arquivos um do outro, antes de um lançamento e para um rollback (CLIs) |
| `rust-anything obligations <repo>` | O que o original oferece e, com `--check`, o que ainda bloqueia `app lift` |
| `rust-anything result <id>` | Lê parte de um resultado grande demais para ser dado inteiro (`--detail summary` ou `auto` o guarda), por JSON pointer, `--match` e páginas |
| `rust-anything rules <repo> --add "<rule>"` | Comportamento que corrigiu, mantido por cada migração posterior |
| `rust-anything map <repo>` | Cada unidade, o seu crate, casos e último diff |
| `rust-anything drift <crate>` | Pergunta de novo ao original cada entrada gravada e mostra cada resposta que mudou: a antiga, a nova e qual delas o port dá |
| `rust-anything cases <crate>` | Por função: casos, parcela que lançou erro, erros mais frequentes; `--stats` acrescenta os tipos de valor por argumento e resultado; `--minimize` lista os casos que não acrescentam nada de novo |
| `rust-anything log <repo>` | Cada ativação ou desativação, cada resultado de wire, lift e gate, a partir de `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Instalação para agentes, verificação de runtimes, servidor MCP |

</details>

## Segurança e privacidade

A gravação executa o código real do original. Trabalhe numa cópia e aponte um servidor para uma base de dados de teste.
`record --sandbox` e `app record --sandbox` executam-no sem rede, com o repositório só de leitura
e com um limite de CPU (sandbox-exec no macOS, bubblewrap no Linux; `doctor` verifica se está disponível). Não há
limite de memória no macOS, e o caminho do Linux ainda não foi executado (veja [STATUS](STATUS.md)).

O rust-anything corre na sua máquina. A CLI, o seu servidor MCP local e a skill incluída não enviam o seu código, gravações ou resultados para lado nenhum, não recolhem telemetria e não precisam de conta. O que chega à rede é o que você ou o seu agente executam: o Cargo, os gestores de pacotes de que o seu original precisa e a base de dados RustSec quando `gate` executa `cargo deny` ou `cargo audit`. Detalhes: [Privacidade](privacy.md).

## Consultoria

Vai migrar uma base de código para Rust? Ofereço consultoria para migrações para Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Patrocinadores

<p align="center">
  Feito na Türkiye 🇹🇷 por <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  O Rust Anything é gratuito e de código aberto. Se ele ajuda no seu trabalho, o seu patrocínio mantém-no em andamento.
</p>

<p align="center"><sub>A sua segurança vem primeiro: os patrocinadores recebem um logótipo e um link aqui, e uma menção nas redes sociais. Sem recomendações pagas e sem guias de configuração para revendedores terceiros de APIs de IA, por isso nada aqui encaminha o seu código, as suas chaves ou os seus dados para um sítio que não escolheu.</sub></p>

<p align="center"><sub><b>Não existe moeda nem token do Rust Anything.</b> Quem oferecer ou vender um não tem ligação com este projeto nem comigo, então não confie em nada suspeito que use estes nomes.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Patrocinador empresarial: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Patrocinador empresarial: HydraLabs">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://contextmode.ai">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/partner-dark.svg">
      <img src="assets/sponsors/partner-light.svg" width="800" alt="Partner: Context Mode">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.atakdomain.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/domain-dark.svg">
      <img src="assets/sponsors/domain-light.svg" width="800" alt="Domain sponsor: Atak Domain">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/sponsors-dark.svg">
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Patrocinadores: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Tornar--se_patrocinador-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Tornar-se patrocinador"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Patrocínio como empresa, ou qualquer outra coisa? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Licença

Licenciado sob [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Os ports e o código gerado no seu repositório pertencem-lhe.

Salvo indicação explícita em contrário, qualquer contribuição que submeta intencionalmente para inclusão no rust-anything é licenciada sob MIT, sem quaisquer termos ou condições adicionais.

## Comunidade

### Participe

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Ranking diário de Rust no Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Ranking semanal de Rust no Trendshift" width="250" height="55"/></a>
</p>

Perguntas e ideias no [Discord](https://discord.gg/FXhUEA8eBR). Bugs e pedidos nas [issues](https://github.com/erkamyaman/rust-anything/issues).

Cada contribuidor recebe um badge e cartões para partilhar na sua própria língua: [encontre o seu](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Sem token cripto

O Rust Anything não tem moeda nem token, e nunca terá. Um token que use o nome dele ou o meu não é nosso, não angaria dinheiro para este projeto e não tem o nosso apoio. Por favor, não o compre.
