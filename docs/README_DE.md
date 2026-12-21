<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Die Rust-Anything-Krabbe">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Prüfe eine Rust-Portierung gegen das Programm, das sie ersetzt.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io-Version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm-Version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub-Sterne"></a>
<a href="#lizenz"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT-Lizenz"></a>
</p>

Rust Anything zeichnet auf, was ein Programm tut, spielt dieselben Eingaben gegen Rust ab und zeigt dir, wo sich die beiden unterscheiden. Es läuft lokal, mit oder ohne Coding-Agenten. Kein Konto, keine Telemetrie.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Die kostenlose Open-Source-CLI. Das Original aufzeichnen, gegen Rust abspielen, das Ergebnis mit gate prüfen.<br>
<a href="#installation">Installieren</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Lohnt sich Rust? Ein realistischer Bereich für den Geschwindigkeitsgewinn und die Token-Kosten jedes Plans, dazu 52 Migrations-Skills.<br>
<a href="https://rustanything.ai/pro">Pro ansehen</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Die Mac-App. Ein Projekt bewerten, dann eine Funktion, eine CLI oder einen HTTP-Server portieren.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Für Mac herunterladen</a>
</td>
</tr>
</table>

[Installation](#installation) · [Lohnt sich Rust?](#lohnt-sich-rust) · [Ausprobieren](#ausprobieren) · [Ergebnisse](#ergebnisse) · [Sprachen](#sprachen) · [Befehle](#befehle) · [Datenschutz](#sicherheit-und-datenschutz) · [Doku](https://rustanything.ai/) · [Übersetzungen](translations.md)

## Installation

Wenn Cargo installiert ist, führe diese Befehle nacheinander in einem Projekt aus, dem du vertraust.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` prüft deine Werkzeuge. Meldet es nur eine fehlende Agenten-Einrichtung, kannst du trotzdem `analyze` ausführen und das Beispiel unten ausprobieren. `analyze` [ordnet Kandidaten nach Laufzeitabhängigkeit](how-it-works.md#reading-a-recommendation) und markiert Risiken, ohne ein Modell zu nutzen oder deinen Code zu ändern.

[npm, Homebrew, Scoop, Debian und Nix](install.md) · [Deinen Coding-Agenten verbinden](install.md#agents) · [Dokumentation](https://rustanything.ai/) · [Referenz für Agenten](https://rustanything.ai/llms.txt)

## Lohnt sich Rust?

Bevor du etwas portierst, miss einen echten Lauf. `worth-it` profiliert ihn und antwortet von der Obergrenze her: um wie viel der ganze Lauf höchstens schneller werden könnte, wenn eine Funktion gar keine Zeit mehr bräuchte.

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

Wenn selbst die Portierung des gesamten eigenen Codes des Projekts das Ziel nicht erreichen kann, lautet die Antwort **keep the original** (Original behalten). Die Token-Kosten stammen aus 32 aufgezeichneten Agenten-Portierungen. [Wie die Antwort zustande kommt](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) macht aus derselben Messung einen realistischen Bereich für den Geschwindigkeitsgewinn sowie die Token-Kosten und die Erfolgsquote jedes Plans, auf Basis aufgezeichneter Portierungen. Gesendet werden nur Referenzen, Zahlen und öffentliche Paketnamen; Funktions- und Dateinamen bleiben auf deinem Computer. [Rustify](https://github.com/erkamyaman/rustify) erledigt beides auf seiner Assess-Seite.

Anleitungen (Englisch): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Schritt für Schritt umschreiben](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Kosten und Beschleunigung](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Vergleich mit PyO3, napi-rs, Hurl und anderen](https://rustanything.ai/docs/compare/overview)

## Ausprobieren

### Kommt eine Portierung damit durch, die Antworten auswendig zu lernen?

Mit Node.js 22.6+, Rust, Cargo, rustfmt und Clippy führst du dieses eingebaute Experiment aus. Es legt ein temporäres Projekt an.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

In unserem Lauf mit v6.1.0 kopierte die erste Portierung **35 aufgezeichnete Werte** in ihren Quellcode. gate hat es erkannt. Die korrekte Portierung bestand. [Den Test ansehen](../tests/selftest.rs).

### Einen Fehler in deiner eigenen Portierung finden

Eine TypeScript-Funktion prüft, ob ein String `@` enthält. Die erste Rust-Portierung nutzt `starts_with`. Sie kompiliert und lehnt `"plain"` korrekt ab, übersieht aber `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Ändere eine Zeile und spiele **dieselbe Aufzeichnung** erneut ab.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Das Beispiel von Grund auf ausführen](examples/first-port.md), ohne Agenten. Die Ausschnitte oben zeigen die zwei aufgezeichneten Aufrufe und die 100 zusätzlichen Vergleiche aus einem gate-Lauf.

