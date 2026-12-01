# WasmOS Workstation — Estación Virtual QEMU / WebAssembly

Estación de trabajo tipo POSIX desarrollada en **Rust + WebAssembly (`wasm-bindgen`)** con **Kernel 6.12-ebpf**, analizador de binarios **ELF32/ELF64** reales y objetivos de laboratorio, gestión de módulos **LKM** (`lsmod`, `insmod`, `rmmod`, `modinfo`), red virtual de laboratorio (`10.0.2.0/24`), entorno de compilación (`cc`, `rustc`, `python3`, `git`), múltiples consolas TTY, monitor **QEMU**, gestor `systemd` e instantáneas completas.

---

## Arquitectura del proyecto

```text
.
├── Cargo.toml           # Crate Rust (cdylib + rlib) con optimización LTO para WASM
├── src/
│   ├── lib.rs           # API #[wasm_bindgen] (Session, monitor QEMU, snapshots, ELFs, ps/services)
│   ├── parser.rs        # Lexer/parser (comillas, escapes, $VAR, |, >, >>, ;, &&, ||)
│   ├── vfs.rs           # VFS (/opt/ctf/*, /opt/kernel/*, /home/guest/proyectos/*, /proc/*, /etc)
│   ├── reversing.rs     # Análisis ELF32/ELF64, checksec, readelf, objdump x86-64, ROP, cyclic, xxd
│   └── commands.rs      # Más de 85 comandos POSIX, kernel/LKM/eBPF, PWN, compiladores y red virtual
├── index.html           # Interfaz (TTY1, TTY2, Monitor QEMU, Procesos/Red, Kernel/eBPF, Reversing/PWN)
├── css/style.css        # Tema oscuro/claro, matrices checksec y tipografía tabular
├── js/
│   ├── app.js           # Controlador de VM, subida ELF/archivos, Reversing/PWN e instantáneas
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

Valida navegación VFS, tuberías, redirecciones, encadenamiento (`&&`/`||`/`;`), análisis ELF (`checksec`, `objdump`, `ropgadget`, `cyclic`), explotación `pwn`, sondas `ebpf`, `sysctl`, compiladores `cc`/`rustc`, `git` y servicios.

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

## Capacidades avanzadas de la máquina virtual

### Laboratorio de Reversing y evaluación ELF (`/opt/ctf/`)
- **Subida y análisis de binarios ELF32/ELF64 reales**: carga archivos o ejecutables locales desde **Explorador -> Subir** o **Reversing / PWN -> Subir ELF** y evalúalos con `file`, `checksec`, `readelf [-h|-l|-S|-s|-a]`, `objdump -d`, `ropgadget`, `strings` y `xxd`.
- **`/opt/ctf/vuln_stack`**: Binario ELF64 sin Canary/NX/PIE con desbordamiento en el offset `72` hacia `win` (`0x00401196`).
- **`/opt/ctf/rop_gate`**: Bypass NX mediante cadena ROP (`offset 40 -> pop rdi 0x40123b -> "/bin/sh" 0x402040 -> system@plt 0x401090`).
- **`/opt/ctf/fmt_vault`**: Auditoría de format string (`%11$p` leak / `%72c%11$n` overwrite).
- **`/opt/ctf/heap_notes`**: Binario endurecido (`PIE`, `Full RELRO`, `Stack Canary`, `NX`, `CET`) con diagnóstico `gdb heap` (glibc 2.40 tcache).
- **`/opt/ctf/vault_rev`**: Verificación inversa XOR (`0x5a`).

### Nivel Kernel, LKM, eBPF y Seguridad (`/opt/kernel/`)
- **Módulos cargables (`LKM`)**: carga e inspecciona `/opt/kernel/kvuln.ko` y `/opt/kernel/ebpf_guard.ko` mediante `sudo insmod`, `lsmod`, `modinfo`, `sudo rmmod` y `capsh`.
- **Símbolos y `/proc`**: `cat /proc/modules`, `/proc/slabinfo`, `/proc/cmdline` y `/proc/kallsyms` (controlado por `kernel.kptr_restrict` y privilegios `root`).
- **Sondas eBPF en vivo (`ebpf`)**: `kprobe/sys_execve`, `tp/syscalls/sys_enter_openat` y `xdp/eth0` (`ebpf stat`, `ebpf attach/detach`), `strace`, `sysctl`, `seccomp`, `lsm` y `dmesg`.

### Red virtual de laboratorio (`10.0.2.0/24`)
- Nodos accesibles desde consola o pestaña **Procesos y servicios**: `dc-node01.ctf` (`10.0.2.20`), `kern-box02.ctf` (`10.0.2.30`) y `heap-srv03.ctf` (`10.0.2.40`) mediante `machines`, `nmap`, `nc`, `ssh` y `ping`.

### Entorno de desarrollo integrado (`/home/guest/proyectos/`)
- **`cc` / `gcc`**: Compila código C (`vuln.c`) a binarios ELF64 inspeccionables con `checksec`, `gdb` y `pwn` (soporta `-fno-stack-protector`, `-z execstack`, `-no-pie`, `-o`).
- **`rustc`**: Compila programas Rust (`main.rs`) en binarios ELF64 con `CET+PIE`.
- **`python3` y `git`**: Evaluador Pwntools (`p64(...)`, `'A'*72`) y flujo Git completo (`init`, `status`, `add`, `commit -m`, `log`) sobre el VFS.

### Consolas, monitor QEMU y sistema
- **TTY1 y TTY2**: Dos consolas independientes conectadas al mismo disco virtual, procesos y servicios.
- **Monitor QEMU (`qemu>`)**: `info status|mem|block|network|snapshots`, `savevm`, `loadvm`, `delvm`, `system_reset`.
- **Editor integrado (`nano <archivo>`)**, servicios `systemd` (`sshd`, `nginx`, `postgresql`, `dockerd`, `cron`) y respaldo completo del VFS en JSON.

---

## Referencia de comandos

- **Reversing & ELF**: `file`, `checksec`, `readelf [-h|-l|-S|-s|-a]`, `objdump [-d]`, `strings [-n N]`, `xxd`, `ropgadget`, `cyclic [N | -l patron]`, `gdb [vmmap|regs|stack|heap|disass]`, `pwn <bin> <entrada>`
- **Kernel, LKM & Tracing**: `lsmod`, `modinfo`, `insmod`, `rmmod`, `capsh`, `strace`, `ebpf <list|stat|attach|detach>`, `sysctl [-a | k | k=v]`, `seccomp`, `lsm`, `dmesg`
- **Desarrollo**: `cc`, `rustc`, `python3`, `git`, `sh`, `nano`
- **Navegación e inspección**: `pwd`, `cd`, `ls [-a|-l]`, `tree [-L N]`, `find`, `stat`, `du`, `df [-h]`
- **Archivos y filtros**: `mkdir [-p]`, `rmdir`, `touch`, `cat [-n]`, `cp [-r]`, `mv`, `rm [-rf]`, `chmod`, `echo`, `tee [-a]`, `grep [-inv]`, `head`, `tail`, `wc`, `sort [-ru]`, `uniq`, `nl`, `cut`, `tr`, `base64 [-d]`, `cksum`
- **Sistema, red y shell**: `ps`, `kill`, `service`, `systemctl`, `free [-h]`, `ss`, `ping`, `machines`, `nmap`, `nc`, `ssh`, `curl`, `pkg`, `id`, `su`, `sudo`, `uname [-a]`, `env`, `export`, `unset`, `alias`, `unalias`, `history`, `which`, `help`, `man`, `clear`, `reset`, `reboot`

