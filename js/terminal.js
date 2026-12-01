const COMMAND_LIST = [
  ['help', 'help', 'Muestra la lista de comandos disponibles'],
  ['man', 'man <comando>', 'Muestra el manual detallado de un comando'],
  ['pwd', 'pwd', 'Imprime la ruta del directorio actual'],
  ['cd', 'cd [directorio]', 'Cambia el directorio actual (soporta ~ y -)'],
  ['ls', 'ls [-a] [-l] [ruta...]', 'Lista el contenido de un directorio'],
  ['tree', 'tree [-L nivel] [ruta]', 'Muestra la jerarquía de archivos en árbol'],
  ['find', 'find [ruta] [-name patron] [-type f|d]', 'Busca archivos y directorios'],
  ['stat', 'stat <ruta>', 'Muestra metadatos y permisos de un nodo'],
  ['du', 'du [ruta]', 'Calcula el tamaño en bytes de archivos o directorios'],
  ['mkdir', 'mkdir [-p] <dir...>', 'Crea uno o varios directorios'],
  ['rmdir', 'rmdir <dir...>', 'Elimina directorios vacíos'],
  ['touch', 'touch <archivo...>', 'Crea archivos vacíos o actualiza su marca'],
  ['cat', 'cat [-n] [archivo...]', 'Muestra contenido de archivos o entrada estándar'],
  ['cp', 'cp [-r] <origen> <destino>', 'Copia archivos o directorios'],
  ['mv', 'mv <origen> <destino>', 'Mueve o renombra archivos o directorios'],
  ['rm', 'rm [-r] [-f] <ruta...>', 'Elimina archivos o directorios'],
  ['chmod', 'chmod <modo> <ruta>', 'Modifica los permisos octales (ej. 755, 644)'],
  ['echo', 'echo [-n] [texto...]', 'Imprime texto en pantalla o hacia redirección'],
  ['grep', 'grep [-i] [-n] [-v] <patron> [archivo]', 'Filtra líneas que coinciden con un patrón'],
  ['head', 'head [-n N] [archivo]', 'Muestra las primeras N líneas'],
  ['tail', 'tail [-n N] [archivo]', 'Muestra las últimas N líneas'],
  ['wc', 'wc [-l] [-w] [-c] [archivo]', 'Cuenta líneas, palabras y bytes'],
  ['sort', 'sort [-r] [-u] [archivo]', 'Ordena líneas alfabéticamente'],
  ['uniq', 'uniq [archivo]', 'Elimina líneas duplicadas consecutivas'],
  ['nl', 'nl [archivo]', 'Numera líneas de la entrada o archivo'],
  ['env', 'env', 'Muestra todas las variables de entorno'],
  ['export', 'export CLAVE=VALOR', 'Define o actualiza una variable de entorno'],
  ['unset', 'unset CLAVE', 'Elimina una variable de entorno'],
  ['alias', 'alias [nombre=comando]', 'Lista o define alias de comandos'],
  ['unalias', 'unalias <nombre>', 'Elimina un alias definido'],
  ['history', 'history', 'Muestra el historial de comandos de la sesión'],
  ['which', 'which <comando>', 'Indica la resolución de un comando o alias'],
  ['whoami', 'whoami', 'Muestra el usuario actual de la sesión'],
  ['hostname', 'hostname', 'Muestra el nombre del host virtual'],
  ['uname', 'uname [-a]', 'Muestra información del sistema'],
  ['date', 'date', 'Muestra la marca lógica actual del entorno'],
];

const COMMAND_SET = new Set(COMMAND_LIST.map(([name]) => name));
const utf8Len = text => new TextEncoder().encode(text).length;

function parentOf(path) {
  if (path === '/') return '/';
  const idx = path.lastIndexOf('/');
  return idx <= 0 ? '/' : path.slice(0, idx);
}

function fileName(path) {
  if (path === '/') return '/';
  const idx = path.lastIndexOf('/');
  return idx === -1 ? path : path.slice(idx + 1);
}

function formatMode(node) {
  const prefix = node.type === 'dir' ? 'd' : '-';
  let out = prefix;
  for (const shift of [6, 3, 0]) {
    const bits = (node.mode >> shift) & 0o7;
    out += bits & 4 ? 'r' : '-';
    out += bits & 2 ? 'w' : '-';
    out += bits & 1 ? 'x' : '-';
  }
  return out;
}

function globMatch(pattern, text) {
  const p = Array.from(pattern);
  const t = Array.from(text);
  let pi = 0;
  let ti = 0;
  let starP = -1;
  let starT = 0;
  while (ti < t.length) {
    if (pi < p.length && (p[pi] === '?' || p[pi] === t[ti])) {
      pi += 1;
      ti += 1;
    } else if (pi < p.length && p[pi] === '*') {
      starP = pi;
      starT = ti;
      pi += 1;
    } else if (starP !== -1) {
      pi = starP + 1;
      starT += 1;
      ti = starT;
    } else {
      return false;
    }
  }
  while (pi < p.length && p[pi] === '*') pi += 1;
  return pi === p.length;
}

function expandVarAt(chars, idx, env) {
  if (idx + 1 >= chars.length) return null;
  if (chars[idx + 1] === '{') {
    const end = chars.indexOf('}', idx + 2);
    if (end !== -1 && end > idx + 2) {
      const key = chars.slice(idx + 2, end).join('');
      return { value: env.get(key) ?? '', nextIndex: end + 1 };
    }
    return null;
  }
  if (/[A-Za-z0-9_]/.test(chars[idx + 1])) {
    let j = idx + 1;
    while (j < chars.length && /[A-Za-z0-9_]/.test(chars[j])) j += 1;
    const key = chars.slice(idx + 1, j).join('');
    return { value: env.get(key) ?? '', nextIndex: j };
  }
  return null;
}

