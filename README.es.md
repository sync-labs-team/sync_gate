<div align="center">

<img src="docs/assets/logo.svg" alt="Logo de sync_gate" width="88" />

# sync_gate

[English](README.md) | [Português](README.pt-BR.md) | Español

**El portero de tu máquina.** Los comandos pesados de varios agentes de código esperan su turno, para aliviar la presión sobre la memoria.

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

<img src="docs/assets/demo.svg" alt="Dos agentes comparten una máquina: el agente 1 ejecuta cargo build y es admitido; el agente 2 ejecuta cargo test, espera en la cola y sale con 75 y un ticket; sync_gate status muestra uno en ejecución y uno en la cola; cuando termina la compilación, sync_gate wait ejecuta las pruebas" width="880" />

</div>

<!-- s:why -->
## Por qué usarlo

Los agentes de código lanzan `cargo build`, `npm test` y `docker build` cuando les parece, y cada sesión levanta su propia copia de cada servidor MCP. En el benchmark de abajo, los comandos pesados de cuatro agentes y 10 sesiones MCP llevaron una máquina de 16 GB al 98% de RAM e hicieron crecer el archivo de paginación 4957 MB.

sync_gate pone un daemon pequeño delante de esos comandos. Un comando pesado corre cuando su pico esperado cabe en el presupuesto de memoria y, si no cabe, espera su turno. Un servidor MCP que adoptas pasa a ser compartido por todas las sesiones. Mismo trabajo, misma máquina: pico de RAM del 90%, crecimiento de la paginación de 2549 MB y 4 procesos MCP en lugar de 40 (233 MB en lugar de 2323 MB). El costo: la ejecución completa tardó 1m50s en lugar de 1m16s y, en la prueba de comando trivial del benchmark, cada comando gastó 132 ms en lugar de 13 ms en pedir su turno (mediana de 20 ejecuciones, daemon inactivo; [detalles](docs/benchmark.md)).

<!-- s:highlights -->
## Destacados

<table>
<tr>
<td width="50%" valign="top">

### Cola según la memoria

Builds, pruebas, instalaciones y `docker build` esperan en la cola hasta que el presupuesto de memoria lo permita. Un comando liviano nunca espera, salvo detrás de `sync_gate run`.

