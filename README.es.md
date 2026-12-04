<div align="center">

<img src="docs/assets/logo.svg" alt="Logo de sync_gate" width="88" />

# sync_gate

[English](README.md) | [Português](README.pt-BR.md) | Español

**sync_gate pone en cola los comandos de los agentes de programación que más memoria consumen para controlar el uso de RAM.**

<a href="https://github.com/sync-labs-team/sync_gate/releases/latest"><img src="https://img.shields.io/github/v/release/sync-labs-team/sync_gate?style=flat&color=E84524&label=release" alt="Versión más reciente" /></a>
<a href="https://github.com/sync-labs-team/sync_gate/releases"><img src="https://img.shields.io/github/downloads/sync-labs-team/sync_gate/total?style=flat&color=111111" alt="Descargas totales" /></a>
<a href="#licencia"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat" alt="Licencia: MIT o Apache-2.0" /></a>
<img src="https://img.shields.io/badge/platforms-Windows%20x64%20%7C%20Linux%20x64%2C%20arm64-4493F8?style=flat" alt="Plataformas: Windows x64, Linux x64 y arm64" />
<br />
<img src="https://img.shields.io/badge/made%20with-Rust%201.95%2B-000000?style=flat&logo=rust&logoColor=white" alt="Hecho en Rust 1.95 o posterior" />
<img src="https://img.shields.io/badge/MCP-shared%20hub-111111?style=flat&logo=modelcontextprotocol&logoColor=white" alt="MCP: hub compartido" />
<img src="https://img.shields.io/badge/PostgreSQL-per%20command-4169E1?style=flat&logo=postgresql&logoColor=white" alt="PostgreSQL: una base por comando" />
<img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=flat&logo=claude&logoColor=white" alt="Plugin para Claude Code" />
<img src="https://img.shields.io/badge/Codex-plugin-111111?style=flat" alt="Plugin para Codex" />

