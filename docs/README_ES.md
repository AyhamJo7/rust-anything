<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="El cangrejo de Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Comprueba un port a Rust contra el programa al que reemplaza.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="Versión en crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="Versión en npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="Estrellas en GitHub"></a>
<a href="#licencia"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="Licencia MIT"></a>
</p>

Rust Anything graba lo que hace un programa, reproduce las mismas entradas contra Rust y te muestra dónde difieren los dos. Ejecútalo en local, con o sin agente de programación. Sin cuenta ni telemetría.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
La CLI gratuita y de código abierto. Graba el original, reprodúcelo contra Rust y valida el resultado con gate.<br>
<a href="#instalación">Instalar</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
¿Merece la pena Rust? Un rango realista de aceleración y el coste en tokens de cada plan, además de 52 skills de migración.<br>
<a href="https://rustanything.ai/pro">Ver Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
La app para Mac. Evalúa un proyecto y luego porta una función, una CLI o un servidor HTTP.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Descargar para Mac</a>
</td>
</tr>
</table>

[Instalación](#instalación) · [¿Merece la pena Rust?](#merece-la-pena-rust) · [Pruébalo](#pruébalo) · [Resultados](#resultados) · [Lenguajes](#lenguajes) · [Comandos](#comandos) · [Privacidad](#seguridad-y-privacidad) · [Documentación](https://rustanything.ai/) · [Traducciones](translations.md)

## Instalación

Con Cargo instalado, ejecuta estos comandos uno a uno en un proyecto de confianza.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` comprueba tus herramientas. Si solo informa de que falta configurar el agente, puedes ejecutar `analyze` igualmente y probar el ejemplo de abajo. `analyze` [ordena los candidatos por dependencia en tiempo de ejecución](how-it-works.md#reading-a-recommendation) y señala riesgos sin usar ningún modelo ni cambiar tu código.

[npm, Homebrew, Scoop, Debian y Nix](install.md) · [Conecta tu agente de programación](install.md#agents) · [Documentación](https://rustanything.ai/) · [Referencia para agentes](https://rustanything.ai/llms.txt)

## ¿Merece la pena Rust?

Antes de portar nada, mide una ejecución real. `worth-it` la perfila y responde a partir del techo: lo máximo que podría acelerarse toda la ejecución si una función no tardara nada.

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

Cuando ni siquiera portar todo el código propio del proyecto podría alcanzar el objetivo, dice **keep the original** (quédate con el original). El coste en tokens se calcula a partir de 32 ports con agentes que grabamos. [Cómo se calcula la respuesta](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) convierte esa misma medición en un rango realista de aceleración, junto con el coste en tokens y la tasa de éxito de cada plan, a partir de ports grabados. Solo se envían referencias, números y nombres de paquetes públicos; los nombres de funciones y archivos se quedan en tu ordenador. [Rustify](https://github.com/erkamyaman/rustify) hace ambas cosas desde su página Assess.

Guías (en inglés): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Reescritura paso a paso](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Coste y aceleración](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Comparación con PyO3, napi-rs, Hurl y otros](https://rustanything.ai/docs/compare/overview)

## Pruébalo

### ¿Puede un port salirse con la suya memorizando las respuestas?

Con Node.js 22.6+, Rust, Cargo, rustfmt y Clippy, ejecuta este experimento incluido. Crea un proyecto temporal.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

En nuestra ejecución con v6.1.0, el primer port copió **35 valores grabados** en su código fuente. gate lo detectó. El port correcto pasó. [Revisa el test](../tests/selftest.rs).

### Detecta un error en tu propio port

Una función de TypeScript comprueba si una cadena contiene `@`. El primer port a Rust usa `starts_with`. Compila y rechaza correctamente `"plain"`, pero falla con `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Cambia una línea y reproduce **la misma grabación**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Ejecuta el ejemplo desde cero](examples/first-port.md) sin agente. Los fragmentos de arriba muestran las dos llamadas grabadas y las 100 comparaciones adicionales de una ejecución de gate.

