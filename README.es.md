<div align="center">

<img src="docs/assets/logo.svg" alt="Logo de sync_gate" width="88" />

# sync_gate

[English](README.md) | [Português](README.pt-BR.md) | Español

**Controla el uso de RAM de los agentes de programación.** sync_gate pone en cola los comandos que más memoria consumen cuando varios agentes comparten una máquina.

<a href="https://github.com/sync-labs-team/sync_gate/releases/latest"><img src="https://img.shields.io/github/v/release/sync-labs-team/sync_gate?style=flat&color=E84524&label=release" alt="Versión más reciente" /></a>
<a href="https://github.com/sync-labs-team/sync_gate/releases"><img src="https://img.shields.io/github/downloads/sync-labs-team/sync_gate/total?style=flat&color=111111" alt="Descargas totales" /></a>
<a href="#licencia"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat" alt="Licencia: MIT o Apache-2.0" /></a>
<img src="https://img.shields.io/badge/platforms-Windows%20x64%20%7C%20Linux%20x64%2C%20arm64-4493F8?style=flat" alt="Plataformas: Windows x64, Linux x64 y arm64" />
<br />
<img src="https://img.shields.io/badge/made%20with-Rust%201.95%2B-000000?style=flat&logo=rust&logoColor=white" alt="Hecho en Rust 1.95 o posterior" />
<img src="https://img.shields.io/badge/MCP-shared%20hub-111111?style=flat&logo=modelcontextprotocol&logoColor=white" alt="MCP: hub compartido" />
<img src="https://img.shields.io/badge/PostgreSQL-per%20command-4169E1?style=flat&logo=postgresql&logoColor=white" alt="PostgreSQL: una base de datos por comando" />
<img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=flat&logo=claude&logoColor=white" alt="Plugin para Claude Code" />
<img src="https://img.shields.io/badge/Codex-plugin-111111?style=flat" alt="Plugin para Codex" />