**[Instalación](#instalación) · [Inicio rápido](#inicio-rápido) · [Documentación](#documentación) · [Sitio web](https://gate.synclabs.team)**

<img src="docs/assets/demo.svg" alt="Dos agentes comparten un equipo: el primero ejecuta cargo build; el segundo recibe el código 75 y un ticket al intentar cargo test. sync_gate status muestra una tarea en ejecución y otra en cola. Al terminar la compilación, sync_gate wait ejecuta las pruebas" width="880" />

</div>

<!-- s:why -->
## Por qué usarlo

Cuando varios agentes de programación ejecutan `cargo build`, `npm test` y `docker build` a la vez, el consumo de memoria puede dispararse. Además, cada sesión inicia su propia copia de los servidores MCP. En la prueba que se muestra más abajo, las tareas de cuatro agentes y 10 sesiones MCP ocuparon el 98% de la RAM de un equipo de 16 GB e hicieron crecer el archivo de paginación en 4957 MB.

Un daemon ligero autoriza los comandos que más memoria consumen si su consumo máximo estimado se ajusta al presupuesto de memoria. De lo contrario, quedan en cola. Los servidores MCP adoptados se comparten entre sesiones. Con las mismas tareas en el mismo equipo, el pico de RAM bajó al 90%, el archivo de paginación creció 2549 MB y los procesos MCP pasaron de 40 a 4 (233 MB en lugar de 2323 MB). A cambio, la ejecución tardó 1m50s en vez de 1m16s. En la prueba con un comando sencillo, solicitar un turno pasó de 13 ms a 132 ms (mediana de 20 ejecuciones con el daemon sin tareas activas; [detalles](docs/benchmark.md)).

<!-- s:highlights -->
## Destacados

<table>
<tr>
<td width="50%" valign="top">

### Comandos exigentes en cola

Las compilaciones, pruebas, instalaciones y `docker build` esperan hasta que haya suficiente memoria. Los comandos ligeros se ejecutan de inmediato, salvo si usas `sync_gate run`.

[Cómo funciona →](#cómo-funciona)

</td>
<td width="50%" valign="top">

### Código de salida 75 sin bloquear al agente

Si un comando sigue en cola después de `max_wait_secs` (90 s por defecto), termina con el código de salida 75 sin ejecutarse. Normalmente muestra `queued: ticket N`. Con `sync_gate wait N` reanudas la espera y ejecutas la tarea con el entorno del shell actual, no con el original. En los modos de sandbox `mxc` y `unelevated`, no se puede reanudar un ticket. El mensaje es `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again`. Vuelve a ejecutar el comando ([sandbox](docs/sandbox.md)).

[Documentación →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### MCP compartido entre sesiones

Al adoptar un servidor MCP, las sesiones comparten hasta 3 instancias por clave de uso compartido (por defecto), en vez de iniciar una por sesión. El límite es configurable.

[Documentación →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### Una base de datos PostgreSQL por comando

Cada comando de un proyecto configurado puede tener su propia base de datos PostgreSQL, que se elimina al terminar. El daemon mantiene un servidor independiente con tus binarios de PostgreSQL.

[Documentación →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Sandbox de Codex: tú decides

En Windows, el sandbox de Codex solo usa tu cola si autorizas la cuenta en `guests`.

[Documentación →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### Instalador sin permisos de administrador

El instalador solo escribe en tus carpetas, verifica los archivos con `SHA256SUMS` e intenta restaurar la instalación anterior si se produce un error.

[Documentación →](docs/install.md#recover)

</td>
</tr>
</table>

<!-- s:install -->
## Instalación

Windows x64 (PowerShell):

```powershell
irm https://gate.synclabs.team/install.ps1 | iex
```

Linux x64 y arm64:

```sh
curl -fsSL https://gate.synclabs.team/install.sh | sh
```

No requiere permisos de administrador. El instalador solo escribe en tus carpetas. Actualización, desinstalación y recuperación: [docs/install.md](docs/install.md).

Todavía no hay un binario precompilado ni pruebas para macOS. En ese sistema, el mismo script compila sync_gate desde el código fuente con `cargo` (requiere Rust).

<!-- s:quickstart -->
## Inicio rápido

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` lista tus servidores MCP. Selecciona el servidor por nombre (`sync_gate mcp adopt <nombre>`). La adopción es voluntaria. Codex: [plugin del agente](docs/install.md#agent-plugin).

<!-- s:how -->
## Cómo funciona

```mermaid
flowchart LR
    A["agent: cargo build"] --> S["shortcut on PATH"]
    S -- "light command" --> R["runs now"]
    S -- "heavy command" --> D{"sync_gated: enough memory?"}
    D -- "yes" --> R
    D -- "no" --> Q["queue"]
    Q -- "memory frees up" --> R
    Q -- "max_wait_secs" --> E["exit 75"]
    E -- "resumable ticket: queued: ticket N" --> W["sync_gate wait N"] --> Q
    E -- "sandbox mxc/unelevated" --> G["run the command again"]
```

El instalador añade atajos para programas de alto consumo (`cargo`, `npm`, `pnpm`, `docker`, `pytest` y otros) al principio de tu `PATH`. El daemon autoriza el comando si su consumo máximo estimado se ajusta al presupuesto de memoria. La estimación parte de un valor inicial y se ajusta con el historial de la clave de costo (programa, primeras palabras y nombre de la carpeta). Si un ticket lleva demasiado tiempo en cola, tiene prioridad cuando se libera memoria para evitar que las compilaciones grandes esperen indefinidamente. Esto puede superar el presupuesto: la cola reduce la presión sobre la memoria, pero no garantiza un límite absoluto. Para los comandos sin atajo, usa `sync_gate run -- <comando>`.

<!-- s:agents -->
## Agentes

<a href="https://docs.anthropic.com/en/docs/claude-code"><img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude Code" /></a>
<a href="https://github.com/openai/codex"><img src="https://img.shields.io/badge/Codex-plugin-111111?style=for-the-badge" alt="Codex" /></a>
<img src="https://img.shields.io/badge/any%20agent-shortcuts%20on%20PATH-555555?style=for-the-badge&logo=gnubash&logoColor=white" alt="Cualquier agente: atajos en el PATH" />

| Agente | Integración |
|---|---|
| Claude Code | plugin con hook de sesión, una skill y el servidor MCP |
| Codex | plugin con contexto en `SessionStart`, una skill y el servidor MCP |
| Otros | atajos en el `PATH`, `sync_gate run -- <comando>`, `sync_gate mcp serve` |

<!-- s:benchmark -->
## Benchmark

![Memoria con y sin sync_gate](docs/benchmark.svg)

El benchmark compara las mismas tareas en un solo equipo, con y sin sync_gate. Mide los comandos de alto consumo de 4 agentes y 10 sesiones MCP, sin incluir los procesos de los propios agentes. Para repetir la prueba: [docs/benchmark.md](docs/benchmark.md).

<details>
<summary>Tabla completa y equipo de prueba</summary>

<!-- bench -->
proxy: heavy commands of 4 agents + 10 MCP sessions; agent processes not included

Candidate d503b62, crates tree 7a3d4ce1ca80.
median of 3 runs, range in parentheses (minimum-maximum).

| Measure | Without sync_gate | With sync_gate |
| --- | --- | --- |
| Jobs lost to memory (confirmed) | 0 (0-0) | 0 (0-0) |
| Jobs lost, memory suspected or unexplained | 0 (0-0) | 0 (0-0) |
| Jobs completed | 4 (4-4) | 4 (4-4) |
| Peak RAM | 98% (93%-99%) | 90% (88%-90%) |
| Paging file growth | 4957 MB (3750 MB-5037 MB) | 2549 MB (2521 MB-3039 MB) |
| MCP processes | 40 (40-40) | 4 (4-4) |
| MCP memory | 2323 MB (2295 MB-2366 MB) | 233 MB (232 MB-236 MB) |
| sync_gate daemon memory | - | 12 MB (12 MB-13 MB) |
| Total time | 1m16s (1m15s-1m18s) | 1m50s (1m35s-2m05s) |
| Cost per command | 13 ms (12 ms-13 ms) | 132 ms (129 ms-132 ms) |
| Complete phases | 3 of 3 | 3 of 3 |
<!-- /bench -->

Windows 11, 16 GB de RAM, 8 núcleos (16 procesadores lógicos), Docker Engine 27.5.1 mediante la API de Docker. Las seis fases usaron el mismo espejo APT local, firmado y de solo lectura, y una configuración simulada de localhost para la segunda compilación de Next.js. Docker instaló los paquetes sin conexión en cada fase con `--no-cache`. Los tiempos no incluyen las descargas previas de APT. BuildKit pudo reutilizar los blobs del contexto. Había otras sesiones de agentes abiertas y el daemon instalado estaba activo, sin pausa. La comprobación no detectó interferencias (`contaminated: false`); se usó la misma imagen base de la ejecución anterior. La memoria del daemon corresponde a la instancia aislada de la prueba, no a la instalada. La prueba no inicia nuevos agentes, pero la RAM de las sesiones ya abiertas forma parte de la medición del sistema. MB = MiB (2^20 bytes).

</details>

<!-- s:limits -->
## Límites

- En Windows, las cuentas del grupo del sandbox de Codex pueden leer los archivos de comandos pendientes. Permanecen en disco hasta su ejecución o durante un máximo de 25 horas. Se conservan sin plazo máximo los archivos de invitados en modo `elevated` que no entran en cola y los marcadores huérfanos. No incluyas secretos en la línea de comandos. Más en [SECURITY.md](SECURITY.md).
- La clave de costo (programa, hasta dos palabras cortas y nombre de la carpeta) aparece en `sync_gate status` y llega al proveedor del modelo a través del contexto del agente.
- En Windows, los atajos no sustituyen programas que solo existen como `.ps1` al ejecutar `sync_gate shims install`. Si aparece uno después, el atajo devuelve 127 con instrucciones hasta que reinstales los atajos.
- La prueba mide las tareas, sin incluir los procesos de los agentes.
- El daemon consulta GitHub cada semana e informa de nuevas versiones en `status`. Para desactivarlo, usa `update_check_days = 0` ([detalles](docs/install.md#update)).

<!-- s:docs -->
## Documentación

- [Guía de instalación](docs/install.md)
- [Plugin del agente](plugin/README.md)
- [Sandbox de Codex](docs/sandbox.md)
- [PostgreSQL compartido](docs/postgres.md)
- [Benchmark](docs/benchmark.md)
- [Política de seguridad](SECURITY.md)

<!-- s:contributing -->
## Cómo contribuir

Informa de errores y propón mejoras mediante las [issues](https://github.com/sync-labs-team/sync_gate/issues), después de revisar las que ya existen. Antes de abrir un pull request, describe el cambio en una issue, incluye una prueba que falle sin el cambio y comprueba que `cargo xtask ci` termine sin errores. En Windows, usa `cargo xtask ci` para ejecutar las pruebas: guarda sus datos en carpetas que otras cuentas no pueden modificar. Los agentes de programación deben consultar [AGENTS.md](AGENTS.md).

<!-- s:license -->
## Licencia

MIT o Apache-2.0, a tu elección: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