function splitChain(input) {
  const chars = Array.from(input);
  const items = [];
  let current = '';
  let quote = null;
  let i = 0;

  while (i < chars.length) {
    const ch = chars[i];
    if (quote !== null) {
      current += ch;
      if (ch === quote) {
        quote = null;
      } else if (quote === '"' && ch === '\\' && i + 1 < chars.length) {
        current += chars[i + 1];
        i += 2;
        continue;
      }
      i += 1;
      continue;
    }

    if (ch === '\'' || ch === '"') {
      quote = ch;
      current += ch;
      i += 1;
    } else if (ch === '\\') {
      if (i + 1 >= chars.length) {
        throw new Error('Escape incompleto al final de la línea');
      }
      current += ch + chars[i + 1];
      i += 2;
    } else if (ch === '#' && (current.trim() === '' || /\s$/.test(current))) {
      break;
    } else if (ch === ';') {
      const trimmed = current.trim();
      current = '';
      if (trimmed) items.push({ rawPipeline: trimmed, nextOp: 'seq' });
      i += 1;
    } else if (ch === '&' && chars[i + 1] === '&') {
      const trimmed = current.trim();
      current = '';
      if (!trimmed) throw new Error("Error de sintaxis cerca de '&&'");
      items.push({ rawPipeline: trimmed, nextOp: 'and' });
      i += 2;
    } else if (ch === '|' && chars[i + 1] === '|') {
      const trimmed = current.trim();
      current = '';
      if (!trimmed) throw new Error("Error de sintaxis cerca de '||'");
      items.push({ rawPipeline: trimmed, nextOp: 'or' });
      i += 2;
    } else {
      current += ch;
      i += 1;
    }
  }

  if (quote !== null) {
    throw new Error('Falta cerrar una comilla');
  }

  const trimmed = current.trim();
  if (trimmed) {
    items.push({ rawPipeline: trimmed, nextOp: null });
  } else if (items.length > 0 && (items[items.length - 1].nextOp === 'and' || items[items.length - 1].nextOp === 'or')) {
    throw new Error("Falta un comando después de '&&' o '||'");
  }
  return items;
}

function tokenize(input, env) {
  const tokens = [];
  const chars = Array.from(input);
  let word = '';
  let hasWord = false;
  let anyQuoted = false;
  let quote = null;
  let i = 0;

  const flush = () => {
    if (hasWord) {
      tokens.push({ type: 'word', value: word, quoted: anyQuoted });
      word = '';
      hasWord = false;
      anyQuoted = false;
    }
  };

  while (i < chars.length) {
    const ch = chars[i];
    if (quote !== null) {
      if (ch === quote) {
        quote = null;
      } else if (quote === '"' && ch === '\\' && i + 1 < chars.length) {
        const next = chars[i + 1];
        if (next === '"' || next === '\\' || next === '$') {
          word += next;
          i += 2;
          continue;
        } else if (next === 'n') {
          word += '\n';
          i += 2;
          continue;
        } else if (next === 't') {
          word += '\t';
          i += 2;
          continue;
        } else {
          word += ch;
        }
      } else if (quote === '"' && ch === '$') {
        const exp = expandVarAt(chars, i, env);
        if (exp) {
          word += exp.value;
          i = exp.nextIndex;
          continue;
        }
        word += ch;
      } else {
        word += ch;
      }
      i += 1;
      continue;
    }

    if (ch === '\'' || ch === '"') {
      quote = ch;
      hasWord = true;
      anyQuoted = true;
      i += 1;
    } else if (ch === '\\') {
      if (i + 1 >= chars.length) {
        throw new Error('Escape incompleto al final de la línea');
      }
      const next = chars[i + 1];
      if (next === 'n') word += '\n';
      else if (next === 't') word += '\t';
      else word += next;
      hasWord = true;
      anyQuoted = true;
      i += 2;
    } else if (/\s/.test(ch)) {
      flush();
      i += 1;
    } else if (ch === '|') {
      flush();
      tokens.push({ type: 'pipe' });
      i += 1;
    } else if (ch === '>') {
      flush();
      if (chars[i + 1] === '>') {
        tokens.push({ type: 'redirect', append: true });
        i += 2;
      } else {
        tokens.push({ type: 'redirect', append: false });
        i += 1;
      }
    } else if (ch === '$') {
      const exp = expandVarAt(chars, i, env);
      if (exp) {
        word += exp.value;
        hasWord = true;
        i = exp.nextIndex;
        continue;
      }
      word += '$';
      hasWord = true;
      i += 1;
    } else {
      word += ch;
      hasWord = true;
      i += 1;
    }
  }

  if (quote !== null) {
    throw new Error('Falta cerrar una comilla');
  }
  flush();
  return tokens;
}

function parsePipeline(input, env, aliases) {
  const tokens = tokenize(input, env);
  const pipelineCmds = [];
  let currentArgs = [];
  let currentRedirect = null;

  for (let i = 0; i < tokens.length; i += 1) {
    const token = tokens[i];
    if (token.type === 'word') {
      if (currentArgs.length === 0 && !token.quoted && aliases.has(token.value)) {
        const aliasTokens = tokenize(aliases.get(token.value), env);
        for (const at of aliasTokens) {
          if (at.type !== 'word') {
            throw new Error('Alias no puede contener operadores complejos');
          }
          currentArgs.push(at.value);
        }
      } else {
        currentArgs.push(token.value);
      }
    } else if (token.type === 'redirect') {
      if (currentArgs.length === 0) {
        throw new Error('Falta el comando antes de la redirección');
      }
      if (currentRedirect !== null) {
        throw new Error('Solo se permite una redirección por comando');
      }
      const next = tokens[i + 1];
      if (!next || next.type !== 'word') {
        throw new Error('Falta el archivo destino después de > o >>');
      }
      currentRedirect = { target: next.value, append: token.append };
      i += 1;
    } else if (token.type === 'pipe') {
      if (currentArgs.length === 0) {
        throw new Error("Error de sintaxis cerca de '|'");
      }
      if (currentRedirect !== null) {
        throw new Error("No se puede combinar redirección intermedia con '|'");
      }
      pipelineCmds.push({ args: currentArgs, redirect: currentRedirect });
      currentArgs = [];
      currentRedirect = null;
    }
  }

  if (currentArgs.length > 0) {
    pipelineCmds.push({ args: currentArgs, redirect: currentRedirect });
  } else if (pipelineCmds.length > 0) {
    throw new Error('Tubería incompleta al final del comando');
  }

  return pipelineCmds;
}

class ShellError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

