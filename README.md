# Terminal-L0L

Consola virtual tipo POSIX desarrollada en **Rust + WebAssembly (`wasm-bindgen`)** con sistema de archivos jerárquico en memoria, intérprete de tuberías y redirecciones, variables de entorno, alias y una interfaz web de escritorio.

---

## Arquitectura del proyecto

```text
.
├── Cargo.toml           # Configuración del crate Rust (cdylib + rlib)
├── src/
│   ├── lib.rs           # API pública #[wasm_bindgen] (Session) y pruebas unitarias
│   ├── parser.rs        # Lexer/parser (comillas, escapes, $VAR, |, >, >>, ;, &&, ||)
│   ├── vfs.rs           # Sistema de archivos virtual (permisos, glob, copia recursiva)
│   └── commands.rs      # Implementación de más de 35 comandos POSIX y páginas man
├── index.html           # Interfaz web (consola + explorador + árbol + referencia)
├── css/style.css        # Tema oscuro/claro, tipografía tabular y diseño responsivo
├── js/
│   ├── app.js           # Controlador de interfaz, autocompletado Tab e historial
│   └── terminal.js      # Espejo exacto en ES Modules cuando aún no se compila pkg/
├── server.js            # Servidor estático Express en el puerto 3000
└── package.json         # Scripts de Node.js (dev, start, build, lint)
```

---

## Requisitos para compilar Rust / WebAssembly

1. **Rust y Cargo** (a través de `rustup`):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
2. **Target WebAssembly**:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
3. **wasm-pack** (para generar el paquete `./pkg/terminal.js` y `.wasm`):
   ```bash
   cargo install wasm-pack
   ```
4. **Node.js 22+** (opcional, para servir la aplicación con `server.js`).

---

## Arrancar y probar con Cargo

### Ejecutar las pruebas unitarias en Rust

```bash
cargo test
```

Esto ejecuta toda la suite de pruebas en `src/lib.rs` (navegación, tuberías, redirecciones, encadenamiento `&&`/`||`, `cp -r`, `mv`, `find`, `chmod` y aislamiento de sesiones).

### Verificar compilación y formato del crate

```bash
cargo check
cargo clippy --all-targets
```

### Compilar el módulo WebAssembly (`pkg/`)

Para desarrollo:

```bash
wasm-pack build --target web --dev
```

Para producción (binario optimizado por tamaño y LTO):

```bash
wasm-pack build --target web --release
```

Al generar la carpeta `pkg/`, `js/app.js` detecta y carga automáticamente `../pkg/terminal.js` (WebAssembly compilado desde Rust). Si `pkg/` no está presente, utiliza `js/terminal.js` como motor compatible.

---

## Arrancar el servidor web local

Con **Node.js**:

```bash
npm install
npm run dev
```

Luego abre `http://localhost:3000` en tu navegador.

O con cualquier servidor HTTP estático tras ejecutar `wasm-pack build --target web`:

```bash
python3 -m http.server 3000
```

---

## Comandos disponibles

### Navegación e inspección
| Comando | Uso | Descripción |
| :--- | :--- | :--- |
| `pwd` | `pwd` | Imprime el directorio de trabajo actual |
| `cd` | `cd [ruta \| ~ \| -]` | Cambia de directorio (soporta `$HOME` y `$OLDPWD`) |
| `ls` | `ls [-a] [-l] [ruta...]` | Lista archivos y directorios (soporta permisos y tamaños) |
| `tree` | `tree [-L nivel] [ruta]` | Muestra el árbol jerárquico de archivos |
| `find` | `find [ruta] [-name patron] [-type f\|d]` | Busca nodos recursivamente con comodines `*` y `?` |
| `stat` | `stat <ruta>` | Muestra permisos octales, tipo, tamaño y marca |
| `du` | `du [ruta...]` | Calcula el uso de bytes recursivamente |

### Archivos y directorios
| Comando | Uso | Descripción |
| :--- | :--- | :--- |
| `mkdir` | `mkdir [-p] <dir...>` | Crea directorios (`-p` crea rutas padres) |
| `rmdir` | `rmdir <dir...>` | Elimina directorios vacíos |
| `touch` | `touch <archivo...>` | Crea archivos vacíos o actualiza su marca |
| `cat` | `cat [-n] [archivo...]` | Imprime archivos o entrada estándar (`-n` numera líneas) |
| `cp` | `cp [-r] <origen> <destino>` | Copia archivos o subárboles de directorios |
| `mv` | `mv <origen> <destino>` | Mueve o renombra archivos y directorios |
| `rm` | `rm [-r] [-f] <ruta...>` | Elimina archivos o subárboles (`/` está protegido) |
| `chmod` | `chmod <modo> <ruta>` | Cambia permisos octales (ej. `chmod 755 script.sh`) |

### Texto, tuberías y redirección
| Comando | Uso | Descripción |
| :--- | :--- | :--- |
| `echo` | `echo [-n] [texto...]` | Imprime texto con expansión de variables |
| `grep` | `grep [-i] [-n] [-v] <patron> [archivo]` | Filtra líneas por patrón |
| `head` | `head [-n N] [archivo]` | Primeras `N` líneas |
| `tail` | `tail [-n N] [archivo]` | Últimas `N` líneas |
| `wc` | `wc [-l] [-w] [-c] [archivo]` | Cuenta líneas, palabras y bytes |
| `sort` | `sort [-r] [-u] [archivo]` | Ordena líneas alfabéticamente |
| `uniq` | `uniq [archivo]` | Elimina duplicados consecutivos |
| `nl` | `nl [archivo]` | Numera líneas |

### Entorno, manuales y sistema
- `help` / `man <comando>` / `which <comando>`
- `env` / `export CLAVE=VALOR` / `unset CLAVE`
- `alias [nombre=comando]` / `unalias <nombre>`
- `history` / `whoami` / `hostname` / `uname [-a]` / `date`
- Comandos de interfaz: `clear`, `reset`

---

## Características de la shell

- **Tuberías (`|`)**: `cat /docs/guia.txt | grep -i archivo | wc -l`
- **Redirecciones (`>` y `>>`)**: `ls -la > listado.txt`, `echo "nota" >> notas.txt`
- **Encadenamiento**: `;` (secuencial), `&&` (si éxito), `||` (si error)
- **Variables y comillas**: `'literal'`, `"expande $VAR"`, escapes `\n`, `\t`, `\\`
- **Autocompletado (`Tab`)**: completa comandos, alias y rutas del sistema virtual
- **Atajos de teclado**: `↑`/`↓` (historial), `Ctrl+L` (limpiar), `Ctrl+U` (borrar línea), `Ctrl+C` (cancelar)
