<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Il granchio di Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Verifica un port in Rust confrontandolo con il programma che sostituisce.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="Versione su crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="Versione su npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="Stelle su GitHub"></a>
<a href="#licenza"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="Licenza MIT"></a>
</p>

Rust Anything registra ciò che fa un programma, riesegue gli stessi input contro Rust e ti mostra dove i due differiscono. Eseguilo in locale, con o senza un agente di programmazione. Niente account né telemetria.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
La CLI gratuita e open source. Registra l'originale, rieseguilo contro Rust, fai passare il risultato da gate.<br>
<a href="#installazione">Installa</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Vale la pena passare a Rust? Un intervallo realistico di accelerazione e il costo in token di ogni piano, più 52 skill di migrazione.<br>
<a href="https://rustanything.ai/pro">Scopri Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
L'app per Mac. Valuta un progetto, poi porta una funzione, una CLI o un server HTTP.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Scarica per Mac</a>
</td>
</tr>
</table>

[Installazione](#installazione) · [Vale la pena passare a Rust?](#vale-la-pena-passare-a-rust) · [Provalo](#provalo) · [Risultati](#risultati) · [Linguaggi](#linguaggi) · [Comandi](#comandi) · [Privacy](#sicurezza-e-privacy) · [Documentazione](https://rustanything.ai/) · [Traduzioni](translations.md)

## Installazione

Con Cargo installato, esegui questi comandi uno alla volta in un progetto di cui ti fidi.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` controlla i tuoi strumenti. Se segnala solo la configurazione dell'agente mancante, puoi comunque eseguire `analyze` e provare l'esempio qui sotto. `analyze` [ordina i candidati per dipendenza a runtime](how-it-works.md#reading-a-recommendation) e segnala i rischi senza usare un modello né modificare il tuo codice.

[npm, Homebrew, Scoop, Debian e Nix](install.md) · [Collega il tuo agente di programmazione](install.md#agents) · [Documentazione](https://rustanything.ai/) · [Riferimento per agenti](https://rustanything.ai/llms.txt)

## Vale la pena passare a Rust?

Prima di portare qualsiasi cosa, misura un'esecuzione reale. `worth-it` la profila e risponde a partire dal tetto: il massimo di cui l'intera esecuzione potrebbe accelerare se una funzione non richiedesse alcun tempo.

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

Quando nemmeno portare tutto il codice del progetto potrebbe raggiungere l'obiettivo, risponde **tieni l'originale**. Il costo in token è ricavato da 32 port fatti da agenti che abbiamo registrato. [Come si arriva alla risposta](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) trasforma la stessa misurazione in un intervallo realistico di accelerazione e nel costo in token e nel tasso di successo di ogni piano, a partire da port registrati. Vengono inviati solo riferimenti, numeri e nomi di pacchetti pubblici; i nomi di funzioni e file restano sul tuo computer. [Rustify](https://github.com/erkamyaman/rustify) fa entrambe le cose dalla sua pagina Assess.

Guide (in inglese): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Riscrivere passo dopo passo](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Costo e accelerazione](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Confronto con PyO3, napi-rs, Hurl e altri](https://rustanything.ai/docs/compare/overview)

## Provalo

### Un port può cavarsela memorizzando le risposte?

Con Node.js 22.6+, Rust, Cargo, rustfmt e Clippy, esegui questo esperimento integrato. Crea un progetto temporaneo.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Nella nostra esecuzione con v6.1.0, il primo port ha copiato **35 valori registrati** nel proprio sorgente. Il gate se n'è accorto. Il port corretto è passato. [Esamina il test](../tests/selftest.rs).

### Trova un errore nel tuo port

Una funzione TypeScript controlla se una stringa contiene `@`. Il primo port in Rust usa `starts_with`. Compila e rifiuta correttamente `"plain"`, ma non riconosce `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Cambia una riga e riesegui la **stessa registrazione**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Esegui l'esempio da zero](examples/first-port.md) senza un agente. Gli estratti qui sopra mostrano le due chiamate registrate e i 100 confronti aggiuntivi di un'esecuzione di gate.

**Cosa significa un successo.** `diff` confronta il port con la registrazione secondo le regole scelte. Un `gate` superato significa che il port ha passato i controlli configurati su comportamento, qualità della build e test. Dove supportato, `gate` prova anche input nuovi. Controlla nel report le [differenze accettate, i fallimenti noti e gli input saltati](how-it-works.md#what-loosens-a-verdict). Quando passa, la prima riga indica ciò che questi test non hanno mostrato, per esempio un percorso di errore che nessuna chiamata registrata ha raggiunto. Gli input non testati possono ancora comportarsi diversamente.

[Controlla cosa è sfuggito alla registrazione](verification-confidence.md) con `rust-anything coverage rust/check-rs`. Esegui `rust-anything confidence rust/check-rs` per rivedere le prove.

Per il tuo progetto, `rust-anything setup` collega il tuo agente. Se per esempio fai benchmark con `node bench.mjs`, `rust-anything go -- node bench.mjs` profila quel carico di lavoro e prepara un'attività di porting. Aggiungi `--agent codex` prima di `--` per [eseguire l'intero flusso](how-it-works.md#the-loop), che nei progetti supportati può passare i chiamanti a Rust.

## Da dove comincio?

| La tua domanda | Primo passo |
| --- | --- |
| Vale la pena passare a Rust per il mio progetto? | Esegui `rust-anything worth-it . -- <your workload>`. Misura un'esecuzione reale e ti dice quando tenere l'originale. |
| Quale modulo devo spostare per primo? | [Leggi il piano di migrazione](how-it-works.md#reading-a-recommendation) di `rust-anything analyze .`. |
| Posso iniziare prima di scrivere Rust? | [Cattura il traffico HTTP locale](#applicazioni-intere). Salva richieste e risposte complete solo con dati sintetici. |
| Entrambi i server hanno restituito 200. La risposta è cambiata? | [Guarda un titolo modificato far fallire il replay](https://rustanything.ai/verify#replay), poi [esegui lo stesso controllo](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Quanto gira ancora sull'originale? | [Confronta corrispondenze e fallback](#risultati) prima di rimuoverlo. |
| Rust accelererà un ciclo stretto? | [Misura il costo dell'attraversamento del confine tra linguaggi](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Perché

Le due chiamate qui sopra hanno eseguito ogni riga della funzione TypeScript. Sostituisci `"a@b"` con `"@ab"` e il port sbagliato supera entrambi i casi con la stessa copertura di righe. La parte difficile di una migrazione è decidere **quale comportamento deve restare uguale** e scegliere input capaci di rilevare un cambiamento.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/it-dark.svg">
    <img src="assets/how-it-works/it-light.svg" width="880" alt="Analizza il progetto, registra l'originale, porta un'unità e controlla il risultato">
  </picture>
</p>

## Risultati

Un front door in Rust può rimandare una richiesta al programma originale. Quella richiesta può comunque corrispondere alla registrazione. **Solo Rust** conta le esecuzioni completate senza quel fallback.

| Progetto | Corrispondenze registrate | Solo Rust | Fallback all'originale |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier ha prodotto un output identico byte per byte. ESLint ha fatto corrispondere stdout, stderr e codici di uscita. Il binario finale di json-server ha servito tutte le 514 richieste HTTP registrate senza Node.

Un titolo di post modificato restituiva ancora 200, e il replay ha segnalato il corpo alla riga 4, colonna 17. [Guarda il replay fallito e il recupero](https://rustanything.ai/verify#replay).

**La velocità dipende dal carico di lavoro.** La CLI di Prettier ha impiegato 0.20 s contro 3.63 s su 59 file del repository (**18×**). La maggior parte di quel guadagno è venuta dall'evitare l'avvio di Node. In un benchmark separato e già riscaldato su 2,360 file, l'accelerazione mediana per file è stata di circa **7×**. Con 50 connessioni, json-server ha servito 115,000 contro 19,700 richieste `GET /posts` al secondo in un'esecuzione.

| Libreria | Corrispondenti / registrati | Cosa hanno mostrato le esecuzioni |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Le 467 chiamate restanti avevano comportamento indefinito in C. Il driver le ha saltate e le ha incluse nel conteggio dei successi. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | La ricerca fuzzy su 50,000 stringhe è stata **32×** più veloce su tutti i core e 5.3× su uno. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | Il parsing di un lotto di 100,000 stringhe è stato **18×** più veloce su tutti i core, 3.4× includendo il trasferimento iniziale. |
| [Three-rs math](case-studies.md#three-rs) di [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Su un Apple M4, il binding Rust personalizzato ha battuto JS in 0/15 coppie di misure con una curva per chiamata, 2/15 con 20 e 14/15 con 50. [Tutte le 150 coppie](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Altri 964 input held-out hanno corrisposto. Una maschera numerica è stata **7.6×** più veloce per chiamata. Un pattern telefonico (0.52×) e `parseDate` (0.72×) sono stati più lenti di JavaScript. |

Usa `bench` per misurare il costo dell'attraversamento del confine tra linguaggi. Per le funzioni piccole, raggruppare le chiamate può contare più della velocità di una singola chiamata. [Esecuzioni complete, comandi e limiti](real-world.md)

## Come funziona

Per una singola unità, `bridge` crea il crate Rust e i suoi binding. Esegui `record` sull'originale, implementa `src/port.rs`, poi esegui `build`, `diff` e `gate`. Usa `bench` per verificare se i chiamanti ne traggono davvero beneficio. [Vedi i comandi in ordine](how-it-works.md#the-loop).

<details>
<summary>Checklist di migrazione</summary>

1. **Registra prima l'originale.** Parti da test di integrazione, file golden o esempi anonimizzati di richieste reali. Usa `record --from-tests` dove supportato. Includi i fallimenti e gli [effetti collaterali osservabili](how-it-works.md#what-a-call-is-compared-on).
2. **Sposta una fetta alla volta.** Scegli un modulo e i suoi endpoint che puoi riportare indietro in modo indipendente. Tieni in esecuzione entrambe le versioni. Dove supportato, `shadow` confronta le chiamate mentre l'originale continua a rispondere.
3. **Rendi esplicita l'interfaccia.** Usa binding di linguaggio, una ABI C o uno schema condiviso di richiesta e risposta. Usa [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) per verificare la registrazione originale e rieseguire gli stessi casi tramite i binding Rust compilati.
4. **Automatizza le modifiche ripetibili.** Per cambiamenti ricorrenti come rinominare simboli, rivedi una volta uno script deterministico, testalo su fixture e riesegui il suo output in CI. Le [regole del progetto](how-it-works.md#port-rules) guidano gli agenti. I test fanno rispettare il comportamento.
5. **Scegli quando usare l'IA.** Lascia i binding a un generatore. Chiedi a un agente di abbozzare codice poco familiare o di suggerire casi limite quando serve. Puoi scrivere il port ed eseguire ogni controllo senza un modello.
6. **Rivedi prima del rilascio.** Fai rivedere a una persona il codice generato, le differenze inspiegate e le eccezioni proposte. Per un servizio, [prova il rollback](rollout.md#exercise-the-kill-switch-before-anything-moves), poi usa il tuo proxy per inviare a Rust una piccola parte del traffico e confrontare i risultati.
7. **Fissa una data di dismissione.** Nomina un responsabile e concorda le prove necessarie per eliminare il vecchio percorso. Prima del passaggio definitivo, controlla il traffico reale, risolvi i fallback rimasti e conferma il piano di rollback.

**Aggiorni un port esistente?** Se l'ultimo gate ha salvato solo il numero di voci di `known-diffs.jsonl`, rivedi quelle voci una volta. Se le accetti ancora, riesegui `gate` con il `--accept-known-diffs N` che stampa. Ora sostituire un'eccezione già rivista richiede una nuova revisione anche se il conteggio resta lo stesso.

</details>

### Applicazioni intere

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Registra richieste reali, sposta le unità in Rust e controlla i fallback rimasti prima di rimuovere l'originale">
  </picture>
</p>

**Hai solo il server originale?** [Cattura il traffico HTTP locale](whole-apps.md#capture-http-traffic-from-one-server) prima di scrivere Rust. Registra tempi, codici di stato e dimensioni dei corpi. Aggiungi `--save-cases` solo con dati di test sintetici, per salvare richieste e risposte in chiaro per il replay.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Per una CLI o un server, `app record` cattura le interazioni reali. Includi gli effetti collaterali che ti interessano, come [webhook, email o modifiche al database](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` lascia gestire a Rust alcune richieste e inoltra le altre. Usa `app replay` per seguire sia le corrispondenze sia i fallback mentre migri ogni rotta.

Esegui `rust-anything obligations . --check` per trovare le lacune e rivedere le esenzioni proposte. Quando il replay passa con zero fallback e ogni unità supera il suo gate, `app lift` può produrre un'app Rust autonoma. [Guida alle applicazioni intere](whole-apps.md) · [Rilascio e rollback](rollout.md) · [Limiti della verifica](how-it-works.md#what-it-cant-catch)

## Casi di studio

- **[Three-rs](case-studies.md#three-rs)**: un port in Rust di Three.js le cui luci si muovevano due volte più veloci. Quattro carichi di lavoro CPU rieseguiti e corrispondenti; una scorciatoia inserita apposta ha superato 4,308 controlli finché 504 nuovi input non l'hanno scoperta.
- **[Come ha fatto Anthropic](case-studies.md#how-anthropic-did-it)**: esegui il modello una volta, riesegui il suo output su entrambe le versioni. Circa il 70% di CPU in meno per richiesta dopo aver spostato la Messages API in Rust.
- **[Come ha fatto Shopify](case-studies.md#how-shopify-did-it)**: lo Storefront Renderer, da Ruby a Rust in circa 90 giorni, con esempi salvati a giudicare ogni modifica. Metà della CPU e metà del tempo di risposta mediano.

## Linguaggi

| Linguaggio | Stato | Controllato su |
| --- | --- | --- |
| TypeScript/JavaScript | Verificato | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Verificato | `colorsys` di CPython (2,400/2,400 casi) |
| Go | Verificato | `path` di Go (2,642/2,642) |
| Ruby | Verificato | `shellwords` di Ruby 3.3 (1,617/1,617) |
| Java | Verificato | JDK 21 dietro una facciata (4,492/4,492) |
| C | Verificato | libavutil di ffmpeg, glibc |
| C# | Verificato | Google.Protobuf (2,941/2,941) |
| PHP | Verificato | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Testato | le fixture di questo repository; Android su un televisore, 279 casi su 291 corrispondono, 12 non ancora esaminati |
| PowerShell | Testato | le fixture di questo repository |
| Swift | Testato | le fixture di questo repository |

**Verificato** significa portato da cima a fondo su codice reale scritto da altri; **Testato** significa coperto dai test di questo repository su fixture. Ogni esecuzione, con date e modalità di controllo: [STATUS.md](STATUS.md).

## Comandi

<details>
<summary>Mostra il riferimento dei comandi</summary>

| Comando | Cosa fa |
| --- | --- |
| `rust-anything go -- <workload>` | Profila un carico di lavoro e prepara un port. Aggiungi `--agent` per far arrivare un agente fino a verifica e benchmark. |
| `rust-anything worth-it <repo> -- <workload>` | Vale la pena fare il port? Il tetto misurato, la funzione migliore da portare e un costo approssimativo in token (`--target 1.5`) |
| `rust-anything projects <folder>` | Elenca i progetti in una cartella: linguaggio, quante unità sembrano portabili e i risultati `worth-it` salvati (`--results`). Legge soltanto: non esegue codice dei progetti |
| `rust-anything analyze <repo>` | Piano di migrazione ordinato: unità, prontezza, rischi, dipendenze |
| `rust-anything profile <repo> -- <workload>` | Cosa è caldo sotto un carico reale, e cosa portare o raggruppare |
| `rust-anything bridge <repo> <unit>` | Crate Rust con i binding per un'unità, stub in `src/port.rs` |
| `rust-anything record <crate>` | Registra ciò che l'originale restituisce, lancia e stampa (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Ogni stato che una classe raggiunge, ciascuno con la sua sequenza di chiamate più breve (`--dot` disegna il grafo) |
| `rust-anything diff <crate>` | Confronta il port con la registrazione e mostra le differenze |
| `rust-anything bench <crate> --batch-sweep <function>` | Per un batch N-API JS/TS generato, trova la dimensione testata più piccola con un vantaggio stabile su JS. [Metodo e limiti](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Cronometra l'originale e Rust sui casi registrati, ponte incluso; indica il load average e la versione di Node e avvisa quando uno dei due è anomalo |
| `rust-anything fuzz <crate>` | Input nuovi su entrambi i lati: ciò che la registrazione non ha coperto |
| `rust-anything gate <crate>` | Controlla registrazione, comportamento, build, test e decisioni di revisione |
| `rust-anything selftest` | Inserisce port sbagliati in una cartella temporanea e verifica che `diff` e `gate` li rifiutino tutti |
| `rust-anything enable` / `disable <crate>` | Passa i chiamanti a Rust, o li riporta indietro |
| `rust-anything report <crate>` | `REPORT.md` e una scheda per una pull request |
| `rust-anything contract` | Controlla in modo indipendente la [registrazione originale e il ponte compilato](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | Filtra le [tracce HTTP offline](whole-apps.md#inspect-a-capture-offline) per stato, metodo e latenza |
| `rust-anything app shadow-replay` | [Riesegue in ordine le chiamate registrate alle dipendenze](shadow-replay.md) e individua la prima discrepanza. |
| `rust-anything app client-check` | [Controlla il comportamento del client](shadow-replay.md#check-a-client-port) rispetto a sette piani di test offline. |
| `rust-anything app shadow` | Confronta [ogni N-esima richiesta di lettura su una rotta](whole-apps.md#shadow-live-traffic) mentre l'originale risponde |
| `rust-anything app capture` | Traccia un server locale e, se vuoi, salva casi HTTP per il replay |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Porta un'intera CLI o un intero server |
| `rust-anything app handoff <repo> --build <binary>` | Verifica che l'originale e il port leggano i file l'uno dell'altro, prima di un rilascio e per un rollback (CLI) |
| `rust-anything obligations <repo>` | Ciò che l'originale offre e, con `--check`, cosa blocca ancora `app lift` |
| `rust-anything result <id>` | Legge parte di un risultato troppo grande per darlo intero (`--detail summary` o `auto` lo conserva), per JSON pointer, `--match` e pagine |
| `rust-anything rules <repo> --add "<rule>"` | Comportamento che hai corretto, mantenuto da ogni port successivo |
| `rust-anything map <repo>` | Ogni unità, il suo crate, i casi e l'ultimo diff |
| `rust-anything drift <crate>` | Richiede all'originale ogni input registrato e mostra ogni risposta cambiata: vecchia, nuova e quale dà il port |
| `rust-anything cases <crate>` | Per funzione: casi, quota che ha lanciato un errore, errori più frequenti; `--stats` aggiunge i tipi di valore per argomento e risultato; `--minimize` elenca i casi che non aggiungono nulla di nuovo |
| `rust-anything log <repo>` | Ogni attivazione o disattivazione, ogni risultato di wire, lift e gate, da `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Installazione per gli agenti, controllo dei runtime, server MCP |

</details>

## Sicurezza e privacy

La registrazione esegue il codice reale dell'originale. Lavora su una copia e punta un server a un database di test.
`record --sandbox` e `app record --sandbox` lo eseguono senza rete, con il repository in sola lettura
e con un limite di CPU (sandbox-exec su macOS, bubblewrap su Linux; `doctor` controlla che ci sia). Su macOS non c'è
limite di memoria, e il percorso Linux non è ancora stato eseguito (vedi [STATUS](STATUS.md)).

rust-anything gira sulla tua macchina. La CLI, il suo server MCP locale e la skill inclusa non inviano da nessuna parte il tuo codice, le registrazioni o i risultati, non raccolgono telemetria e non richiedono un account. In rete arriva solo ciò che esegui tu o il tuo agente: Cargo, i gestori di pacchetti di cui ha bisogno il tuo originale e il database RustSec quando `gate` esegue `cargo deny` o `cargo audit`. Dettagli: [Privacy](privacy.md).

## Consulenza

Stai portando una codebase in Rust? Offro consulenza per le migrazioni a Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Sponsor

<p align="center">
  Fatto in Türkiye 🇹🇷 da <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything è gratuito e open source. Se ti aiuta nel lavoro, la tua sponsorizzazione lo fa andare avanti.
</p>

<p align="center"><sub>La tua sicurezza viene prima di tutto: gli sponsor ottengono un logo e un link qui, e una menzione sui social. Niente raccomandazioni a pagamento e niente guide di configurazione per rivenditori terzi di API di IA, così nulla qui indirizza il tuo codice, le tue chiavi o i tuoi dati verso un posto che non hai scelto tu.</sub></p>

<p align="center"><sub><b>Non esiste nessuna moneta o token di Rust Anything.</b> Chi ne offre o ne vende uno non ha alcun legame con questo progetto né con me, quindi non fidarti di nulla di losco che usi questi nomi.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Sponsor aziendale: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Sponsor aziendale: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Sponsor: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Become a sponsor"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Sponsorizzazione come azienda, o qualcos'altro? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Licenza

Distribuito con licenza [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). I port e il codice generato nel tuo repository sono tuoi.

Salvo tua esplicita indicazione contraria, qualsiasi contributo che invii intenzionalmente per l'inclusione in rust-anything è concesso con licenza MIT, senza termini o condizioni aggiuntivi.

## Community

### Partecipa

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Classifica giornaliera Rust su Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Classifica settimanale Rust su Trendshift" width="250" height="55"/></a>
</p>

Domande e idee su [Discord](https://discord.gg/FXhUEA8eBR). Bug e richieste nelle [issue](https://github.com/erkamyaman/rust-anything/issues).

Ogni contributor riceve un badge e delle card da condividere nella propria lingua: [trova la tua](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Nessun token crypto

Rust Anything non ha alcuna moneta o token, e non ne avrà mai. Un token che usa il suo nome o il mio non è nostro, non raccoglie denaro per questo progetto e non è sostenuto da noi. Per favore, non comprarlo.