function createInitialNodes() {
  return new Map([
    ['/', { type: 'dir', mode: 0o755, modifiedTick: 1 }],
    ['/docs', { type: 'dir', mode: 0o755, modifiedTick: 1 }],
    ['/etc', { type: 'dir', mode: 0o755, modifiedTick: 1 }],
    ['/home', { type: 'dir', mode: 0o755, modifiedTick: 1 }],
    ['/home/guest', { type: 'dir', mode: 0o755, modifiedTick: 1 }],
    ['/flag.txt', { type: 'file', content: 'FLAG{nocnoc_noc}', mode: 0o644, modifiedTick: 1 }],
    ['/readme.txt', { type: 'file', content: 'welcome :3', mode: 0o644, modifiedTick: 1 }],
    ['/etc/hostname', { type: 'file', content: 'terminal-wasm', mode: 0o644, modifiedTick: 1 }],
    [
      '/etc/motd',
      {
        type: 'file',
        content:
          "Terminal-L0L · Entorno virtual POSIX en memoria.\nUsa 'help' para ver comandos o 'man <comando>' para consultar su manual.",
        mode: 0o644,
        modifiedTick: 1,
      },
    ],
    [
      '/docs/guia.txt',
      {
        type: 'file',
        content:
          'Guía rápida de Terminal-L0L\n1. Navegación: pwd, cd, ls -la, tree, find\n2. Archivos: mkdir -p, touch, cat, cp -r, mv, rm -r, chmod\n3. Texto y tuberías: echo, grep, head, tail, wc, sort, uniq, nl\n4. Redirecciones: comando > archivo (sobrescribir) | comando >> archivo (añadir)\n5. Encadenamiento: cmd1 ; cmd2 | cmd1 && cmd2 | cmd1 || cmd2',
        mode: 0o644,
        modifiedTick: 1,
      },
    ],
    [
      '/home/guest/notas.txt',
      {
        type: 'file',
        content:
          'Notas de sesión\n- Los archivos viven en memoria durante la sesión.\n- Puedes usar Tab para autocompletar comandos y rutas.\n- Exporta tu sistema de archivos en JSON desde la barra superior.',
        mode: 0o644,
        modifiedTick: 1,
      },
    ],
  ]);
}

function manPage(cmd) {
  const pages = {
    ls: 'NOMBRE\n  ls - lista el contenido de directorios\n\nSINOPSIS\n  ls [-a] [-l] [ruta...]\n\nOPCIONES\n  -a  Incluye entradas ocultas (. y ..)\n  -l  Formato largo con permisos y tamaño en bytes',
    cd: "NOMBRE\n  cd - cambia el directorio de trabajo\n\nSINOPSIS\n  cd [directorio]\n\nDETALLES\n  Sin argumentos vuelve a $HOME (~). Con '-' regresa al directorio anterior ($OLDPWD).",
    tree: 'NOMBRE\n  tree - visualiza la estructura en árbol\n\nSINOPSIS\n  tree [-L nivel] [ruta]\n\nOPCIONES\n  -L nivel  Limita la profundidad máxima de directorios',
    find: "NOMBRE\n  find - busca archivos y directorios recursivamente\n\nSINOPSIS\n  find [ruta] [-name patron] [-type f|d]\n\nEJEMPLOS\n  find / -name '*.txt'\n  find /docs -type f",
    mkdir: 'NOMBRE\n  mkdir - crea directorios\n\nSINOPSIS\n  mkdir [-p] <dir...>\n\nOPCIONES\n  -p  Crea directorios padres necesarios sin error si ya existen',
    rm: 'NOMBRE\n  rm - elimina archivos o directorios\n\nSINOPSIS\n  rm [-r] [-f] <ruta...>\n\nOPCIONES\n  -r  Elimina directorios y su contenido recursivamente\n  -f  Ignora archivos o rutas inexistentes',
    cp: 'NOMBRE\n  cp - copia archivos o directorios\n\nSINOPSIS\n  cp [-r] <origen> <destino>',
    mv: 'NOMBRE\n  mv - mueve o renombra archivos y directorios\n\nSINOPSIS\n  mv <origen> <destino>',
    grep: 'NOMBRE\n  grep - busca líneas que coinciden con un texto\n\nSINOPSIS\n  grep [-i] [-n] [-v] <patron> [archivo...]\n\nOPCIONES\n  -i  Ignora mayúsculas/minúsculas\n  -n  Muestra número de línea\n  -v  Invierte la coincidencia',
    wc: 'NOMBRE\n  wc - cuenta líneas, palabras y bytes\n\nSINOPSIS\n  wc [-l] [-w] [-c] [archivo...]',
    chmod: 'NOMBRE\n  chmod - cambia permisos octales\n\nSINOPSIS\n  chmod <modo> <ruta>\n\nEJEMPLO\n  chmod 755 /home/guest/notas.txt',
  };
  if (pages[cmd]) return pages[cmd];
  const entry = COMMAND_LIST.find(([name]) => name === cmd);
  if (!entry) return null;
  return `NOMBRE\n  ${entry[0]} - ${entry[2]}\n\nSINOPSIS\n  ${entry[1]}`;
}