**Was ein Bestehen bedeutet.** `diff` vergleicht die Portierung mit der Aufzeichnung nach den gewählten Regeln. Ein bestandenes `gate` heißt, dass die Portierung die eingestellten Prüfungen für Verhalten, Build-Qualität und Tests erfüllt hat. Wo unterstützt, probiert `gate` auch neue Eingaben aus. Prüfe im Bericht [akzeptierte Abweichungen, bekannte Fehler und übersprungene Eingaben](how-it-works.md#what-loosens-a-verdict). Besteht der Port, nennt die erste Zeile, was diese Tests nicht gezeigt haben, zum Beispiel einen Fehlerpfad, den kein aufgezeichneter Aufruf erreicht hat. Nicht getestete Eingaben können sich weiterhin anders verhalten.

[Prüfe, was die Aufzeichnung verpasst hat](verification-confidence.md), mit `rust-anything coverage rust/check-rs`. Führe `rust-anything confidence rust/check-rs` aus, um die Belege zu prüfen.

Für dein eigenes Projekt verbindet `rust-anything setup` deinen Agenten. Wenn du zum Beispiel mit `node bench.mjs` misst, profiliert `rust-anything go -- node bench.mjs` diese Last und bereitet eine Portierungsaufgabe vor. Füge `--agent codex` vor `--` hinzu, um [den ganzen Ablauf auszuführen](how-it-works.md#the-loop), der bei unterstützten Projekten die Aufrufer auf Rust umschalten kann.

## Wo fange ich an?

| Deine Frage | Erster Schritt |
| --- | --- |
| Lohnt sich Rust für mein Projekt? | Führe `rust-anything worth-it . -- <your workload>` aus. Es misst einen echten Lauf und sagt dir, wann du das Original behalten solltest. |
| Welches Modul sollte ich zuerst verschieben? | [Lies den Migrationsplan](how-it-works.md#reading-a-recommendation) aus `rust-anything analyze .`. |
| Kann ich anfangen, bevor ich Rust schreibe? | [Zeichne lokalen HTTP-Verkehr auf](#ganze-apps). Speichere vollständige Anfragen und Antworten nur mit synthetischen Daten. |
| Beide Server gaben 200 zurück. Hat sich die Antwort geändert? | [Sieh, wie ein geänderter Titel im Replay scheitert](https://rustanything.ai/verify#replay), dann [führe dieselbe Prüfung aus](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Wie viel läuft noch auf dem Original? | [Vergleiche Übereinstimmungen mit Fallbacks](#ergebnisse), bevor du es entfernst. |
| Macht Rust eine enge Schleife schneller? | [Miss die Kosten für das Überqueren der Sprachgrenze](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Warum

Die zwei Aufrufe oben haben jede Zeile der TypeScript-Funktion ausgeführt. Ersetze `"a@b"` durch `"@ab"`, und die falsche Portierung besteht beide Fälle mit derselben Zeilenabdeckung. Der schwierige Teil einer Migration ist die Entscheidung, **welches Verhalten gleich bleiben muss**, und die Wahl von Eingaben, die eine Änderung aufdecken.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/de-dark.svg">
    <img src="assets/how-it-works/de-light.svg" width="880" alt="Das Projekt analysieren, das Original aufzeichnen, eine Einheit portieren und das Ergebnis prüfen">
  </picture>
</p>

## Ergebnisse

Eine Rust-Front-Door kann eine Anfrage an das Originalprogramm zurückschicken. Diese Anfrage kann trotzdem zur Aufzeichnung passen. **Nur Rust** zählt Läufe, die ohne diesen Fallback abgeschlossen wurden.

| Projekt | Aufgezeichnete Übereinstimmungen | Nur Rust | Fallback zum Original |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier lieferte byte-identische Ausgabe. ESLint stimmte bei stdout, stderr und Exit-Codes überein. Das finale json-server-Binary beantwortete alle 514 aufgezeichneten HTTP-Anfragen ohne Node.

Ein geänderter Post-Titel lieferte weiterhin 200, und das Replay markierte den Body in Zeile 4, Spalte 17. [Das gescheiterte Replay und die Behebung ansehen](https://rustanything.ai/verify#replay).

**Die Geschwindigkeit hängt von der Last ab.** Die Prettier-CLI brauchte 0.20 s statt 3.63 s für 59 Repository-Dateien (**18×**). Der Großteil dieses Gewinns kam daher, dass der Node-Start entfiel. In einem separaten, aufgewärmten Benchmark über 2,360 Dateien lag der mediane Gewinn pro Datei bei etwa **7×**. Mit 50 Verbindungen beantwortete json-server in einem Lauf 115,000 statt 19,700 `GET /posts`-Anfragen pro Sekunde.

| Bibliothek | Übereinstimmend / aufgezeichnet | Was die Läufe zeigten |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Die übrigen 467 Aufrufe hatten undefiniertes C-Verhalten. Der Treiber übersprang sie und zählte sie bei den bestandenen mit. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | Unscharfe Suche über 50,000 Strings war auf allen Kernen **32×** schneller, auf einem Kern 5.3×. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | Das Parsen eines Stapels von 100,000 Strings war auf allen Kernen **18×** schneller, 3.4× einschließlich der ersten Übertragung. |
| [Three-rs math](case-studies.md#three-rs) von [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Auf einem Apple M4 schlug das eigene Rust-Binding JS in 0/15 Zeitmessungspaaren bei einer Kurve pro Aufruf, in 2/15 bei 20 und in 14/15 bei 50. [Alle 150 Paare](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Weitere 964 zurückgehaltene Eingaben stimmten überein. Eine Zahlenmaske war pro Aufruf **7.6×** schneller. Ein Telefonmuster (0.52×) und `parseDate` (0.72×) waren langsamer als JavaScript. |

Mit `bench` misst du die Kosten für das Überqueren der Sprachgrenze. Bei kleinen Funktionen kann das Bündeln von Aufrufen wichtiger sein als die Geschwindigkeit eines einzelnen Aufrufs. [Vollständige Läufe, Befehle und Grenzen](real-world.md)

## So funktioniert es

Für eine einzelne Einheit erzeugt `bridge` das Rust-Crate und seine Bindings. Führe `record` gegen das Original aus, implementiere `src/port.rs` und führe dann `build`, `diff` und `gate` aus. Mit `bench` prüfst du, ob die Aufrufer wirklich profitieren. [Die Befehle der Reihe nach ansehen](how-it-works.md#the-loop).

<details>
<summary>Migrations-Checkliste</summary>

1. **Zuerst das Original aufzeichnen.** Beginne mit Integrationstests, Golden Files oder bereinigten Beispielen echter Anfragen. Nutze `record --from-tests`, wo unterstützt. Nimm Fehler und [beobachtbare Nebenwirkungen](how-it-works.md#what-a-call-is-compared-on) mit auf.
2. **Ein Stück nach dem anderen verschieben.** Wähle ein Modul und seine Endpunkte, die du unabhängig zurückrollen kannst. Lass beide Versionen laufen. Wo unterstützt, vergleicht `shadow` Aufrufe, während das Original noch antwortet.
3. **Die Schnittstelle explizit machen.** Nutze Sprach-Bindings, eine C-ABI oder ein gemeinsames Schema für Anfragen und Antworten. Mit [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) prüfst du die Aufzeichnung des Originals und spielst dieselben Fälle über die gebauten Rust-Bindings ab.
4. **Wiederholbare Änderungen automatisieren.** Für wiederkehrende Änderungen wie das Umbenennen von Symbolen prüfst du ein deterministisches Skript einmal, testest es an Fixtures und spielst seine Ausgabe in der CI erneut ab. [Projektregeln](how-it-works.md#port-rules) leiten Agenten. Tests erzwingen das Verhalten.
5. **Entscheiden, wann KI zum Einsatz kommt.** Lass einen Generator die Bindings übernehmen. Bitte einen Agenten, unbekannten Code zu entwerfen oder Grenzfälle vorzuschlagen, wenn das hilft. Du kannst die Portierung selbst schreiben und jede Prüfung ohne Modell ausführen.
6. **Vor dem Rollout prüfen.** Lass einen Menschen generierten Code, unerklärte Abweichungen und vorgeschlagene Ausnahmen prüfen. Bei einem Dienst [teste den Rollback](rollout.md#exercise-the-kill-switch-before-anything-moves), dann leite über deinen Proxy einen kleinen Teil des Verkehrs an Rust und vergleiche die Ergebnisse.
7. **Ein Abschaltdatum festlegen.** Benenne die verantwortliche Person und einigt euch, welche Belege nötig sind, um den alten Pfad zu löschen. Prüfe echten Verkehr, löse verbleibende Fallbacks auf und bestätige den Rollback-Plan vor der Umstellung.

**Eine bestehende Portierung aktualisieren?** Wenn das letzte gate nur die Anzahl der Einträge in `known-diffs.jsonl` gespeichert hat, prüfe diese Einträge einmal. Wenn du sie weiterhin akzeptierst, führe `gate` erneut mit dem ausgegebenen `--accept-known-diffs N` aus. Wer eine geprüfte Ausnahme ersetzt, braucht jetzt eine neue Prüfung, auch wenn die Anzahl gleich bleibt.

</details>

### Ganze Apps

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Echte Anfragen aufzeichnen, Einheiten nach Rust verschieben und vor dem Entfernen des Originals auf verbleibende Fallbacks prüfen">
  </picture>
</p>

**Du hast nur den Original-Server?** [Zeichne lokalen HTTP-Verkehr auf](whole-apps.md#capture-http-traffic-from-one-server), bevor du Rust schreibst. Das erfasst Zeiten, Statuscodes und Body-Größen. Füge `--save-cases` nur bei synthetischen Testdaten hinzu, um Anfragen und Antworten im Klartext für das Replay zu speichern.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Für eine CLI oder einen Server erfasst `app record` echte Interaktionen. Nimm die Nebenwirkungen mit auf, die dir wichtig sind, etwa [Webhooks, Mail oder Datenbankänderungen](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` lässt Rust einige Anfragen bearbeiten und leitet den Rest weiter. Mit `app replay` verfolgst du Übereinstimmungen und Fallbacks, während du jede Route migrierst.

Führe `rust-anything obligations . --check` aus, um Lücken zu finden und vorgeschlagene Ausnahmen zu prüfen. Sobald das Replay ohne Fallbacks besteht und jede Einheit ihr gate besteht, kann `app lift` eine eigenständige Rust-App erzeugen. [Leitfaden für ganze Apps](whole-apps.md) · [Rollout und Rollback](rollout.md) · [Grenzen der Verifikation](how-it-works.md#what-it-cant-catch)

## Fallstudien

- **[Three-rs](case-studies.md#three-rs)**: eine Rust-Portierung von Three.js, deren Lichter sich doppelt so schnell bewegten. Vier CPU-Lasten wurden abgespielt und stimmten überein; eine absichtlich eingebaute Abkürzung bestand 4,308 Prüfungen, bis 504 neue Eingaben sie aufdeckten.
- **[Wie Anthropic es gemacht hat](case-studies.md#how-anthropic-did-it)**: das Modell einmal ausführen, seine Ausgabe an beide Versionen abspielen. Etwa 70 % weniger CPU pro Anfrage, nachdem die Messages API nach Rust umgezogen war.
- **[Wie Shopify es gemacht hat](case-studies.md#how-shopify-did-it)**: der Storefront Renderer, von Ruby nach Rust in etwa 90 Tagen, mit gespeicherten Beispielen, die jede Änderung beurteilten. Halbe CPU-Last und halbe mediane Antwortzeit.

## Sprachen

| Sprache | Status | Geprüft an |
| --- | --- | --- |
| TypeScript/JavaScript | Verifiziert | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Verifiziert | `colorsys` aus CPython (2,400/2,400 Fälle) |
| Go | Verifiziert | `path` aus Go (2,642/2,642) |
| Ruby | Verifiziert | `shellwords` aus Ruby 3.3 (1,617/1,617) |
| Java | Verifiziert | JDK 21 hinter einer Fassade (4,492/4,492) |
| C | Verifiziert | libavutil aus ffmpeg, glibc |
| C# | Verifiziert | Google.Protobuf (2,941/2,941) |
| PHP | Verifiziert | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Getestet | Fixtures dieses Repositorys; Android auf einem Fernseher, 279 von 291 Fällen stimmten überein, 12 noch nicht untersucht |
| PowerShell | Getestet | Fixtures dieses Repositorys |
| Swift | Getestet | Fixtures dieses Repositorys |

**Verifiziert** heißt: durchgehend portiert, an echtem Code, den jemand anderes geschrieben hat; **Getestet** heißt: durch die Tests dieses Repositorys an Fixtures abgedeckt. Jeder Lauf, mit Datum und Prüfweise: [STATUS.md](STATUS.md).

## Befehle

<details>
<summary>Befehlsreferenz anzeigen</summary>

| Befehl | Was er tut |
| --- | --- |
| `rust-anything go -- <workload>` | Eine Last profilieren und eine Portierung vorbereiten. Mit `--agent` führt ein Agent sie durch Verifikation und Benchmark. |
| `rust-anything worth-it <repo> -- <workload>` | Lohnt sich eine Portierung? Die gemessene Obergrenze, die beste Funktion zum Portieren und grobe Token-Kosten (`--target 1.5`) |
| `rust-anything projects <folder>` | Listet die Projekte in einem Ordner auf: Sprache, wie viele Einheiten portierbar aussehen und gespeicherte `worth-it`-Ergebnisse (`--results`). Liest nur und führt keinen Projektcode aus |
| `rust-anything analyze <repo>` | Priorisierter Migrationsplan: Einheiten, Bereitschaft, Risiken, Abhängigkeiten |
| `rust-anything profile <repo> -- <workload>` | Was unter echter Last heiß ist, und was portiert oder gebündelt werden sollte |
| `rust-anything bridge <repo> <unit>` | Rust-Crate mit Bindings für eine Einheit, Stubs in `src/port.rs` |
| `rust-anything record <crate>` | Aufzeichnen, was das Original zurückgibt, wirft und ausgibt (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Jeder Zustand, den eine Klasse erreicht, jeweils über die kürzeste Aufruffolge (`--dot` zeichnet den Graphen) |
| `rust-anything diff <crate>` | Die Portierung mit der Aufzeichnung vergleichen und Abweichungen zeigen |
| `rust-anything bench <crate> --batch-sweep <function>` | Für einen generierten JS/TS-N-API-Batch die kleinste getestete Größe finden, die JS dauerhaft schlägt. [Methode und Grenzen](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Original und Rust auf den aufgezeichneten Fällen messen, Brücke inklusive; nennt Load Average und Node-Version und warnt, wenn eines davon abweicht |
| `rust-anything fuzz <crate>` | Frische Eingaben durch beide Seiten: was die Aufzeichnung nicht abgedeckt hat |
| `rust-anything gate <crate>` | Aufzeichnung, Verhalten, Build, Tests und Review-Entscheidungen prüfen |
| `rust-anything selftest` | Legt falsche Portierungen in einem Testordner an und prüft, dass `diff` und `gate` jede ablehnen |
| `rust-anything enable` / `disable <crate>` | Aufrufer auf Rust umschalten, oder zurück |
| `rust-anything report <crate>` | `REPORT.md` und eine Karte für einen Pull Request |
| `rust-anything contract` | Die [Aufzeichnung des Originals und die gebaute Brücke](how-it-works.md#check-one-boundary-in-two-jobs) unabhängig voneinander prüfen |
| `rust-anything app inspect` | [Offline-HTTP-Traces](whole-apps.md#inspect-a-capture-offline) nach Status, Methode und Latenz filtern |
| `rust-anything app shadow-replay` | [Aufgezeichnete Abhängigkeitsaufrufe abspielen](shadow-replay.md), der Reihe nach, und die erste Abweichung finden. |
| `rust-anything app client-check` | [Client-Verhalten prüfen](shadow-replay.md#check-a-client-port), gegen sieben Offline-Testpläne. |
| `rust-anything app shadow` | [Jede N-te Leseanfrage einer Route](whole-apps.md#shadow-live-traffic) vergleichen, während das Original antwortet |
| `rust-anything app capture` | Einen lokalen Server mitschneiden und optional HTTP-Fälle für das Replay speichern |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Eine ganze CLI oder einen ganzen Server portieren |
| `rust-anything app handoff <repo> --build <binary>` | Prüft, ob Original und Port die Dateien des jeweils anderen lesen können, vor einem Rollout und für ein Rollback (CLIs) |
| `rust-anything obligations <repo>` | Was das Original anbietet, und mit `--check`, was `app lift` noch blockiert |
| `rust-anything result <id>` | Liest einen Teil eines Ergebnisses, das zu groß ist, um es ganz auszugeben (`--detail summary` oder `auto` bewahrt es auf), per JSON Pointer, `--match` und seitenweise |
| `rust-anything rules <repo> --add "<rule>"` | Verhalten, das du korrigiert hast, von jeder späteren Portierung beibehalten |
| `rust-anything map <repo>` | Jede Einheit, ihr Crate, ihre Fälle und der letzte Diff |
| `rust-anything drift <crate>` | Fragt das Original erneut nach jeder aufgezeichneten Eingabe und zeigt jede geänderte Antwort: alt, neu und welche der Port liefert |
| `rust-anything cases <crate>` | Pro Funktion: Fälle, Anteil mit Fehlern, häufigste Fehler; `--stats` ergänzt Wertarten pro Argument und Ergebnis; `--minimize` listet Fälle, die nichts Neues hinzufügen |
| `rust-anything log <repo>` | Jedes Ein- oder Ausschalten, jedes wire-, lift- und gate-Ergebnis, aus `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Installation für Agenten, Laufzeiten prüfen, MCP-Server |

</details>

## Sicherheit und Datenschutz

Die Aufzeichnung führt den echten Code des Originals aus. Arbeite an einer Kopie und richte einen Server auf eine Testdatenbank.
`record --sandbox` und `app record --sandbox` führen ihn ohne Netzwerk, mit schreibgeschütztem Repository
und mit CPU-Limit aus (sandbox-exec unter macOS, bubblewrap unter Linux; `doctor` prüft, ob es vorhanden ist). Unter macOS gibt es
kein Speicherlimit, und der Linux-Weg ist noch nicht gelaufen (siehe [STATUS](STATUS.md)).

rust-anything läuft auf deinem Rechner. Die CLI, ihr lokaler MCP-Server und der mitgelieferte Skill senden nichts von deinem Code, deinen Aufzeichnungen oder Ergebnissen irgendwohin, sammeln keine Telemetrie und brauchen kein Konto. Ins Netz geht nur, was du oder dein Agent ausführen: Cargo, die Paketmanager, die dein Original braucht, und die RustSec-Datenbank, wenn `gate` `cargo deny` oder `cargo audit` ausführt. Details: [Datenschutz](privacy.md).

## Beratung

Du überträgst eine Codebasis nach Rust? Ich biete Beratung für Rust-Migrationen an: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Sponsoren

<p align="center">
  Made in Türkiye 🇹🇷 von <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything ist kostenlos und Open Source. Wenn es dir bei der Arbeit hilft, hält dein Sponsoring es am Laufen.
</p>

<p align="center"><sub>Deine Sicherheit geht vor: Sponsoren bekommen hier ein Logo und einen Link sowie eine Erwähnung in den sozialen Medien. Keine bezahlten Empfehlungen und keine Einrichtungsanleitungen für Wiederverkäufer von KI-APIs Dritter, damit nichts hier deinen Code, deine Schlüssel oder deine Daten irgendwohin lenkt, wo du sie nicht haben willst.</sub></p>

<p align="center"><sub><b>Es gibt keinen Rust-Anything-Coin oder -Token.</b> Wer einen anbietet oder verkauft, hat nichts mit diesem Projekt oder mit mir zu tun. Vertraue also nichts Zwielichtigem, das diese Namen benutzt.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Unternehmenssponsor: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Unternehmenssponsor: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Sponsoren: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Sponsor_werden-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Sponsor werden"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Sponsoring als Unternehmen oder etwas anderes? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Lizenz

Lizenziert unter [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Portierungen und generierter Code in deinem Repository gehören dir.

Sofern du nicht ausdrücklich etwas anderes angibst, steht jeder Beitrag, den du absichtlich zur Aufnahme in rust-anything einreichst, unter der MIT-Lizenz, ohne zusätzliche Bedingungen.

## Community

### Mitmachen

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Tägliches Rust-Ranking auf Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Wöchentliches Rust-Ranking auf Trendshift" width="250" height="55"/></a>
</p>

Fragen und Ideen auf [Discord](https://discord.gg/FXhUEA8eBR). Bugs und Wünsche in den [Issues](https://github.com/erkamyaman/rust-anything/issues).

Jede Person, die beiträgt, bekommt ein Abzeichen und Share-Karten in ihrer eigenen Sprache: [finde deine](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Kein Krypto-Token

Rust Anything hat keinen Coin und keinen Token und wird nie einen haben. Ein Token, der seinen oder meinen Namen nutzt, gehört nicht uns, nimmt kein Geld für dieses Projekt ein und wird nicht unterstützt. Bitte kauf ihn nicht.