[Cómo funciona →](#cómo-funciona)

</td>
<td width="50%" valign="top">

### Código 75 en vez de un agente colgado

Un comando que sigue en la cola después de `max_wait_secs` (90 s por defecto) sale con 75, sin haber ejecutado nada. Normalmente imprime `queued: ticket N`, y `sync_gate wait N` lo ejecuta con el entorno del shell que lo llama, no el original. En los modos de sandbox `mxc` y `unelevated` no hay ticket que retomar: imprime `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again`, y ejecutas el comando de nuevo ([sandbox](docs/sandbox.md)).

[Documentación →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Un servidor MCP para todas las sesiones

Un servidor MCP compartido que adoptaste corre hasta 3 instancias por clave de compartición, por defecto (configurable), para todas tus sesiones, no una por sesión.

[Documentación →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### Una base PostgreSQL por comando

Cada comando de un proyecto declarado puede tener su propia base, que se borra cuando el comando termina, en un servidor que el daemon ejecuta con tus binarios de PostgreSQL.

[Documentación →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Sandbox de Codex, si lo permites

En Windows, el sandbox de Codex solo usa tu cola si lo listas en `guests`.

[Documentación →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### Instalador sin administrador

Solo escribe en tus carpetas, verifica los archivos distribuidos con `SHA256SUMS` y, si una ejecución falla, intenta restaurar la instalación anterior.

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

Sin permisos de administrador. Solo escribe en tus carpetas. Actualizar, desinstalar y recuperar: [docs/install.md](docs/install.md).

La versión publicada no trae binario para macOS: en macOS el mismo script compila sync_gate desde el código fuente con `cargo` (requiere Rust), y sync_gate todavía no se probó en macOS.

<!-- s:quickstart -->
## Inicio rápido

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` lista tus servidores MCP. Adoptar es por nombre (`sync_gate mcp adopt <nombre>`); nada se adopta automáticamente. Codex: [plugin del agente](docs/install.md#agent-plugin).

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

El instalador pone atajos para los programas pesados (`cargo`, `npm`, `pnpm`, `docker`, `pytest` y otros) al principio de tu `PATH`. Un comando pesado va al daemon, que lo admite cuando su pico esperado cabe en el presupuesto de admisión. La estimación parte de un valor inicial y se afina con el historial de la clave de costo del comando (programa, primeras palabras y nombre de la carpeta). Un ticket que esperó demasiado se queda con la próxima memoria que se libere, para que una compilación grande no espere para siempre; eso puede superar el presupuesto, así que la cola reduce la presión sobre la memoria, sin garantía absoluta. Donde los atajos no llegan, `sync_gate run -- <comando>` hace lo mismo.

<!-- s:agents -->
## Agentes

<a href="https://docs.anthropic.com/en/docs/claude-code"><img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude Code" /></a>
<a href="https://github.com/openai/codex"><img src="https://img.shields.io/badge/Codex-plugin-111111?style=for-the-badge" alt="Codex" /></a>
<img src="https://img.shields.io/badge/any%20agent-shortcuts%20on%20PATH-555555?style=for-the-badge&logo=gnubash&logoColor=white" alt="Cualquier agente: atajos en el PATH" />

| Agente | Qué recibe |
|---|---|
| Claude Code | plugin con gancho de sesión, una skill y el servidor MCP |
| Codex | plugin con contexto en `SessionStart`, una skill y el servidor MCP |
| Otros | atajos en el `PATH`, `sync_gate run -- <comando>`, `sync_gate mcp serve` |

<!-- s:benchmark -->
## Benchmark

![Memoria con y sin sync_gate](docs/benchmark.svg)

El mismo trabajo pesado dos veces en la misma máquina, sin y con sync_gate. Es un proxy: los comandos pesados de 4 agentes y 10 sesiones MCP, sin los agentes en sí. Para correrlo en tu máquina: [docs/benchmark.md](docs/benchmark.md).

<details>
<summary>Tabla completa y máquina de la prueba</summary>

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

Windows 11, 16 GB de RAM, 8 núcleos (16 procesadores lógicos), Docker Engine 27.5.1 mediante la API de Docker. Las seis fases usaron el mismo espejo APT local, firmado y de solo lectura, y la misma configuración sintética de localhost para la segunda compilación de Next.js. Docker ejecutó APT sin red e instaló los paquetes en cada fase con `--no-cache`. Los tiempos excluyen las descargas previas de APT por Internet. BuildKit pudo reutilizar blobs del contexto. La medición se hizo con otras sesiones de agente abiertas y el daemon de sync_gate activo (sin pausa), con la guarda de contaminación activada (`contaminated: false`), sobre la misma imagen base de la ronda anterior. La memoria del daemon es la del daemon aislado del propio benchmark, no la del instalado en la máquina. El benchmark no lanza procesos de agente; la memoria de las otras sesiones abiertas no se aisló de las mediciones de RAM del sistema. MB aquí = MiB (2^20 bytes).

</details>

<!-- s:limits -->
## Límites

- En Windows, los archivos de los comandos pendientes pueden ser leídos por las cuentas del grupo del sandbox de Codex. Un comando pendiente queda en el disco hasta que corre, o hasta 25 horas. Un invitado en modo `elevated` que no encola queda sin plazo, y un marcador huérfano también. No pongas un secreto en la línea de comandos. Más en [SECURITY.md](SECURITY.md).
- La clave de costo (programa, hasta dos palabras cortas, nombre de la carpeta) aparece en `sync_gate status`; por eso entra en el contexto del agente y llega al proveedor del modelo del agente.
- En Windows, el atajo no oculta un programa que existe solo como `.ps1` al ejecutar `sync_gate shims install`. Si aparece uno después, sale con 127 y una instrucción hasta la próxima instalación.
- El benchmark es un proxy: los procesos de los agentes no entran.
- Cada semana el daemon busca en GitHub una versión nueva; `status` la muestra. Se desactiva con `update_check_days = 0` ([detalles](docs/install.md#update)).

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

Los bugs y las ideas son bienvenidos como [issues](https://github.com/sync-labs-team/sync_gate/issues); busca primero entre los existentes. Para un cambio, descríbelo en un issue antes del pull request, agrega una prueba que falle sin el cambio y mantén `cargo xtask ci` en verde. En Windows, corre las pruebas con `cargo xtask ci`: guarda sus carpetas de datos donde otras cuentas no pueden modificarlas. Agentes de código que trabajan aquí: lean [AGENTS.md](AGENTS.md).

<!-- s:license -->
## Licencia

MIT o Apache-2.0, a tu elección: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
