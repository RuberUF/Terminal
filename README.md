# Terminal-L0L — Estación Virtual QEMU / WebAssembly

Máquina virtual tipo POSIX desarrollada en **Rust + WebAssembly (`wasm-bindgen`)** con múltiples consolas TTY, monitor estilo **QEMU**, gestor de procesos y servicios `systemd`, registro de kernel (`dmesg`), editor de texto integrado (`nano`), ejecución de scripts `.sh` e instantáneas completas del sistema.

---

## Arquitectura del proyecto

```text
.
├── Cargo.toml           # Crate Rust (cdylib + rlib) con optimización LTO para WASM
├── src/
│   ├── lib.rs           # API #[wasm_bindgen] (Session, monitor QEMU, snapshots, ps/services)
│   ├── parser.rs        # Lexer/parser (comillas, escapes, $VAR, |, >, >>, ;, &&, ||)
│   ├── vfs.rs           # Sistema de archivos virtual (/etc, /proc, /dev, /var/log, /home)
│   └── commands.rs      # Más de 55 comandos POSIX, red virtual, paquetes, scripts y procesos
├── index.html           # Interfaz de estación virtual (TTY1, TTY2, QEMU Monitor, Procesos, dmesg)
├── css/style.css        # Tema oscuro/claro, tablas de alta densidad y tipografía tabular
├── js/
│   ├── app.js           # Controlador de VM, pestañas TTY, editor integrado e instantáneas
│   └── terminal.js      # Motor equivalente en ES Modules cuando aún no se compila pkg/
├── server.js            # Servidor estático Express en el puerto 3000
└── package.json         # Scripts de Node.js (dev, start, build, lint)
```

---

## Requisitos para compilar Rust / WebAssembly

1. **Rust y Cargo** (`rustup`):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
2. **Target WebAssembly**:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
3. **wasm-pack**:
   ```bash
   cargo install wasm-pack
   ```
4. **Node.js 22+** (opcional, para servir con `server.js`).

---

## Arrancar, probar y compilar con Cargo

### Ejecutar las pruebas unitarias en Rust

```bash
cargo test
```

Valida navegación VFS, tuberías, redirecciones, encadenamiento (`&&`/`||`/` ;`), servicios (`nginx`, `sshd`), red (`ping`, `curl`, `ss`), instantáneas (`savevm`/`loadvm`), scripts `.sh`, `sudo`/`su`, `cut`, `tr`, `base64` y permisos.

### Verificar sintaxis y lints de Rust

```bash
cargo check
cargo clippy --all-targets
```

### Compilar a WebAssembly (`pkg/`)

Desarrollo:
```bash
wasm-pack build --target web --dev
```

Producción (optimizado por tamaño con LTO):
```bash
wasm-pack build --target web --release
```

Al existir `pkg/terminal.js`, la interfaz web lo carga automáticamente en modo **WASM activo**; si no se ha compilado todavía, utiliza `js/terminal.js` de forma transparente.

---

## Arrancar el servidor web local

Con **Node.js**:
```bash
npm install
npm run dev
```

Abre `http://localhost:3000`.

O con cualquier servidor HTTP estático tras compilar con `wasm-pack`:
```bash
python3 -m http.server 3000
```

---

## Capacidades de la máquina virtual

### Consolas y herramientas integradas
- **TTY1 y TTY2**: Dos consolas independientes conectadas al mismo disco virtual, procesos y servicios.
- **Monitor QEMU (`qemu>`)**:
  - `info status` · `info mem` · `info block` · `info network` · `info snapshots`
  - `savevm <nombre>` · `loadvm <nombre>` · `delvm <nombre>` · `system_reset`
- **Procesos y servicios**: Tabla en vivo de procesos (`ps`) y demonios (`sshd`, `nginx`, `postgresql`, `dockerd`, `cron`) con inicio/detención desde terminal o interfaz.
- **Kernel (`dmesg`)**: Búfer de arranque y eventos del sistema en `/var/log/syslog` y `/proc/*` (`/proc/cpuinfo`, `/proc/meminfo`, `/proc/version`, `/proc/uptime`).
- **Editor integrado (`nano <archivo>`)**: Edita y guarda archivos directamente en el VFS (`Ctrl+S`).
- **Instantáneas y respaldo**: Guarda/restaura estados completos en memoria y exporta/importa el VFS en formato JSON.

---

## Referencia de comandos

- **Navegación e inspección**: `pwd`, `cd [ruta|~|-]`, `ls [-a] [-l]`, `tree [-L N]`, `find [ruta] [-name] [-type f|d]`, `stat`, `du`, `df [-h]`
- **Archivos y edición**: `mkdir [-p]`, `rmdir`, `touch`, `cat [-n]`, `nano`, `cp [-r]`, `mv`, `rm [-r] [-f]`, `chmod <octal|+x>`
- **Texto, tuberías y codificación**: `echo`, `tee [-a]`, `grep [-i] [-n] [-v]`, `head [-n]`, `tail [-n]`, `wc [-lwc]`, `sort [-ru]`, `uniq`, `nl`, `cut -d -f`, `tr`, `base64 [-d]`, `cksum`
- **Sistema, red y paquetes**: `sh <script.sh>`, `ps`, `kill [-9]`, `service`, `systemctl`, `dmesg`, `free [-h]`, `ss`, `ping [-c N]`, `curl [-I]`, `pkg <list|install|remove>`, `id`, `su`, `sudo`, `uname [-a]`, `whoami`, `hostname`, `date`, `reboot`
- **Shell y documentación**: `help`, `man <comando>`, `which`, `env`, `export`, `unset`, `alias`, `unalias`, `history`, `clear`, `reset`