export class Session {
  #cwd = '/';
  #oldPwd = '/';
  #nodes = createInitialNodes();
  #tick = 2;
  #env = new Map([
    ['USER', 'guest'],
    ['HOME', '/home/guest'],
    ['PWD', '/'],
    ['OLDPWD', '/'],
    ['SHELL', '/bin/wasm-sh'],
    ['TERM', 'xterm-256color'],
    ['LANG', 'es_ES.UTF-8'],
    ['HOSTNAME', 'terminal-wasm'],
  ]);
  #aliases = new Map();
  #history = [];
  #failed = false;
  #lastExitCode = 0;

  cwd() {
    return this.#cwd;
  }

  entry_count() {
    return Math.max(0, this.#nodes.size - 1);
  }

  file_count() {
    let files = 0;
    for (const [path, node] of this.#nodes) {
      if (path !== '/' && node.type === 'file') files += 1;
    }
    return files;
  }

  dir_count() {
    let dirs = 0;
    for (const [path, node] of this.#nodes) {
      if (path !== '/' && node.type === 'dir') dirs += 1;
    }
    return dirs;
  }

  total_bytes() {
    let total = 0;
    for (const [path, node] of this.#nodes) {
      if (path !== '/' && node.type === 'file') total += utf8Len(node.content);
    }
    return total;
  }

  last_exit_code() {
    return this.#lastExitCode;
  }

  failed() {
    return this.#failed;
  }

  free() {}

  #home() {
    return this.#env.get('HOME') ?? '/home/guest';
  }

  #nextTick() {
    const t = this.#tick;
    this.#tick += 1;
    return t;
  }

  #requireDir(path) {
    const node = this.#nodes.get(path);
    if (!node) throw new ShellError(1, `No existe el directorio: ${path}`);
    if (node.type !== 'dir') throw new ShellError(1, `No es un directorio: ${path}`);
  }

  #resolve(rawPath) {
    if (!rawPath) throw new ShellError(1, 'La ruta está vacía');
    const home = this.#home();
    let expanded = rawPath;
    if (rawPath === '~') expanded = home;
    else if (rawPath.startsWith('~/')) expanded = `${home.replace(/\/+$/, '')}/${rawPath.slice(2)}`;

    let current = expanded.startsWith('/') ? '/' : this.#cwd;
    for (const part of expanded.split('/').filter(Boolean)) {
      this.#requireDir(current);
      if (part === '.') continue;
      if (part === '..') {
        const pos = Math.max(current.lastIndexOf('/'), 1);
        current = current.slice(0, pos);
      } else {
        if (current !== '/') current += '/';
        current += part;
      }
    }
    if (expanded.endsWith('/') && expanded !== '/') {
      this.#requireDir(current);
    }
    return current;
  }

  #children(path) {
    const base = path.replace(/\/+$/, '');
    const prefix = `${base}/`;
    const keys = Array.from(this.#nodes.keys()).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    const result = [];
    for (const key of keys) {
      if (!key.startsWith(prefix)) continue;
      const name = key.slice(prefix.length);
      if (name.length > 0 && !name.includes('/')) result.push(name);
    }
    return result;
  }

  #writeFile(path, content, append) {
    const existing = this.#nodes.get(path);
    if (existing?.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
    const tick = this.#nextTick();
    if (existing) {
      existing.content = append ? existing.content + content : content;
      existing.modifiedTick = tick;
    } else {
      this.#nodes.set(path, { type: 'file', content, mode: 0o644, modifiedTick: tick });
    }
  }

  execute(input) {
    const trimmed = input.trim();
    if (trimmed) {
      this.#history.push(trimmed);
      if (this.#history.length > 200) this.#history.shift();
    }

    try {
      const chain = splitChain(input);
      if (chain.length === 0) {
        this.#failed = false;
        this.#lastExitCode = 0;
        return '';
      }
      const out = this.#executeChain(chain);
      this.#failed = false;
      return out;
    } catch (error) {
      this.#failed = true;
      if (error instanceof ShellError) {
        this.#lastExitCode = error.code;
        return error.message;
      }
      this.#lastExitCode = 2;
      return error instanceof Error ? error.message : String(error);
    }
  }

  #executeChain(chain) {
    const outputs = [];
    let lastOk = true;
    let lastErr = null;

    for (let idx = 0; idx < chain.length; idx += 1) {
      const shouldRun =
        idx === 0
          ? true
          : chain[idx - 1].nextOp === 'and'
            ? lastOk
            : chain[idx - 1].nextOp === 'or'
              ? !lastOk
              : true;
      if (!shouldRun) continue;

      try {
        const commands = parsePipeline(chain[idx].rawPipeline, this.#env, this.#aliases);
        const out = this.#executePipeline(commands);
        lastOk = true;
        lastErr = null;
        this.#lastExitCode = 0;
        if (out) outputs.push(out);
      } catch (err) {
        lastOk = false;
        const code = err instanceof ShellError ? err.code : 2;
        this.#lastExitCode = code;
        lastErr = new ShellError(code, err instanceof Error ? err.message : String(err));
      }
    }

    if (lastErr) {
      if (outputs.length === 0) throw lastErr;
      throw new ShellError(lastErr.code, `${outputs.join('\n')}\n${lastErr.message}`);
    }
    return outputs.join('\n');
  }

  #executePipeline(commands) {
    let stdin = '';
    for (let idx = 0; idx < commands.length; idx += 1) {
      const cmd = commands[idx];
      const out = this.#executeSimple(cmd, idx === 0 ? null : stdin);
      if (cmd.redirect) {
        const target = this.#resolve(cmd.redirect.target);
        const content =
          out === '' || out.endsWith('\n') || cmd.args[0] === 'echo' ? out : `${out}\n`;
        this.#writeFile(target, content, cmd.redirect.append);
        stdin = '';
      } else if (idx + 1 === commands.length) {
        return out;
      } else {
        stdin = out;
      }
    }
    return '';
  }

  #readInputOrFiles(paths, stdin) {
    if (paths.length === 0) return stdin ?? '';
    const chunks = [];
    for (const raw of paths) {
      const path = this.#resolve(raw);
      const node = this.#nodes.get(path);
      if (!node) throw new ShellError(1, `No existe el archivo: ${path}`);
      if (node.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
      chunks.push(node.content);
    }
    return chunks.join('\n');
  }

  #executeSimple(cmd, stdin) {
    if (cmd.args.length === 0) return '';
    const [name, ...args] = cmd.args;

    switch (name) {
      case 'help': {
        if (args.length > 0) throw new ShellError(2, 'Uso: help');
        return [
          'Comandos disponibles:',
          ...COMMAND_LIST.map(([, usage, desc]) => `${usage.padEnd(42, ' ')} ${desc}`),
        ].join('\n');
      }
      case 'man': {
        if (args.length !== 1) throw new ShellError(2, 'Uso: man <comando>');
        const page = manPage(args[0]);
        if (!page) throw new ShellError(1, `No hay manual para '${args[0]}'`);
        return page;
      }
      case 'pwd': {
        if (args.length > 0) throw new ShellError(2, 'Uso: pwd');
        return this.#cwd;
      }
      case 'cd': {
        if (args.length > 1) throw new ShellError(2, 'Uso: cd [directorio]');
        const raw = args.length === 0 ? this.#home() : args[0] === '-' ? this.#oldPwd : args[0];
        const target = this.#resolve(raw);
        this.#requireDir(target);
        this.#oldPwd = this.#cwd;
        this.#cwd = target;
        this.#env.set('OLDPWD', this.#oldPwd);
        this.#env.set('PWD', target);
        return '';
      }
      case 'ls':
        return this.#cmdLs(args);
      case 'tree':
        return this.#cmdTree(args);
      case 'find':
        return this.#cmdFind(args);
      case 'stat':
        return this.#cmdStat(args);
      case 'du':
        return this.#cmdDu(args);
      case 'mkdir':
        return this.#cmdMkdir(args);
      case 'rmdir':
        return this.#cmdRmdir(args);
      case 'touch': {
        if (args.length === 0) throw new ShellError(2, 'Uso: touch <archivo...>');
        for (const raw of args) {
          const path = this.#resolve(raw);
          this.#requireDir(parentOf(path));
          const existing = this.#nodes.get(path);
          if (existing?.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
          const tick = this.#nextTick();
          if (existing) existing.modifiedTick = tick;
          else this.#nodes.set(path, { type: 'file', content: '', mode: 0o644, modifiedTick: tick });
        }
        return '';
      }
      case 'cat':
        return this.#cmdCat(args, stdin);
      case 'cp':
        return this.#cmdCp(args);
      case 'mv':
        return this.#cmdMv(args);
      case 'rm':
        return this.#cmdRm(args);
      case 'chmod':
        return this.#cmdChmod(args);
      case 'echo': {
        const rest = args[0] === '-n' ? args.slice(1) : args;
        return rest.join(' ');
      }
      case 'grep':
        return this.#cmdGrep(args, stdin);
      case 'head':
        return this.#cmdHeadTail(args, stdin, true);
      case 'tail':
        return this.#cmdHeadTail(args, stdin, false);
      case 'wc':
        return this.#cmdWc(args, stdin);
      case 'sort':
        return this.#cmdSort(args, stdin);
      case 'uniq': {
        const text = this.#readInputOrFiles(args, stdin);
        if (!text) return '';
        const out = [];
        for (const line of text.split(/\r?\n/)) {
          if (out[out.length - 1] !== line) out.push(line);
        }
        return out.join('\n');
      }
      case 'nl': {
        const text = this.#readInputOrFiles(args, stdin);
        if (!text) return '';
        return text
          .split(/\r?\n/)
          .map((l, i) => `${String(i + 1).padStart(4, ' ')}  ${l}`)
          .join('\n');
      }
      case 'env': {
        if (args.length > 0) throw new ShellError(2, 'Uso: env');
        return Array.from(this.#env.entries())
          .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
          .map(([k, v]) => `${k}=${v}`)
          .join('\n');
      }
      case 'export': {
        if (args.length === 0) {
          return Array.from(this.#env.entries())
            .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
            .map(([k, v]) => `export ${k}="${v}"`)
            .join('\n');
        }
        for (const arg of args) {
          const eq = arg.indexOf('=');
          if (eq === -1) throw new ShellError(2, 'Uso: export CLAVE=VALOR');
          const key = arg.slice(0, eq);
          const val = arg.slice(eq + 1);
          if (!key || !/^[A-Za-z0-9_]+$/.test(key)) {
            throw new ShellError(1, `Nombre de variable inválido: '${key}'`);
          }
          this.#env.set(key, val);
        }
        return '';
      }
      case 'unset': {
        if (args.length === 0) throw new ShellError(2, 'Uso: unset <CLAVE...>');
        for (const k of args) this.#env.delete(k);
        return '';
      }
      case 'alias': {
        if (args.length === 0) {
          if (this.#aliases.size === 0) return 'Sin alias definidos.';
          return Array.from(this.#aliases.entries())
            .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
            .map(([k, v]) => `alias ${k}='${v}'`)
            .join('\n');
        }
        for (const arg of args) {
          const eq = arg.indexOf('=');
          if (eq !== -1) {
            const key = arg.slice(0, eq);
            const val = arg.slice(eq + 1);
            if (!key) throw new ShellError(2, 'Uso: alias nombre=comando');
            this.#aliases.set(key, val);
          } else if (this.#aliases.has(arg)) {
            return `alias ${arg}='${this.#aliases.get(arg)}'`;
          } else {
            throw new ShellError(1, `Alias no encontrado: ${arg}`);
          }
        }
        return '';
      }
      case 'unalias': {
        if (args.length !== 1) throw new ShellError(2, 'Uso: unalias <nombre>');
        if (!this.#aliases.delete(args[0])) {
          throw new ShellError(1, `Alias no encontrado: ${args[0]}`);
        }
        return '';
      }
      case 'history': {
        if (args.length > 0) throw new ShellError(2, 'Uso: history');
        return this.#history
          .map((cmd, i) => `${String(i + 1).padStart(4, ' ')}  ${cmd}`)
          .join('\n');
      }
      case 'which': {
        if (args.length !== 1) throw new ShellError(2, 'Uso: which <comando>');
        const q = args[0];
        if (this.#aliases.has(q)) return `${q}: alias de '${this.#aliases.get(q)}'`;
        if (q === 'clear' || q === 'reset') return `${q}: comando integrado de interfaz`;
        if (COMMAND_SET.has(q)) return `/bin/${q}`;
        throw new ShellError(1, `${q} no encontrado`);
      }
      case 'whoami':
        return this.#env.get('USER') ?? 'guest';
      case 'hostname':
        return this.#env.get('HOSTNAME') ?? 'terminal-wasm';
      case 'uname':
        return args[0] === '-a'
          ? 'WasmOS terminal-wasm 0.2.0 wasm32-unknown-unknown Rust/WASM'
          : 'WasmOS';
      case 'date':
        return `Tick lógico #${this.#tick}`;
      default:
        throw new ShellError(127, `Comando desconocido: ${name}`);
    }
  }

  #cmdLs(args) {
    let longFmt = false;
    let showAll = false;
    const targets = [];
    for (const arg of args) {
      if (arg.startsWith('-') && arg.length > 1) {
        for (const ch of arg.slice(1)) {
          if (ch === 'l') longFmt = true;
          else if (ch === 'a') showAll = true;
          else throw new ShellError(2, `Opción inválida en ls: -${ch}`);
        }
      } else {
        targets.push(arg);
      }
    }
    if (targets.length === 0) targets.push('.');
    const multi = targets.length > 1;
    const sections = [];

    for (const raw of targets) {
      const path = this.#resolve(raw);
      const node = this.#nodes.get(path);
      if (!node) throw new ShellError(1, `No existe: ${path}`);
      if (node.type !== 'dir') {
        sections.push(
          longFmt
            ? `${formatMode(node)}  ${String(utf8Len(node.content)).padStart(6, ' ')}  ${fileName(path)}`
            : fileName(path)
        );
        continue;
      }

      const entries = [];
      if (showAll) {
        entries.push(['.', this.#nodes.get(path)]);
        entries.push(['..', this.#nodes.get(parentOf(path))]);
      }
      for (const childName of this.#children(path)) {
        const full = path === '/' ? `/${childName}` : `${path}/${childName}`;
        entries.push([childName, this.#nodes.get(full)]);
      }

      const body = longFmt
        ? entries
            .map(([n, item]) => {
              const display = item.type === 'dir' && n !== '.' && n !== '..' ? `${n}/` : n;
              const size = item.type === 'dir' ? 0 : utf8Len(item.content);
              return `${formatMode(item)}  ${String(size).padStart(6, ' ')}  ${display}`;
            })
            .join('\n')
        : entries
            .map(([n, item]) => (item.type === 'dir' && n !== '.' && n !== '..' ? `${n}/` : n))
            .join('  ');

      sections.push(multi ? `${path}:\n${body}` : body);
    }
    return sections.join('\n\n');
  }

  #cmdTree(args) {
    let maxDepth = null;
    let target = null;
    for (let i = 0; i < args.length; i += 1) {
      if (args[i] === '-L') {
        const val = args[i + 1];
        if (val === undefined) throw new ShellError(2, 'Uso: tree [-L nivel] [ruta]');
        const parsed = Number(val);
        if (!Number.isInteger(parsed) || parsed < 0) throw new ShellError(2, `Nivel inválido: ${val}`);
        maxDepth = parsed;
        i += 1;
      } else if (target === null) {
        target = args[i];
      } else {
        throw new ShellError(2, 'Uso: tree [-L nivel] [ruta]');
      }
    }

    const path = this.#resolve(target ?? '.');
    this.#requireDir(path);
    const lines = [path];
    const counts = { dirs: 0, files: 0 };
    this.#appendTree(path, '', 0, maxDepth, lines, counts);
    lines.push('', `${counts.dirs} directorios, ${counts.files} archivos`);
    return lines.join('\n');
  }

  #appendTree(path, prefix, depth, maxDepth, lines, counts) {
    if (maxDepth !== null && depth >= maxDepth) return;
    const children = this.#children(path);
    const base = path.replace(/\/+$/, '');
    for (let i = 0; i < children.length; i += 1) {
      const name = children[i];
      const last = i + 1 === children.length;
      const branch = last ? '└── ' : '├── ';
      const child = `${base}/${name}`;
      if (this.#nodes.get(child)?.type === 'dir') {
        counts.dirs += 1;
        lines.push(`${prefix}${branch}${name}/`);
        const indent = last ? '    ' : '│   ';
        this.#appendTree(child, `${prefix}${indent}`, depth + 1, maxDepth, lines, counts);
      } else {
        counts.files += 1;
        lines.push(`${prefix}${branch}${name}`);
      }
    }
  }

  #cmdFind(args) {
    let root = '.';
    let namePat = null;
    let typeFilter = null;
    for (let i = 0; i < args.length; i += 1) {
      if (args[i] === '-name') {
        if (args[i + 1] === undefined) throw new ShellError(2, 'Falta el patrón después de -name');
        namePat = args[i + 1];
        i += 1;
      } else if (args[i] === '-type') {
        const t = args[i + 1];
        if (t === undefined) throw new ShellError(2, 'Falta f o d después de -type');
        if (t !== 'f' && t !== 'd') {
          throw new ShellError(2, `Tipo desconocido en -type: ${t} (usa f o d)`);
        }
        typeFilter = t;
        i += 1;
      } else if (args[i].startsWith('-')) {
        throw new ShellError(2, `Opción desconocida en find: ${args[i]}`);
      } else {
        root = args[i];
      }
    }

    const start = this.#resolve(root);
    if (!this.#nodes.has(start)) throw new ShellError(1, `No existe la ruta: ${start}`);
    const prefix = start === '/' ? '/' : `${start}/`;
    const keys = Array.from(this.#nodes.keys()).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    const matches = [];
    for (const path of keys) {
      if (path !== start && !path.startsWith(prefix)) continue;
      const node = this.#nodes.get(path);
      if (typeFilter === 'd' && node.type !== 'dir') continue;
      if (typeFilter === 'f' && node.type !== 'file') continue;
      if (namePat !== null && !globMatch(namePat, fileName(path))) continue;
      matches.push(path);
    }
    return matches.join('\n');
  }

  #cmdStat(args) {
    if (args.length !== 1) throw new ShellError(2, 'Uso: stat <ruta>');
    const path = this.#resolve(args[0]);
    const node = this.#nodes.get(path);
    if (!node) throw new ShellError(1, `No existe la ruta: ${path}`);
    const kindLabel = node.type === 'dir' ? 'directorio' : 'archivo regular';
    const size = node.type === 'dir' ? 0 : utf8Len(node.content);
    const extra =
      node.type === 'dir'
        ? `Entradas directas: ${this.#children(path).length}`
        : `Líneas: ${node.content ? node.content.split(/\r?\n/).length : 0}`;
    return [
      `Ruta:       ${path}`,
      `Tipo:       ${kindLabel}`,
      `Permisos:   ${formatMode(node)} (${node.mode.toString(8).padStart(4, '0')})`,
      `Tamaño:     ${size} bytes`,
      extra,
      `Marca:      tick #${node.modifiedTick}`,
    ].join('\n');
  }

  #cmdDu(args) {
    const targets = args.length === 0 ? ['.'] : args;
    const lines = [];
    for (const raw of targets) {
      const path = this.#resolve(raw);
      const node = this.#nodes.get(path);
      if (!node) throw new ShellError(1, `No existe la ruta: ${path}`);
      let total = 0;
      if (node.type !== 'dir') {
        total = utf8Len(node.content);
      } else {
        const prefix = path === '/' ? '/' : `${path}/`;
        for (const [k, v] of this.#nodes) {
          if ((k === path || k.startsWith(prefix)) && v.type === 'file') {
            total += utf8Len(v.content);
          }
        }
      }
      lines.push(`${String(total).padStart(8, ' ')} B  ${path}`);
    }
    return lines.join('\n');
  }

  #cmdMkdir(args) {
    let parents = false;
    const dirs = [];
    for (const arg of args) {
      if (arg === '-p') parents = true;
      else if (arg.startsWith('-')) throw new ShellError(2, `Opción inválida en mkdir: ${arg}`);
      else dirs.push(arg);
    }
    if (dirs.length === 0) throw new ShellError(2, 'Uso: mkdir [-p] <directorio...>');
    for (const raw of dirs) {
      if (parents) {
        const home = this.#home();
        let expanded = raw;
        if (raw === '~') expanded = home;
        else if (raw.startsWith('~/')) expanded = `${home.replace(/\/+$/, '')}/${raw.slice(2)}`;
        let current = expanded.startsWith('/') ? '/' : this.#cwd;
        for (const part of expanded.split('/').filter(Boolean)) {
          if (part === '.') continue;
          if (part === '..') {
            current = current.slice(0, Math.max(current.lastIndexOf('/'), 1));
          } else {
            if (current !== '/') current += '/';
            current += part;
            const existing = this.#nodes.get(current);
            if (existing) {
              if (existing.type !== 'dir') throw new ShellError(1, `No es un directorio: ${current}`);
            } else {
              this.#nodes.set(current, { type: 'dir', mode: 0o755, modifiedTick: this.#nextTick() });
            }
          }
        }
      } else {
        const trimmed = raw.replace(/\/+$/, '');
        const path = this.#resolve(trimmed === '' ? raw : trimmed);
        if (this.#nodes.has(path)) throw new ShellError(1, `Ya existe: ${path}`);
        this.#requireDir(parentOf(path));
        this.#nodes.set(path, { type: 'dir', mode: 0o755, modifiedTick: this.#nextTick() });
      }
    }
    return '';
  }

  #cmdRmdir(args) {
    if (args.length === 0) throw new ShellError(2, 'Uso: rmdir <directorio...>');
    for (const raw of args) {
      const path = this.#resolve(raw);
      if (path === '/') throw new ShellError(1, "No se puede eliminar la raíz '/'");
      this.#requireDir(path);
      if (this.#children(path).length > 0) {
        throw new ShellError(1, `El directorio no está vacío: ${path}`);
      }
      this.#nodes.delete(path);
    }
    return '';
  }

  #cmdCat(args, stdin) {
    let numberLines = false;
    const files = [];
    for (const arg of args) {
      if (arg === '-n') numberLines = true;
      else if (arg.startsWith('-')) throw new ShellError(2, `Opción inválida en cat: ${arg}`);
      else files.push(arg);
    }
    const text = this.#readInputOrFiles(files, stdin);
    if (!numberLines || !text) return text;
    return text
      .split(/\r?\n/)
      .map((l, i) => `${String(i + 1).padStart(4, ' ')}  ${l}`)
      .join('\n');
  }

  #copyNode(src, dst, recursive) {
    if (src === dst) throw new ShellError(1, `'${src}' y '${dst}' son el mismo archivo`);
    const srcNode = this.#nodes.get(src);
    if (!srcNode) throw new ShellError(1, `No existe el origen: ${src}`);

    const dstNode = this.#nodes.get(dst);
    const finalDst =
      dstNode?.type === 'dir'
        ? dst === '/'
          ? `/${fileName(src)}`
          : `${dst}/${fileName(src)}`
        : dst;

    if (srcNode.type === 'dir') {
      if (!recursive) throw new ShellError(1, `Omitiendo directorio '${src}' (usa -r)`);
      if (finalDst === src || finalDst.startsWith(`${src}/`)) {
        throw new ShellError(1, `No se puede copiar un directorio dentro de sí mismo: ${src}`);
      }
      const prefix = src === '/' ? '/' : `${src}/`;
      const toCopy = Array.from(this.#nodes.entries()).filter(
        ([k]) => k === src || k.startsWith(prefix)
      );
      const tick = this.#nextTick();
      for (const [k, node] of toCopy) {
        const suffix = k.slice(src.length);
        const targetPath = finalDst === '/' ? suffix : `${finalDst}${suffix}`;
        this.#nodes.set(targetPath, { ...node, modifiedTick: tick });
      }
    } else {
      this.#requireDir(parentOf(finalDst));
      this.#nodes.set(finalDst, { ...srcNode, modifiedTick: this.#nextTick() });
    }
  }

  #removeSubtree(path, recursive) {
    if (path === '/') throw new ShellError(1, "No se puede eliminar la raíz '/'");
    const node = this.#nodes.get(path);
    if (!node) throw new ShellError(1, `No existe la ruta: ${path}`);
    if (node.type === 'dir') {
      if (!recursive) throw new ShellError(1, `Es un directorio (usa -r): ${path}`);
      const prefix = `${path}/`;
      for (const key of Array.from(this.#nodes.keys())) {
        if (key === path || key.startsWith(prefix)) this.#nodes.delete(key);
      }
    } else {
      this.#nodes.delete(path);
    }
  }

  #cmdCp(args) {
    let recursive = false;
    const paths = [];
    for (const arg of args) {
      if (arg === '-r' || arg === '-R') recursive = true;
      else if (arg.startsWith('-')) throw new ShellError(2, `Opción inválida en cp: ${arg}`);
      else paths.push(arg);
    }
    if (paths.length !== 2) throw new ShellError(2, 'Uso: cp [-r] <origen> <destino>');
    this.#copyNode(this.#resolve(paths[0]), this.#resolve(paths[1]), recursive);
    return '';
  }

  #cmdMv(args) {
    if (args.length !== 2) throw new ShellError(2, 'Uso: mv <origen> <destino>');
    const src = this.#resolve(args[0]);
    if (src === '/') throw new ShellError(1, "No se puede mover la raíz '/'");
    if (this.#cwd === src || this.#cwd.startsWith(`${src}/`)) {
      throw new ShellError(1, 'No se puede mover el directorio de trabajo actual');
    }
    const dst = this.#resolve(args[1]);
    this.#copyNode(src, dst, true);
    this.#removeSubtree(src, true);
    return '';
  }

  #cmdRm(args) {
    let recursive = false;
    let force = false;
    const targets = [];
    for (const arg of args) {
      if (arg.startsWith('-') && arg.length > 1) {
        for (const ch of arg.slice(1)) {
          if (ch === 'r' || ch === 'R') recursive = true;
          else if (ch === 'f') force = true;
          else throw new ShellError(2, `Opción inválida en rm: -${ch}`);
        }
      } else {
        targets.push(arg);
      }
    }
    if (targets.length === 0) throw new ShellError(2, 'Uso: rm [-r] [-f] <ruta...>');
    for (const raw of targets) {
      let path;
      try {
        path = this.#resolve(raw);
      } catch (err) {
        if (force) continue;
        throw err;
      }
      if (this.#cwd === path || this.#cwd.startsWith(`${path}/`)) {
        throw new ShellError(1, 'No se puede eliminar el directorio actual');
      }
      try {
        this.#removeSubtree(path, recursive);
      } catch (err) {
        if (force && !this.#nodes.has(path)) continue;
        throw err;
      }
    }
    return '';
  }

  #cmdChmod(args) {
    if (args.length !== 2) {
      throw new ShellError(2, 'Uso: chmod <modo-octal> <ruta> (ej. chmod 755 script.sh)');
    }
    if (!/^[0-7]{1,3}$/.test(args[0])) {
      throw new ShellError(2, `Modo octal inválido: '${args[0]}' (usa 000..777)`);
    }
    const mode = parseInt(args[0], 8);
    const path = this.#resolve(args[1]);
    const node = this.#nodes.get(path);
    if (!node) throw new ShellError(1, `No existe la ruta: ${path}`);
    node.mode = mode;
    node.modifiedTick = this.#nextTick();
    return '';
  }

  #cmdGrep(args, stdin) {
    let ignoreCase = false;
    let lineNumbers = false;
    let invert = false;
    const positional = [];
    for (const arg of args) {
      if (arg.startsWith('-') && arg.length > 1) {
        for (const ch of arg.slice(1)) {
          if (ch === 'i') ignoreCase = true;
          else if (ch === 'n') lineNumbers = true;
          else if (ch === 'v') invert = true;
          else throw new ShellError(2, `Opción inválida en grep: -${ch}`);
        }
      } else {
        positional.push(arg);
      }
    }
    if (positional.length === 0) {
      throw new ShellError(2, 'Uso: grep [-i] [-n] [-v] <patron> [archivo...]');
    }
    const pattern = ignoreCase ? positional[0].toLowerCase() : positional[0];
    const text = this.#readInputOrFiles(positional.slice(1), stdin);
    if (!text) return '';
    const lines = text.split(/\r?\n/);
    const matched = [];
    for (let i = 0; i < lines.length; i += 1) {
      const line = lines[i];
      const hay = ignoreCase ? line.toLowerCase() : line;
      const isMatch = hay.includes(pattern);
      if (isMatch !== invert) {
        matched.push(lineNumbers ? `${i + 1}:${line}` : line);
      }
    }
    return matched.join('\n');
  }

  #cmdHeadTail(args, stdin, isHead) {
    let count = 10;
    const files = [];
    for (let i = 0; i < args.length; i += 1) {
      if (args[i] === '-n') {
        const val = args[i + 1];
        if (val === undefined) throw new ShellError(2, 'Falta el número de líneas después de -n');
        const parsed = Number(val);
        if (!Number.isInteger(parsed) || parsed < 0) throw new ShellError(2, `Número inválido: ${val}`);
        count = parsed;
        i += 1;
      } else if (args[i].startsWith('-')) {
        throw new ShellError(2, `Opción inválida: ${args[i]}`);
      } else {
        files.push(args[i]);
      }
    }
    const text = this.#readInputOrFiles(files, stdin);
    if (!text) return '';
    const lines = text.split(/\r?\n/);
    const slice = isHead ? lines.slice(0, count) : lines.slice(Math.max(0, lines.length - count));
    return slice.join('\n');
  }

  #cmdWc(args, stdin) {
    let showL = false;
    let showW = false;
    let showC = false;
    const files = [];
    for (const arg of args) {
      if (arg.startsWith('-') && arg.length > 1) {
        for (const ch of arg.slice(1)) {
          if (ch === 'l') showL = true;
          else if (ch === 'w') showW = true;
          else if (ch === 'c') showC = true;
          else throw new ShellError(2, `Opción inválida en wc: -${ch}`);
        }
      } else {
        files.push(arg);
      }
    }
    if (!showL && !showW && !showC) {
      showL = showW = showC = true;
    }
    const text = this.#readInputOrFiles(files, stdin);
    const lines = text === '' ? 0 : text.split(/\r?\n/).length;
    const words = text.trim() === '' ? 0 : text.trim().split(/\s+/).length;
    const bytes = utf8Len(text);
    const parts = [];
    if (showL) parts.push(String(lines));
    if (showW) parts.push(String(words));
    if (showC) parts.push(String(bytes));
    return parts.join('  ');
  }

  #cmdSort(args, stdin) {
    let reverse = false;
    let unique = false;
    const files = [];
    for (const arg of args) {
      if (arg.startsWith('-') && arg.length > 1) {
        for (const ch of arg.slice(1)) {
          if (ch === 'r') reverse = true;
          else if (ch === 'u') unique = true;
          else throw new ShellError(2, `Opción inválida en sort: -${ch}`);
        }
      } else {
        files.push(arg);
      }
    }
    const text = this.#readInputOrFiles(files, stdin);
    if (!text) return '';
    let lines = text.split(/\r?\n/).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    if (reverse) lines.reverse();
    if (unique) lines = Array.from(new Set(lines));
    return lines.join('\n');
  }

  preview_file(rawPath) {
    try {
      const path = this.#resolve(rawPath);
      const node = this.#nodes.get(path);
      return node?.type === 'file' ? node.content : '';
    } catch {
      return '';
    }
  }

  list_entries_json(rawPath = '.') {
    try {
      const dir = this.#resolve(rawPath || '.');
      const items = [];
      for (const name of this.#children(dir)) {
        const full = dir === '/' ? `/${name}` : `${dir}/${name}`;
        const node = this.#nodes.get(full);
        if (!node) continue;
        items.push({
          name,
          path: full,
          isDir: node.type === 'dir',
          bytes: node.type === 'dir' ? 0 : utf8Len(node.content),
          mode: formatMode(node),
        });
      }
      return JSON.stringify(items);
    } catch {
      return '[]';
    }
  }

  export_snapshot_json() {
    const entries = [];
    const keys = Array.from(this.#nodes.keys()).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    for (const path of keys) {
      const node = this.#nodes.get(path);
      entries.push(
        node.type === 'dir'
          ? { path, type: 'dir', mode: node.mode }
          : { path, type: 'file', content: node.content, mode: node.mode }
      );
    }
    return JSON.stringify({ cwd: this.#cwd, entries }, null, 2);
  }

  complete(line) {
    const trimmedStart = line.trimStart();
    if (!trimmedStart || !/\s/.test(trimmedStart)) {
      const all = new Set([
        ...COMMAND_LIST.map(([c]) => c),
        'clear',
        'reset',
        ...this.#aliases.keys(),
      ]);
      return Array.from(all)
        .filter(c => c.startsWith(trimmedStart))
        .sort()
        .join('\n');
    }

    const match = line.match(/(\S*)$/);
    const token = match ? match[1] : '';
    const lastSlash = token.lastIndexOf('/');
    const dirPrefix = lastSlash === -1 ? '' : token.slice(0, lastSlash + 1);
    const namePrefix = lastSlash === -1 ? token : token.slice(lastSlash + 1);

    try {
      const resolvedDir = this.#resolve(dirPrefix || '.');
      const results = [];
      for (const child of this.#children(resolvedDir)) {
        if (child.startsWith(namePrefix)) {
          const full = resolvedDir === '/' ? `/${child}` : `${resolvedDir}/${child}`;
          const suffix = this.#nodes.get(full)?.type === 'dir' ? '/' : '';
          results.push(`${dirPrefix}${child}${suffix}`);
        }
      }
      return results.join('\n');
    } catch {
      return '';
    }
  }

  command_catalog_json() {
    return JSON.stringify(
      COMMAND_LIST.map(([name, usage, description]) => ({ name, usage, description }))
    );
  }
}

export default async function init() {
  return undefined;
}
