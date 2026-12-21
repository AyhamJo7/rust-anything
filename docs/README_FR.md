<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Le crabe de Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Vérifiez un portage en Rust par rapport au programme qu'il remplace.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="Version sur crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="Version sur npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="Étoiles GitHub"></a>
<a href="#licence"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="Licence MIT"></a>
</p>

Rust Anything enregistre ce que fait un programme, rejoue les mêmes entrées contre Rust et vous montre où les deux diffèrent. Lancez-le en local, avec ou sans agent de code. Ni compte ni télémétrie.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
La CLI gratuite et open source. Enregistrez l'original, rejouez-le contre Rust, validez le résultat avec gate.<br>
<a href="#installation">Installer</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust en vaut-il la peine ? Une fourchette d'accélération réaliste et le coût en tokens de chaque plan, plus 52 skills de migration.<br>
<a href="https://rustanything.ai/pro">Voir Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
L'application Mac. Évaluez un projet, puis portez une fonction, une CLI ou un serveur HTTP.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Télécharger pour Mac</a>
</td>
</tr>
</table>

[Installation](#installation) · [Rust en vaut-il la peine ?](#rust-en-vaut-il-la-peine-) · [Essayer](#essayer) · [Résultats](#résultats) · [Langages](#langages) · [Commandes](#commandes) · [Confidentialité](#sécurité-et-confidentialité) · [Documentation](https://rustanything.ai/) · [Traductions](translations.md)

## Installation

Avec Cargo installé, lancez ces commandes une par une dans un projet de confiance.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` vérifie vos outils. S'il signale seulement qu'il manque la configuration de l'agent, vous pouvez quand même lancer `analyze` et essayer l'exemple ci-dessous. `analyze` [classe les candidats selon leurs dépendances à l'exécution](how-it-works.md#reading-a-recommendation) et signale les risques sans utiliser de modèle ni modifier votre code.

[npm, Homebrew, Scoop, Debian et Nix](install.md) · [Connecter votre agent de code](install.md#agents) · [Documentation](https://rustanything.ai/) · [Référence pour les agents](https://rustanything.ai/llms.txt)

## Rust en vaut-il la peine ?

Avant de porter quoi que ce soit, mesurez une exécution réelle. `worth-it` la profile et répond à partir du plafond : le gain maximal de toute l'exécution si une fonction ne prenait plus aucun temps.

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

Quand même le portage de tout le code propre au projet ne pourrait pas atteindre l'objectif, il répond **keep the original** (gardez l'original). Le coût en tokens est calculé à partir de 32 portages par agent que nous avons enregistrés. [Comment la réponse est calculée](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) transforme la même mesure en une fourchette d'accélération réaliste, avec le coût en tokens et le taux de réussite de chaque plan, à partir de portages enregistrés. Seuls des références, des nombres et des noms de paquets publics sont envoyés ; les noms de fonctions et de fichiers restent sur votre ordinateur. [Rustify](https://github.com/erkamyaman/rustify) fait les deux depuis sa page Assess.

Guides (en anglais): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Réécrire étape par étape](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Coût et accélération](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Comparaison avec PyO3, napi-rs, Hurl et d’autres](https://rustanything.ai/docs/compare/overview)

## Essayer

### Un portage peut-il s'en tirer en mémorisant les réponses ?

Avec Node.js 22.6+, Rust, Cargo, rustfmt et Clippy, lancez cette expérience intégrée. Elle crée un projet temporaire.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Lors de notre exécution avec la v6.1.0, le premier portage a copié **35 valeurs enregistrées** dans son code source. gate l'a détecté. Le portage correct est passé. [Examiner le test](../tests/selftest.rs).

### Repérer une erreur dans votre propre portage

Une fonction TypeScript vérifie si une chaîne contient `@`. Le premier portage en Rust utilise `starts_with`. Il compile et rejette correctement `"plain"`, mais rate `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Changez une ligne et rejouez **le même enregistrement**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Lancez l'exemple depuis zéro](examples/first-port.md) sans agent. Les extraits ci-dessus montrent les deux appels enregistrés et les 100 comparaisons supplémentaires d'une exécution de gate.

**Ce que signifie un succès.** `diff` compare le portage à l'enregistrement selon les règles choisies. Un `gate` réussi signifie que le portage a passé les contrôles configurés de comportement, de qualité de build et de tests. Quand c'est pris en charge, `gate` essaie aussi de nouvelles entrées. Consultez dans le rapport les [différences acceptées, les échecs connus et les entrées ignorées](how-it-works.md#what-loosens-a-verdict). En cas de succès, sa première ligne indique ce que ces tests n'ont pas montré, par exemple un chemin d'erreur qu'aucun appel enregistré n'a atteint. Les entrées non testées peuvent encore se comporter différemment.

[Vérifiez ce que l'enregistrement a manqué](verification-confidence.md) avec `rust-anything coverage rust/check-rs`. Lancez `rust-anything confidence rust/check-rs` pour examiner les preuves.

Pour votre propre projet, `rust-anything setup` connecte votre agent. Si vous mesurez avec `node bench.mjs`, par exemple, `rust-anything go -- node bench.mjs` profile cette charge de travail et prépare une tâche de portage. Ajoutez `--agent codex` avant `--` pour [lancer le flux complet](how-it-works.md#the-loop), qui peut basculer les appels vers Rust sur les projets pris en charge.

## Par où commencer ?

| Votre question | Première étape |
| --- | --- |
| Rust en vaut-il la peine pour mon projet ? | Lancez `rust-anything worth-it . -- <your workload>`. Il mesure une exécution réelle et indique quand garder l'original. |
| Quel module déplacer en premier ? | [Lisez le plan de migration](how-it-works.md#reading-a-recommendation) produit par `rust-anything analyze .`. |
| Puis-je commencer avant d'écrire du Rust ? | [Capturez le trafic HTTP local](#applications-entières). N'enregistrez des requêtes et réponses complètes qu'avec des données synthétiques. |
| Les deux serveurs ont renvoyé 200. La réponse a-t-elle changé ? | [Voyez un titre modifié échouer au replay](https://rustanything.ai/verify#replay), puis [lancez la même vérification](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Quelle part tourne encore sur l'original ? | [Comparez les correspondances et les fallbacks](#résultats) avant de le retirer. |
| Rust accélérera-t-il une boucle serrée ? | [Mesurez le coût du passage de la frontière entre langages](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Pourquoi

Les deux appels ci-dessus ont exécuté chaque ligne de la fonction TypeScript. Remplacez `"a@b"` par `"@ab"` et le mauvais portage passe les deux cas avec la même couverture de lignes. Le plus difficile dans une migration est de décider **quel comportement doit rester identique** et de choisir des entrées qui détecteront un changement.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/fr-dark.svg">
    <img src="assets/how-it-works/fr-light.svg" width="880" alt="Analyser le projet, enregistrer l'original, porter une unité et vérifier le résultat">
  </picture>
</p>

## Résultats

Une porte d'entrée en Rust peut renvoyer une requête au programme original. Cette requête peut quand même correspondre à l'enregistrement. **Rust seul** compte les exécutions terminées sans ce fallback.

| Projet | Correspondances enregistrées | Rust seul | Fallback vers l'original |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier a produit une sortie identique octet pour octet. ESLint a correspondu sur stdout, stderr et les codes de sortie. Le binaire json-server final a servi les 514 requêtes HTTP enregistrées sans Node.

Un titre de post modifié renvoyait toujours 200, et le replay a signalé le corps à la ligne 4, colonne 17. [Voir le replay en échec et la correction](https://rustanything.ai/verify#replay).

**La vitesse dépend de la charge de travail.** La CLI Prettier a pris 0.20 s contre 3.63 s sur 59 fichiers du dépôt (**18×**). L'essentiel de ce gain vient du démarrage de Node évité. Dans un benchmark séparé, à chaud, sur 2,360 fichiers, l'accélération médiane par fichier était d'environ **7×**. Avec 50 connexions, json-server a servi 115,000 contre 19,700 requêtes `GET /posts` par seconde lors d'une exécution.

| Bibliothèque | Correspondances / enregistrés | Ce que les exécutions ont montré |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Les 467 appels restants avaient un comportement C indéfini. Le pilote les a ignorés et les a inclus dans son nombre de réussites. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | La recherche floue sur 50,000 chaînes était **32×** plus rapide sur tous les cœurs et 5.3× sur un seul. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | L'analyse d'un lot de 100,000 chaînes était **18×** plus rapide sur tous les cœurs, 3.4× en comptant le transfert initial. |
| [Three-rs math](case-studies.md#three-rs) par [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Sur un Apple M4, le binding Rust sur mesure a battu JS dans 0/15 paires de mesures à une courbe par appel, 2/15 à 20 et 14/15 à 50. [Les 150 paires](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | 964 autres entrées mises de côté ont correspondu. Un masque numérique était **7.6×** plus rapide par appel. Un motif de téléphone (0.52×) et `parseDate` (0.72×) étaient plus lents que JavaScript. |

Utilisez `bench` pour mesurer le coût du passage de la frontière entre langages. Pour de petites fonctions, regrouper les appels peut compter davantage que la vitesse d'un seul appel. [Exécutions complètes, commandes et limites](real-world.md)

## Comment ça marche

Pour une seule unité, `bridge` crée le crate Rust et ses bindings. Lancez `record` contre l'original, implémentez `src/port.rs`, puis lancez `build`, `diff` et `gate`. Utilisez `bench` pour vérifier si les appelants en profitent vraiment. [Voir les commandes dans l'ordre](how-it-works.md#the-loop).

<details>
<summary>Liste de contrôle de la migration</summary>

1. **Enregistrez d'abord l'original.** Commencez par des tests d'intégration, des fichiers golden ou des exemples nettoyés de vraies requêtes. Utilisez `record --from-tests` quand c'est pris en charge. Incluez les échecs et les [effets de bord observables](how-it-works.md#what-a-call-is-compared-on).
2. **Déplacez une tranche à la fois.** Choisissez un module et ses endpoints que vous pouvez annuler indépendamment. Gardez les deux versions en service. Quand c'est pris en charge, `shadow` compare les appels pendant que l'original répond encore.
3. **Rendez l'interface explicite.** Utilisez des bindings de langage, une ABI C ou un schéma partagé de requêtes et réponses. Utilisez [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) pour vérifier l'enregistrement de l'original et rejouer les mêmes cas via les bindings Rust compilés.
4. **Automatisez les modifications répétables.** Pour des changements récurrents comme le renommage de symboles, relisez une fois un script déterministe, testez-le sur des fixtures et rejouez sa sortie en CI. Les [règles du projet](how-it-works.md#port-rules) guident les agents. Les tests imposent le comportement.
5. **Choisissez quand utiliser l'IA.** Laissez un générateur s'occuper des bindings. Demandez à un agent d'ébaucher du code peu familier ou de suggérer des cas limites quand cela aide. Vous pouvez écrire le portage et lancer chaque contrôle sans modèle.
6. **Relisez avant le déploiement.** Faites relire par une personne le code généré, les différences inexpliquées et les exceptions proposées. Pour un service, [testez le retour arrière](rollout.md#exercise-the-kill-switch-before-anything-moves), puis utilisez votre proxy pour envoyer une petite part du trafic vers Rust et comparer les résultats.
7. **Fixez une date de retrait.** Désignez le responsable et mettez-vous d'accord sur les preuves nécessaires pour supprimer l'ancien chemin. Vérifiez le trafic réel, résolvez les fallbacks restants et confirmez le plan de retour arrière avant la bascule.

**Vous mettez à jour un portage existant ?** Si le dernier gate n'a enregistré que le nombre d'entrées de `known-diffs.jsonl`, relisez ces entrées une fois. Si vous les acceptez toujours, relancez `gate` avec le `--accept-known-diffs N` qu'il affiche. Remplacer une exception relue exige désormais une nouvelle relecture, même si le nombre reste le même.

</details>

### Applications entières

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Enregistrer de vraies requêtes, déplacer des unités vers Rust et vérifier qu'il ne reste plus de fallbacks avant de retirer l'original">
  </picture>
</p>

**Vous n'avez que le serveur original ?** [Capturez le trafic HTTP local](whole-apps.md#capture-http-traffic-from-one-server) avant d'écrire du Rust. Cela enregistre les temps, les codes de statut et la taille des corps. Ajoutez `--save-cases` uniquement avec des données de test synthétiques pour enregistrer requêtes et réponses en clair pour le replay.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Pour une CLI ou un serveur, `app record` capture de vraies interactions. Incluez les effets de bord qui vous importent, comme les [webhooks, les e-mails ou les changements en base de données](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` laisse Rust traiter certaines requêtes et transmet le reste. Utilisez `app replay` pour suivre à la fois les correspondances et les fallbacks pendant que vous migrez chaque route.

Lancez `rust-anything obligations . --check` pour trouver les lacunes et relire les dérogations proposées. Une fois que le replay passe avec zéro fallback et que chaque unité passe son gate, `app lift` peut produire une application Rust autonome. [Guide des applications entières](whole-apps.md) · [Déploiement et retour arrière](rollout.md) · [Limites de la vérification](how-it-works.md#what-it-cant-catch)

## Études de cas

- **[Three-rs](case-studies.md#three-rs)** : un portage de Three.js en Rust dont les lumières bougeaient deux fois trop vite. Quatre charges CPU ont été rejouées et ont correspondu ; un raccourci piégé a passé 4,308 contrôles jusqu'à ce que 504 nouvelles entrées le détectent.
- **[Comment Anthropic l'a fait](case-studies.md#how-anthropic-did-it)** : exécuter le modèle une fois, rejouer sa sortie vers les deux versions. Environ 70 % de CPU en moins par requête après le passage de la Messages API à Rust.
- **[Comment Shopify l'a fait](case-studies.md#how-shopify-did-it)** : le Storefront Renderer, de Ruby à Rust en environ 90 jours, avec des exemples enregistrés jugeant chaque changement. Moitié moins de CPU et un temps de réponse médian divisé par deux.

## Langages

| Langage | Statut | Contrôlé sur |
| --- | --- | --- |
| TypeScript/JavaScript | Vérifié | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Vérifié | `colorsys` de CPython (2,400/2,400 cas) |
| Go | Vérifié | `path` de Go (2,642/2,642) |
| Ruby | Vérifié | `shellwords` de Ruby 3.3 (1,617/1,617) |
| Java | Vérifié | JDK 21 derrière une façade (4,492/4,492) |
| C | Vérifié | libavutil de ffmpeg, glibc |
| C# | Vérifié | Google.Protobuf (2,941/2,941) |
| PHP | Vérifié | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Testé | les fixtures de ce dépôt ; Android sur un téléviseur, 279 cas sur 291 identiques, 12 pas encore examinés |
| PowerShell | Testé | les fixtures de ce dépôt |
| Swift | Testé | les fixtures de ce dépôt |

**Vérifié** signifie porté de bout en bout sur du vrai code écrit par quelqu'un d'autre ; **Testé** signifie couvert par les tests de ce dépôt sur des fixtures. Chaque exécution, avec les dates et la façon dont elle a été vérifiée : [STATUS.md](STATUS.md).

## Commandes

<details>
<summary>Afficher la référence des commandes</summary>

| Commande | Ce qu'elle fait |
| --- | --- |
| `rust-anything go -- <workload>` | Profiler une charge de travail et préparer un portage. Ajoutez `--agent` pour qu'un agent le mène jusqu'à la vérification et au benchmark. |
| `rust-anything worth-it <repo> -- <workload>` | Un portage en vaut-il la peine ? Le plafond mesuré, la meilleure fonction à porter et un coût approximatif en tokens (`--target 1.5`) |
| `rust-anything projects <folder>` | Liste les projets d'un dossier : leur langage, le nombre d'unités qui semblent portables et les résultats `worth-it` enregistrés (`--results`). Lecture seule : aucun code des projets n'est exécuté |
| `rust-anything analyze <repo>` | Plan de migration classé : unités, maturité, risques, dépendances |
| `rust-anything profile <repo> -- <workload>` | Ce qui est chaud sous une vraie charge, et ce qu'il faut porter ou regrouper |
| `rust-anything bridge <repo> <unit>` | Crate Rust avec bindings pour une unité, stubs dans `src/port.rs` |
| `rust-anything record <crate>` | Enregistrer ce que l'original renvoie, lève et affiche (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Chaque état qu'atteint une classe, chacun par sa plus courte séquence d'appels (`--dot` dessine le graphe) |
| `rust-anything diff <crate>` | Comparer le portage à l'enregistrement et montrer les différences |
| `rust-anything bench <crate> --batch-sweep <function>` | Pour un lot N-API JS/TS généré, trouver la plus petite taille testée qui bat JS de façon durable. [Méthode et limites](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Chronométrer l'original et Rust sur les cas enregistrés, pont compris ; indique la charge moyenne et la version de Node et avertit si l'une ou l'autre ne convient pas |
| `rust-anything fuzz <crate>` | De nouvelles entrées des deux côtés : ce que l'enregistrement n'a pas couvert |
| `rust-anything gate <crate>` | Vérifier l'enregistrement, le comportement, le build, les tests et les décisions de relecture |
| `rust-anything selftest` | Place de mauvais portages dans un dossier temporaire et vérifie que `diff` et `gate` refusent chacun |
| `rust-anything enable` / `disable <crate>` | Basculer les appelants vers Rust, ou revenir en arrière |
| `rust-anything report <crate>` | `REPORT.md` et une carte pour une pull request |
| `rust-anything contract` | Vérifier séparément l'[enregistrement de l'original et le pont compilé](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | Filtrer des [traces HTTP hors ligne](whole-apps.md#inspect-a-capture-offline) par statut, méthode et latence |
| `rust-anything app shadow-replay` | [Rejouer dans l'ordre les appels enregistrés aux dépendances](shadow-replay.md) et localiser le premier écart. |
| `rust-anything app client-check` | [Vérifier le comportement d'un client](shadow-replay.md#check-a-client-port) face à sept plans de test hors ligne. |
| `rust-anything app shadow` | Comparer [chaque N-ième requête de lecture d'une route](whole-apps.md#shadow-live-traffic) pendant que l'original répond |
| `rust-anything app capture` | Tracer un serveur local et, en option, enregistrer des cas HTTP pour le replay |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Porter une CLI ou un serveur entier |
| `rust-anything app handoff <repo> --build <binary>` | Vérifie que l'original et le port lisent les fichiers l'un de l'autre, avant un déploiement et pour un retour en arrière (CLI) |
| `rust-anything obligations <repo>` | Ce que l'original offre et, avec `--check`, ce qui bloque encore `app lift` |
| `rust-anything result <id>` | Lire une partie d'un résultat trop gros pour être donné en entier (`--detail summary` ou `auto` le conserve), par JSON pointer, `--match` et pages |
| `rust-anything rules <repo> --add "<rule>"` | Un comportement que vous avez corrigé, conservé par chaque portage ultérieur |
| `rust-anything map <repo>` | Chaque unité, son crate, ses cas et le dernier diff |
| `rust-anything drift <crate>` | Repose à l'original chaque entrée enregistrée et montre chaque réponse qui a changé : l'ancienne, la nouvelle et celle que donne le port |
| `rust-anything cases <crate>` | Par fonction : cas, part ayant levé une erreur, erreurs principales ; `--stats` ajoute les types de valeurs par argument et résultat ; `--minimize` liste les cas qui n'apportent rien de nouveau |
| `rust-anything log <repo>` | Chaque activation ou désactivation, chaque résultat de wire, lift et gate, depuis `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Installation pour les agents, vérification des environnements d'exécution, serveur MCP |

</details>

## Sécurité et confidentialité

L'enregistrement exécute le vrai code de l'original. Travaillez sur une copie et pointez un serveur vers une base de données de test.
`record --sandbox` et `app record --sandbox` l'exécutent sans réseau, avec le dépôt en lecture seule
et une limite de CPU (sandbox-exec sur macOS, bubblewrap sur Linux ; `doctor` vérifie sa présence). Il n'y a pas de
limite de mémoire sur macOS, et le chemin Linux n'a pas encore été exécuté (voir [STATUS](STATUS.md)).

rust-anything s'exécute sur votre machine. La CLI, son serveur MCP local et la skill fournie n'envoient rien de votre code, de vos enregistrements ni de vos résultats, ne collectent aucune télémétrie et ne demandent aucun compte. Ce qui atteint le réseau, c'est ce que vous ou votre agent lancez : Cargo, les gestionnaires de paquets dont votre original a besoin, et la base RustSec quand `gate` lance `cargo deny` ou `cargo audit`. Détails : [Confidentialité](privacy.md).

## Conseil

Vous migrez une base de code vers Rust ? Je propose du conseil pour les migrations vers Rust : [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Sponsors

<p align="center">
  Fait en Türkiye 🇹🇷 par <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X : <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything est gratuit et open source. S'il vous aide dans votre travail, votre parrainage le fait avancer.
</p>

<p align="center"><sub>Votre sécurité passe en premier : les sponsors obtiennent ici un logo et un lien, ainsi qu'une mention sur les réseaux sociaux. Pas de recommandations payées ni de guides de configuration pour des revendeurs tiers d'API d'IA, donc rien ici n'oriente votre code, vos clés ou vos données vers un endroit que vous n'avez pas choisi.</sub></p>

<p align="center"><sub><b>Il n'existe aucun coin ni token Rust Anything.</b> Quiconque en propose ou en vend un n'a aucun lien avec ce projet ni avec moi : ne faites confiance à rien de louche qui utilise ces noms.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Sponsor entreprise : CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Sponsor entreprise : HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Sponsors : Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Devenir_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Devenir sponsor"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Parrainage en tant qu'entreprise, ou autre chose ? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Licence

Sous licence [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Les portages et le code généré dans votre dépôt vous appartiennent.

Sauf mention contraire explicite de votre part, toute contribution que vous soumettez intentionnellement pour inclusion dans rust-anything est placée sous licence MIT, sans conditions supplémentaires.

## Communauté

### Participer

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Classement Rust du jour sur Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Classement Rust de la semaine sur Trendshift" width="250" height="55"/></a>
</p>

Questions et idées sur [Discord](https://discord.gg/FXhUEA8eBR). Bugs et demandes dans les [issues](https://github.com/erkamyaman/rust-anything/issues).

Chaque contributeur reçoit un badge et des cartes à partager dans sa propre langue : [trouvez la vôtre](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Aucun token crypto

Rust Anything n'a aucun coin ni token et n'en aura jamais. Un token qui utilise son nom ou le mien n'est pas le nôtre, ne collecte pas d'argent pour ce projet et n'est pas soutenu. Merci de ne pas l'acheter.