**[Instalación](#instalación) · [Inicio rápido](#inicio-rápido) · [Documentación](#documentación) · [Sitio web](https://gate.synclabs.team)**

<img src="docs/assets/demo.svg" alt="Dos agentes comparten una máquina: se admite el comando cargo build del agente 1; el comando cargo test del agente 2 espera en cola y devuelve el código 75 con un ticket; sync_gate status muestra un comando en ejecución y otro en cola; al terminar la compilación, sync_gate wait ejecuta las pruebas" width="880" />

</div>

<!-- s:why -->
## Por qué usarlo

Los agentes de programación pueden lanzar `cargo build`, `npm test` y `docker build` en cualquier momento. Además, cada sesión inicia su propia copia de cada servidor MCP. En el benchmark de este documento, los comandos de alto consumo de cuatro agentes y 10 sesiones MCP llevaron el uso de RAM de una máquina de 16 GB al 98% y el archivo de paginación creció 4957 MB.

sync_gate coordina la ejecución de esos comandos mediante un daemon ligero. Un comando de alto consumo se ejecuta cuando su pico de memoria estimado cabe en el presupuesto disponible; de lo contrario, espera en cola. Al adoptar un servidor MCP, todas las sesiones pasan a compartirlo. Con el mismo trabajo y la misma máquina, el pico de RAM fue del 90%, el archivo de paginación creció 2549 MB y quedaron 4 procesos MCP en lugar de 40 (233 MB en lugar de 2323 MB). A cambio, el tiempo total de ejecución fue de 1m50s en lugar de 1m16s. En la prueba del benchmark con comandos triviales, cada comando tardó 132 ms en lugar de 13 ms en solicitar un turno (mediana de 20 ejecuciones, con el daemon inactivo; [detalles](docs/benchmark.md)).

<!-- s:highlights -->
## Destacados

<table>
<tr>
<td width="50%" valign="top">

### Cola de comandos en función de la memoria

Las compilaciones, pruebas, instalaciones y `docker build` esperan hasta que el presupuesto de memoria permita ejecutarlos. Los comandos ligeros se ejecutan de inmediato, salvo si usas `sync_gate run`.

[Cómo funciona →](#cómo-funciona)

</td>
<td width="50%" valign="top">

### Espera acotada con código de salida 75

Si un comando sigue en cola después de `max_wait_secs` (90 s por defecto), se devuelve el código de salida 75 sin haberlo ejecutado. Normalmente aparece el mensaje `queued: ticket N`: `sync_gate wait N` ejecuta el comando con el entorno del shell desde el que se reanuda la espera, no con el entorno original. En los modos de sandbox `mxc` y `unelevated` no se puede reanudar el ticket: aparece el mensaje `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again` y debes ejecutar de nuevo el comando ([sandbox](docs/sandbox.md)).

[Documentación →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Servidores MCP compartidos entre sesiones

Al adoptar un servidor MCP, todas tus sesiones comparten hasta 3 instancias por clave de uso compartido (valor predeterminado configurable), en vez de iniciar una por sesión.

[Documentación →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### Una base de datos PostgreSQL por comando

Cada comando de un proyecto configurado puede tener su propia base de datos PostgreSQL, que se elimina al terminar. El daemon ejecuta el servidor con tus binarios de PostgreSQL.

[Documentación →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Sandbox de Codex con autorización

En Windows, el sandbox de Codex solo puede usar tu cola si lo incluyes en `guests`.

[Documentación →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### Instalación sin permisos de administrador

El instalador solo escribe en tus carpetas y verifica los archivos distribuidos con `SHA256SUMS`. Si falla la instalación, intenta restaurar la instalación anterior.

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

No requiere permisos de administrador y solo escribe en tus carpetas. Instrucciones de actualización, desinstalación y recuperación: [docs/install.md](docs/install.md).

La versión publicada no incluye un binario para macOS. En ese sistema, el mismo script compila sync_gate desde el código fuente con `cargo` (requiere Rust). Aún no se ha probado sync_gate en macOS.

<!-- s:quickstart -->
## Inicio rápido

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` muestra tus servidores MCP. Selecciona el servidor que quieras adoptar por nombre (`sync_gate mcp adopt <nombre>`); la adopción nunca es automática. Para Codex, consulta el [plugin del agente](docs/install.md#agent-plugin).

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

El instalador añade al principio de tu `PATH` atajos para programas de alto consumo (`cargo`, `npm`, `pnpm`, `docker`, `pytest` y otros). Los comandos de alto consumo pasan al daemon, que los admite cuando su pico de memoria estimado cabe en el presupuesto de admisión. La estimación parte de un valor inicial y se ajusta con el historial de la clave de costo del comando (programa, primeras palabras y nombre de la carpeta). Para evitar que una compilación grande espere indefinidamente, la memoria que se libere a continuación se reserva para el ticket que lleve demasiado tiempo en cola. Esto puede superar el presupuesto: la cola reduce la presión sobre la memoria, pero no garantiza un límite de consumo de memoria. Si los atajos no cubren un comando, puedes obtener el mismo comportamiento con `sync_gate run -- <comando>`.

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

Se ejecutó la misma carga de trabajo dos veces en una misma máquina, primero sin sync_gate y después con él. La prueba reproduce una carga de trabajo representativa mediante los comandos de alto consumo de 4 agentes y 10 sesiones MCP, sin incluir los procesos de los agentes. Para repetir la prueba en tu máquina: [docs/benchmark.md](docs/benchmark.md).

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

Windows 11, 16 GB de RAM, 8 núcleos (16 procesadores lógicos) y Docker Engine 27.5.1 mediante la API de Docker. En las seis fases se utilizó la misma réplica local de APT, firmada y de solo lectura, y la misma configuración sintética de localhost para la segunda compilación de Next.js. Docker ejecutó APT sin conexión de red e instaló los paquetes en cada fase con `--no-cache`. Los tiempos no incluyen las descargas previas de APT por Internet. BuildKit pudo reutilizar blobs del contexto. Se realizaron las mediciones con otras sesiones de agente abiertas, el daemon de sync_gate activo (sin pausa), la comprobación de contaminación activada (`contaminated: false`) y la misma imagen base de la ronda anterior. La memoria indicada para el daemon corresponde al daemon aislado del propio benchmark, no al instalado en el equipo. El benchmark no inicia procesos de agentes y las mediciones de RAM del sistema incluyen la memoria de las otras sesiones abiertas. En esta prueba, MB = MiB (2^20 bytes).

</details>

<!-- s:limits -->
## Límites

- En Windows, las cuentas del grupo del sandbox de Codex pueden leer los archivos de comandos pendientes. Permanecen en disco hasta su ejecución o durante un máximo de 25 horas. Se conservan sin plazo máximo los archivos de invitados en modo `elevated` que no entran en cola y los marcadores huérfanos. No incluyas secretos en la línea de comandos. Más en [SECURITY.md](SECURITY.md).
- La clave de costo (programa, hasta dos palabras cortas y nombre de la carpeta) aparece en `sync_gate status` y llega al proveedor del modelo a través del contexto del agente.
- En Windows, al ejecutar `sync_gate shims install`, los atajos no sustituyen a los programas que solo existen como `.ps1`. Si aparece uno después, el atajo devuelve el código 127 con instrucciones hasta que reinstales los atajos.
- El benchmark mide las tareas sin incluir los procesos de los agentes.
- Cada semana, el daemon comprueba si hay una versión nueva en GitHub y `status` la muestra. Puedes desactivar la comprobación con `update_check_days = 0` ([detalles](docs/install.md#update)).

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

Puedes informar de errores o proponer mejoras mediante las [issues](https://github.com/sync-labs-team/sync_gate/issues); consulta primero las que ya existen. Si vas a realizar un cambio, descríbelo en una issue antes de abrir el pull request, añade una prueba que falle sin ese cambio y comprueba que `cargo xtask ci` siga completándose correctamente. En Windows, ejecuta las pruebas con `cargo xtask ci`: así se guardan sus carpetas de datos en una ubicación que otras cuentas no pueden modificar. Los agentes de programación que trabajen en este repositorio deben leer [AGENTS.md](AGENTS.md).

<!-- s:license -->
## Licencia

Puedes elegir entre las licencias MIT y Apache-2.0: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