**Qué significa pasar.** `diff` compara el port con la grabación según las reglas elegidas. Que `gate` pase significa que el port superó las comprobaciones configuradas de comportamiento, calidad de compilación y tests. Donde está soportado, `gate` también prueba entradas nuevas. Revisa en el informe las [diferencias aceptadas, los fallos conocidos y las entradas omitidas](how-it-works.md#what-loosens-a-verdict). Cuando pasa, su primera línea indica lo que estas pruebas no mostraron, como una ruta de error a la que no llegó ninguna llamada grabada. Las entradas no probadas aún pueden comportarse de otra forma.

[Comprueba qué se le escapó a la grabación](verification-confidence.md) con `rust-anything coverage rust/check-rs`. Ejecuta `rust-anything confidence rust/check-rs` para revisar las pruebas.

Para tu propio proyecto, `rust-anything setup` conecta tu agente. Si haces benchmarks con `node bench.mjs`, por ejemplo, `rust-anything go -- node bench.mjs` perfila esa carga de trabajo y prepara una tarea de port. Añade `--agent codex` antes de `--` para [ejecutar el flujo completo](how-it-works.md#the-loop), que puede pasar las llamadas a Rust en los proyectos soportados.

## ¿Por dónde empiezo?

| Tu pregunta | Primer paso |
| --- | --- |
| ¿Merece la pena Rust para mi proyecto? | Ejecuta `rust-anything worth-it . -- <your workload>`. Mide una ejecución real y te dice cuándo quedarte con el original. |
| ¿Qué módulo debería mover primero? | [Lee el plan de migración](how-it-works.md#reading-a-recommendation) de `rust-anything analyze .`. |
| ¿Puedo empezar antes de escribir Rust? | [Captura el tráfico HTTP local](#aplicaciones-completas). Guarda peticiones y respuestas completas solo con datos sintéticos. |
| Los dos servidores devolvieron 200. ¿Cambió la respuesta? | [Mira cómo un título cambiado falla en el replay](https://rustanything.ai/verify#replay) y luego [ejecuta la misma comprobación](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| ¿Cuánto sigue ejecutándose en el original? | [Compara coincidencias con fallbacks](#resultados) antes de retirarlo. |
| ¿Acelerará Rust un bucle intensivo? | [Mide el coste de cruzar la frontera entre lenguajes](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Por qué

Las dos llamadas de arriba ejecutaron todas las líneas de la función de TypeScript. Sustituye `"a@b"` por `"@ab"` y el port incorrecto pasa ambos casos con la misma cobertura de líneas. Lo difícil de una migración es decidir **qué comportamiento debe mantenerse igual** y elegir entradas que detecten un cambio.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/es-dark.svg">
    <img src="assets/how-it-works/es-light.svg" width="880" alt="Analiza el proyecto, graba el original, porta una unidad y comprueba el resultado">
  </picture>
</p>

## Resultados

Una puerta de entrada en Rust puede devolver una petición al programa original. Esa petición puede seguir coincidiendo con la grabación. **Solo Rust** cuenta las ejecuciones completadas sin ese fallback.

| Proyecto | Coincidencias grabadas | Solo Rust | Fallback al original |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier produjo una salida idéntica byte a byte. ESLint coincidió en stdout, stderr y códigos de salida. El binario final de json-server atendió las 514 peticiones HTTP grabadas sin Node.

Un título de post cambiado seguía devolviendo 200, y el replay señaló el cuerpo en la línea 4, columna 17. [Mira el replay fallido y la recuperación](https://rustanything.ai/verify#replay).

**La velocidad depende de la carga de trabajo.** La CLI de Prettier tardó 0.20 s frente a 3.63 s con 59 archivos del repositorio (**18×**). La mayor parte de esa ganancia vino de evitar el arranque de Node. En un benchmark aparte, ya en caliente, sobre 2,360 archivos, la aceleración mediana por archivo fue de unas **7×**. Con 50 conexiones, json-server atendió 115,000 frente a 19,700 peticiones `GET /posts` por segundo en una ejecución.

| Biblioteca | Coincidentes / grabadas | Qué mostraron las ejecuciones |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Las 467 llamadas restantes tenían comportamiento indefinido de C. El driver las omitió y las incluyó en su recuento de aprobadas. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | La búsqueda difusa sobre 50,000 cadenas fue **32×** más rápida con todos los núcleos y 5.3× con uno. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | Analizar un lote de 100,000 cadenas fue **18×** más rápido con todos los núcleos, 3.4× incluyendo la transferencia inicial. |
| [Three-rs math](case-studies.md#three-rs) de [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | En un Apple M4, el binding de Rust a medida superó a JS en 0/15 pares de medición con una curva por llamada, en 2/15 con 20 y en 14/15 con 50. [Los 150 pares](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Otras 964 entradas reservadas coincidieron. Una máscara numérica fue **7.6×** más rápida por llamada. Un patrón de teléfono (0.52×) y `parseDate` (0.72×) fueron más lentos que JavaScript. |

Usa `bench` para medir el coste de cruzar la frontera entre lenguajes. En funciones pequeñas, agrupar llamadas puede importar más que la velocidad de una sola llamada. [Ejecuciones completas, comandos y limitaciones](real-world.md)

## Cómo funciona

Para una sola unidad, `bridge` crea el crate de Rust y sus bindings. Ejecuta `record` contra el original, implementa `src/port.rs` y luego ejecuta `build`, `diff` y `gate`. Usa `bench` para comprobar si las llamadas realmente se benefician. [Mira los comandos en orden](how-it-works.md#the-loop).

<details>
<summary>Lista de comprobación de la migración</summary>

1. **Graba primero el original.** Empieza con tests de integración, archivos golden o ejemplos saneados de peticiones reales. Usa `record --from-tests` donde esté soportado. Incluye fallos y [efectos secundarios observables](how-it-works.md#what-a-call-is-compared-on).
2. **Mueve una porción cada vez.** Elige un módulo y sus endpoints que puedas revertir por separado. Mantén ambas versiones en marcha. Donde está soportado, `shadow` compara llamadas mientras el original sigue respondiendo.
3. **Haz explícita la interfaz.** Usa bindings de lenguaje, una ABI de C o un esquema compartido de peticiones y respuestas. Usa [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) para verificar la grabación del original y reproducir los mismos casos a través de los bindings de Rust compilados.
4. **Automatiza las ediciones repetibles.** Para cambios recurrentes como renombrar símbolos, revisa una vez un script determinista, pruébalo con fixtures y reproduce su salida en CI. Las [reglas del proyecto](how-it-works.md#port-rules) guían a los agentes. Los tests imponen el comportamiento.
5. **Decide cuándo usar IA.** Deja que un generador se encargue de los bindings. Pide a un agente que redacte código que no conoces o que sugiera casos límite cuando eso ayude. Puedes escribir el port y ejecutar todas las comprobaciones sin ningún modelo.
6. **Revisa antes del despliegue.** Haz que una persona revise el código generado, las diferencias sin explicar y las excepciones propuestas. En un servicio, [prueba la marcha atrás](rollout.md#exercise-the-kill-switch-before-anything-moves) y luego usa tu proxy para enviar una pequeña parte del tráfico a Rust y comparar resultados.
7. **Fija una fecha de retirada.** Nombra al responsable y acordad qué pruebas hacen falta para eliminar el camino antiguo. Comprueba el tráfico real, resuelve los fallbacks restantes y confirma el plan de marcha atrás antes del cambio.

**¿Actualizas un port existente?** Si el último gate solo guardó el número de entradas de `known-diffs.jsonl`, revisa esas entradas una vez. Si las sigues aceptando, vuelve a ejecutar `gate` con el `--accept-known-diffs N` que imprime. Sustituir una excepción revisada ahora requiere una nueva revisión aunque el recuento no cambie.

</details>

### Aplicaciones completas

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Graba peticiones reales, mueve unidades a Rust y comprueba que no quedan fallbacks antes de retirar el original">
  </picture>
</p>

**¿Solo tienes el servidor original?** [Captura el tráfico HTTP local](whole-apps.md#capture-http-traffic-from-one-server) antes de escribir Rust. Esto registra tiempos, códigos de estado y tamaños de cuerpo. Añade `--save-cases` solo con datos de prueba sintéticos para guardar peticiones y respuestas en texto plano para el replay.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Para una CLI o un servidor, `app record` captura interacciones reales. Incluye los efectos secundarios que te importen, como [webhooks, correo o cambios en la base de datos](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` deja que Rust atienda algunas peticiones y reenvía el resto. Usa `app replay` para seguir tanto las coincidencias como los fallbacks mientras migras cada ruta.

Ejecuta `rust-anything obligations . --check` para encontrar huecos y revisar las exenciones propuestas. Cuando el replay pase con cero fallbacks y cada unidad pase su gate, `app lift` puede producir una aplicación Rust independiente. [Guía de aplicaciones completas](whole-apps.md) · [Despliegue y marcha atrás](rollout.md) · [Límites de la verificación](how-it-works.md#what-it-cant-catch)

## Casos de estudio

- **[Three-rs](case-studies.md#three-rs)**: un port a Rust de Three.js cuyas luces se movían el doble de rápido. Se reprodujeron cuatro cargas de CPU y coincidieron; un atajo plantado pasó 4,308 comprobaciones hasta que 504 entradas nuevas lo detectaron.
- **[Cómo lo hizo Anthropic](case-studies.md#how-anthropic-did-it)**: ejecuta el modelo una vez y reproduce su salida en ambas versiones. Alrededor de un 70 % menos de CPU por petición tras mover la Messages API a Rust.
- **[Cómo lo hizo Shopify](case-studies.md#how-shopify-did-it)**: el Storefront Renderer, de Ruby a Rust en unos 90 días, con ejemplos guardados juzgando cada cambio. La mitad de CPU y la mitad del tiempo de respuesta mediano.

## Lenguajes

| Lenguaje | Estado | Comprobado con |
| --- | --- | --- |
| TypeScript/JavaScript | Verificado | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Verificado | `colorsys` de CPython (2,400/2,400 casos) |
| Go | Verificado | `path` de Go (2,642/2,642) |
| Ruby | Verificado | `shellwords` de Ruby 3.3 (1,617/1,617) |
| Java | Verificado | JDK 21 detrás de una fachada (4,492/4,492) |
| C | Verificado | libavutil de ffmpeg, glibc |
| C# | Verificado | Google.Protobuf (2,941/2,941) |
| PHP | Verificado | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Probado | los fixtures de este repositorio; Android en un televisor, 279 de 291 casos coincidieron, 12 sin investigar |
| PowerShell | Probado | los fixtures de este repositorio |
| Swift | Probado | los fixtures de este repositorio |

**Verificado** significa portado de principio a fin sobre código real escrito por otra persona; **Probado** significa cubierto por los tests de este repositorio sobre fixtures. Cada ejecución, con fechas y cómo se comprobó: [STATUS.md](STATUS.md).

## Comandos

<details>
<summary>Mostrar la referencia de comandos</summary>

| Comando | Qué hace |
| --- | --- |
| `rust-anything go -- <workload>` | Perfila una carga de trabajo y prepara un port. Añade `--agent` para que un agente lo lleve por la verificación y el benchmark. |
| `rust-anything worth-it <repo> -- <workload>` | ¿Merece la pena un port? El techo medido, la mejor función para portar y un coste aproximado en tokens (`--target 1.5`) |
| `rust-anything projects <folder>` | Lista los proyectos de una carpeta: su lenguaje, cuántas unidades parecen portables y los resultados guardados de `worth-it` (`--results`). Solo lee: no ejecuta código de los proyectos |
| `rust-anything analyze <repo>` | Plan de migración ordenado: unidades, preparación, riesgos, dependencias |
| `rust-anything profile <repo> -- <workload>` | Qué está caliente bajo una carga real, y qué portar o agrupar |
| `rust-anything bridge <repo> <unit>` | Crate de Rust con bindings para una unidad, stubs en `src/port.rs` |
| `rust-anything record <crate>` | Graba lo que el original devuelve, lanza e imprime (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Cada estado que alcanza una clase, cada uno por su secuencia de llamadas más corta (`--dot` dibuja el grafo) |
| `rust-anything diff <crate>` | Compara el port con la grabación y muestra las diferencias |
| `rust-anything bench <crate> --batch-sweep <function>` | Para un lote N-API de JS/TS generado, encuentra el menor tamaño probado con una ventaja sostenida sobre JS. [Método y límites](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Mide el original y Rust en los casos grabados, puente incluido; indica la carga media y la versión de Node y avisa cuando alguna no es la adecuada |
| `rust-anything fuzz <crate>` | Entradas nuevas por ambos lados: lo que la grabación no cubrió |
| `rust-anything gate <crate>` | Comprueba la grabación, el comportamiento, la compilación, los tests y las decisiones de revisión |
| `rust-anything selftest` | Planta ports incorrectos en una carpeta temporal y comprueba que `diff` y `gate` rechazan cada uno |
| `rust-anything enable` / `disable <crate>` | Pasa las llamadas a Rust, o de vuelta |
| `rust-anything report <crate>` | `REPORT.md` y una tarjeta para un pull request |
| `rust-anything contract` | Comprueba por separado la [grabación del original y el puente compilado](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | Filtra [trazas HTTP offline](whole-apps.md#inspect-a-capture-offline) por estado, método y latencia |
| `rust-anything app shadow-replay` | [Reproduce en orden las llamadas grabadas a dependencias](shadow-replay.md) y localiza la primera discrepancia. |
| `rust-anything app client-check` | [Comprueba el comportamiento del cliente](shadow-replay.md#check-a-client-port) contra siete planes de prueba offline. |
| `rust-anything app shadow` | Compara [cada N-ésima petición de lectura de una ruta](whole-apps.md#shadow-live-traffic) mientras responde el original |
| `rust-anything app capture` | Traza un servidor local y opcionalmente guarda casos HTTP para el replay |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Porta una CLI o un servidor completo |
| `rust-anything app handoff <repo> --build <binary>` | Comprueba que el original y el port leen los archivos del otro, antes de un despliegue y para volver atrás (CLI) |
| `rust-anything obligations <repo>` | Lo que ofrece el original y, con `--check`, lo que aún bloquea `app lift` |
| `rust-anything result <id>` | Lee parte de un resultado demasiado grande para darlo entero (`--detail summary` o `auto` lo guarda), por JSON pointer, `--match` y páginas |
| `rust-anything rules <repo> --add "<rule>"` | Comportamiento que corregiste, conservado en cada port posterior |
| `rust-anything map <repo>` | Cada unidad, su crate, sus casos y el último diff |
| `rust-anything drift <crate>` | Vuelve a preguntar al original cada entrada grabada y muestra cada respuesta que cambió: la antigua, la nueva y cuál da el port |
| `rust-anything cases <crate>` | Por función: casos, proporción que lanzó errores, errores principales; `--stats` añade los tipos de valor por argumento y resultado; `--minimize` lista los casos que no aportan nada nuevo |
| `rust-anything log <repo>` | Cada activación o desactivación, cada resultado de wire, lift y gate, desde `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Instalación para agentes, comprobación de entornos de ejecución, servidor MCP |

</details>

## Seguridad y privacidad

Grabar ejecuta el código real del original. Trabaja sobre una copia y apunta un servidor a una base de datos de pruebas.
`record --sandbox` y `app record --sandbox` lo ejecutan sin red, con el repositorio en solo lectura
y con un límite de CPU (sandbox-exec en macOS, bubblewrap en Linux; `doctor` comprueba que esté disponible). En macOS no hay
límite de memoria, y la ruta de Linux aún no se ha ejecutado (ver [STATUS](STATUS.md)).

rust-anything se ejecuta en tu máquina. La CLI, su servidor MCP local y la skill incluida no envían nada de tu código, tus grabaciones ni tus resultados a ninguna parte, no recogen telemetría y no necesitan cuenta. Lo que llega a la red es lo que tú o tu agente ejecutáis: Cargo, los gestores de paquetes que necesita tu original y la base de datos de RustSec cuando `gate` ejecuta `cargo deny` o `cargo audit`. Detalles: [Privacidad](privacy.md).

## Consultoría

¿Migrando una base de código a Rust? Ofrezco consultoría para migraciones a Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Patrocinadores

<p align="center">
  Hecho en Türkiye 🇹🇷 por <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything es gratuito y de código abierto. Si te ayuda en tu trabajo, tu patrocinio lo mantiene en marcha.
</p>

<p align="center"><sub>Tu seguridad es lo primero: los patrocinadores reciben aquí un logo y un enlace, y una mención en redes sociales. Sin recomendaciones pagadas y sin guías de configuración para revendedores de APIs de IA de terceros, así que nada de lo que hay aquí desvía tu código, tus claves o tus datos a un sitio que no hayas elegido.</sub></p>

<p align="center"><sub><b>No existe ninguna moneda ni token de Rust Anything.</b> Quien ofrezca o venda uno no tiene relación con este proyecto ni conmigo, así que no confíes en nada sospechoso que use estos nombres.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Patrocinador de la empresa: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Patrocinador de la empresa: HydraLabs">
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
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Become a sponsor"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">¿Patrocinio como empresa, o cualquier otra cosa? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Licencia

Con licencia [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Los ports y el código generado en tu repositorio son tuyos.

Salvo que indiques expresamente lo contrario, cualquier contribución que envíes intencionadamente para incluirla en rust-anything se licencia bajo MIT, sin términos ni condiciones adicionales.

## Comunidad

### Participa

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Ranking diario de Rust en Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Ranking semanal de Rust en Trendshift" width="250" height="55"/></a>
</p>

Preguntas e ideas en [Discord](https://discord.gg/FXhUEA8eBR). Bugs y peticiones en [issues](https://github.com/erkamyaman/rust-anything/issues).

Cada contribuidor recibe una insignia y tarjetas para compartir en su propio idioma: [encuentra la tuya](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Sin token cripto

Rust Anything no tiene ninguna moneda ni token, y nunca lo tendrá. Un token que use su nombre o el mío no es nuestro, no recauda dinero para este proyecto y no cuenta con nuestro respaldo. Por favor, no lo compres.
