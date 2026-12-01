const COMMAND_LIST = [
  ['help', 'help', 'Muestra la lista de comandos disponibles'],
  ['man', 'man <comando>', 'Muestra el manual detallado de un comando'],
  ['pwd', 'pwd', 'Imprime la ruta del directorio actual'],
  ['cd', 'cd [directorio]', 'Cambia el directorio actual (soporta ~ y -)'],
  ['ls', 'ls [-a] [-l] [ruta...]', 'Lista el contenido de un directorio'],
  ['tree', 'tree [-L nivel] [ruta]', 'Muestra la jerarquía de archivos en árbol'],
  ['find', 'find [ruta] [-name patron] [-type f|d]', 'Busca archivos y directorios'],
  ['stat', 'stat <ruta>', 'Muestra metadatos, propietario y permisos'],
  ['du', 'du [ruta...]', 'Calcula el tamaño en bytes de archivos o directorios'],
  ['df', 'df [-h]', 'Muestra el uso de los sistemas de archivos virtuales'],
  ['mkdir', 'mkdir [-p] <dir...>', 'Crea uno o varios directorios'],
  ['rmdir', 'rmdir <dir...>', 'Elimina directorios vacíos'],
  ['touch', 'touch <archivo...>', 'Crea archivos vacíos o actualiza su marca'],
  ['cat', 'cat [-n] [archivo...]', 'Muestra contenido de archivos o entrada estándar'],
  ['nano', 'nano <archivo>', 'Abre el editor integrado para editar un archivo'],
  ['cp', 'cp [-r] <origen> <destino>', 'Copia archivos o directorios'],
  ['mv', 'mv <origen> <destino>', 'Mueve o renombra archivos o directorios'],
  ['rm', 'rm [-r] [-f] <ruta...>', 'Elimina archivos o directorios'],
  ['chmod', 'chmod <modo|+x> <ruta>', 'Modifica permisos octales o ejecutables'],
  ['echo', 'echo [-n] [texto...]', 'Imprime texto en pantalla o hacia redirección'],
  ['tee', 'tee [-a] <archivo>', 'Escribe la entrada a un archivo y también a la salida'],
  ['grep', 'grep [-i] [-n] [-v] <patron> [archivo]', 'Filtra líneas que coinciden con un patrón'],
  ['head', 'head [-n N] [archivo]', 'Muestra las primeras N líneas'],
  ['tail', 'tail [-n N] [archivo]', 'Muestra las últimas N líneas'],
  ['wc', 'wc [-l] [-w] [-c] [archivo]', 'Cuenta líneas, palabras y bytes'],
  ['sort', 'sort [-r] [-u] [archivo]', 'Ordena líneas alfabéticamente'],
  ['uniq', 'uniq [archivo]', 'Elimina líneas duplicadas consecutivas'],
  ['nl', 'nl [archivo]', 'Numera líneas de la entrada o archivo'],
  ['cut', 'cut -d <sep> -f <N> [archivo]', 'Extrae columnas delimitadas de texto'],
  ['tr', 'tr <origen> <destino>', 'Sustituye caracteres de la entrada estándar'],
  ['base64', 'base64 [-d] [archivo]', 'Codifica o decodifica en Base64'],
  ['cksum', 'cksum [archivo]', 'Calcula suma de verificación del contenido'],
  ['sh', 'sh <script.sh>', 'Ejecuta un script de shell guardado en el VFS'],
  ['ps', 'ps [aux]', 'Lista los procesos en ejecución dentro de la VM'],
  ['kill', 'kill [-9] <pid>', 'Envía señal de terminación a un proceso'],
  ['service', 'service <nombre> <start|stop|restart|status>', 'Controla demonios del sistema'],
  ['systemctl', 'systemctl <status|start|stop|restart> [unidad]', 'Administra unidades systemd virtuales'],
  ['dmesg', 'dmesg', 'Muestra el búfer de mensajes del kernel'],
  ['free', 'free [-h]', 'Muestra la memoria RAM virtual usada y disponible'],
  ['ss', 'ss', 'Muestra puertos TCP escuchando en la VM'],
  ['ping', 'ping [-c N] <host>', 'Envía paquetes ICMP simulados a un host'],
  ['curl', 'curl [-I] <url>', 'Realiza peticiones HTTP contra servicios de la VM'],
  ['pkg', 'pkg <list|install|remove> [paquete]', 'Gestor de paquetes virtuales de WasmOS'],
  ['id', 'id', 'Muestra UID, GID y grupos del usuario activo'],
  ['su', 'su [usuario]', 'Cambia entre usuario guest y root'],
  ['sudo', 'sudo <comando>', 'Ejecuta un comando con privilegios root'],
  ['env', 'env', 'Muestra todas las variables de entorno'],
  ['export', 'export CLAVE=VALOR', 'Define o actualiza una variable de entorno'],
  ['unset', 'unset CLAVE', 'Elimina una variable de entorno'],
  ['alias', 'alias [nombre=comando]', 'Lista o define alias de comandos'],
  ['unalias', 'unalias <nombre>', 'Elimina un alias definido'],
  ['history', 'history', 'Muestra el historial de comandos de la sesión'],
  ['which', 'which <comando>', 'Indica la resolución de un comando o alias'],
  ['whoami', 'whoami', 'Muestra el usuario actual de la sesión'],
  ['hostname', 'hostname', 'Muestra el nombre del host virtual'],
  ['uname', 'uname [-a]', 'Muestra información del kernel y arquitectura'],
  ['date', 'date', 'Muestra el tiempo lógico y reloj del kernel'],
  ['reboot', 'reboot', 'Reinicia la máquina virtual y registra el arranque'],
];

const COMMAND_SET = new Set(COMMAND_LIST.map(([name]) => name));
const utf8Enc = new TextEncoder();
const utf8Dec = new TextDecoder();
const utf8Len = text => utf8Enc.encode(text).length;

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

function expandTrSet(spec) {
  const chars = Array.from(spec);
  const out = [];
  for (let i = 0; i < chars.length; i += 1) {
    if (i + 2 < chars.length && chars[i + 1] === '-' && chars[i].codePointAt(0) <= chars[i + 2].codePointAt(0)) {
      const start = chars[i].codePointAt(0);
      const end = chars[i + 2].codePointAt(0);
      for (let cp = start; cp <= end; cp += 1) {
        out.push(String.fromCodePoint(cp));
      }
      i += 2;
    } else {
      out.push(chars[i]);
    }
  }
  return out;
}

function base64Encode(text) {
  const bytes = utf8Enc.encode(text);
  let bin = '';
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin);
}

function base64Decode(encoded) {
  try {
    const bin = atob(encoded.replace(/\s+/g, ''));
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i += 1) bytes[i] = bin.charCodeAt(i);
    return utf8Dec.decode(bytes);
  } catch {
    throw new ShellError(1, 'Base64 inválido');
  }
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
  const dirs = [
    '/', '/bin', '/dev', '/docs', '/etc', '/home', '/home/guest',
    '/home/guest/proyectos', '/proc', '/tmp', '/var', '/var/log',
  ];
  const map = new Map();
  for (const d of dirs) {
    map.set(d, {
      type: 'dir',
      mode: d === '/tmp' ? 0o777 : 0o755,
      owner: d.startsWith('/home/guest') ? 'guest' : 'root',
      modifiedTick: 1,
    });
  }
  map.set('/flag.txt', { type: 'file', content: 'FLAG{nocnoc_noc}', mode: 0o644, owner: 'root', modifiedTick: 1 });
  map.set('/readme.txt', { type: 'file', content: 'welcome :3', mode: 0o644, owner: 'root', modifiedTick: 1 });
  map.set('/etc/hostname', { type: 'file', content: 'wasm-vm', mode: 0o644, owner: 'root', modifiedTick: 1 });
  map.set('/etc/os-release', {
    type: 'file',
    content: 'NAME="WasmOS Linux"\nVERSION="2.4 LTS (QEMU-WASM)"\nID=wasmos\nPRETTY_NAME="WasmOS Linux 2.4 LTS"\nKERNEL="6.8.0-wasm32"\n',
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/etc/passwd', {
    type: 'file',
    content: 'root:x:0:0:root:/root:/bin/wasm-sh\nguest:x:1000:1000:Guest User:/home/guest:/bin/wasm-sh\n',
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/etc/hosts', {
    type: 'file',
    content: '127.0.0.1   localhost wasm-vm\n10.0.2.2    gateway.qemu\n10.0.2.15   eth0.local\n',
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/etc/motd', {
    type: 'file',
    content: "WasmOS 2.4 LTS (QEMU-WASM Virtual Machine) · Kernel 6.8.0-wasm32\nEscribe 'help' para ver los comandos, 'man <cmd>' para ayuda o 'nano archivo' para editar.",
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/docs/guia.txt', {
    type: 'file',
    content:
      'Guía del sistema WasmOS\n1. Sistema y VM: uname -a, dmesg, ps aux, free -h, df -h, systemctl status\n2. Red y servicios: ping localhost, ss, service nginx start, curl http://localhost\n3. Archivos y scripts: ls -la, tree, find, nano script.sh, sh script.sh\n4. Tuberías y filtros: cat, grep, head, tail, wc, sort, uniq, nl, cut, tr, tee, base64\n5. Privilegios y sesiones: id, sudo <cmd>, su root, env, export, alias',
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/home/guest/notas.txt', {
    type: 'file',
    content:
      "Notas de la máquina virtual\n- Usa las pestañas TTY1 / TTY2 para abrir múltiples consolas sobre el mismo disco virtual.\n- Usa QEMU Monitor para guardar instantáneas (savevm), restaurarlas (loadvm) o inspeccionar hardware.\n- Puedes iniciar nginx o postgresql con 'service nginx start' y probarlos con 'curl http://localhost'.",
    mode: 0o644,
    owner: 'guest',
    modifiedTick: 1,
  });
  map.set('/home/guest/proyectos/hola.sh', {
    type: 'file',
    content: '#!/bin/wasm-sh\necho "Iniciando diagnóstico de $HOSTNAME..."\nuname -a\ndf -h\nps aux | wc -l\n',
    mode: 0o755,
    owner: 'guest',
    modifiedTick: 1,
  });
  map.set('/dev/null', { type: 'file', content: '', mode: 0o666, owner: 'root', modifiedTick: 1 });
  map.set('/var/log/syslog', {
    type: 'file',
    content: '[boot] systemd[1]: Reached target Multi-User System.\n[boot] sshd[108]: Server listening on 0.0.0.0 port 22.\n',
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  return map;
}

function initialBootLog() {
  return [
    '[    0.000000] Linux version 6.8.0-wasm32 (rustc@wasm-vm) (wasm-bindgen 0.2)',
    '[    0.004120] QEMU: Virtual Machine Q35-WASM (1 vCPU, 256MB RAM)',
    '[    0.011890] Memory: 249856K/262144K available (virtual heap)',
    '[    0.025400] VFS: Mounted root (tmpfs-wasm) read-write on /',
    '[    0.041010] net: eth0 virtual loopback 10.0.2.15/24 up',
    '[    0.058320] systemd[1]: Started OpenSSH Daemon (port 22) & Periodic Scheduler.',
    '[    0.064900] systemd[1]: Reached target Multi-User System.',
  ];
}

function manPage(cmd) {
  const pages = {
    ls: 'NOMBRE\n  ls - lista el contenido de directorios\n\nSINOPSIS\n  ls [-a] [-l] [ruta...]\n\nOPCIONES\n  -a  Incluye entradas ocultas (. y ..)\n  -l  Formato largo con permisos, propietario y tamaño',
    cd: "NOMBRE\n  cd - cambia el directorio de trabajo\n\nSINOPSIS\n  cd [directorio]\n\nDETALLES\n  Sin argumentos vuelve a $HOME (~). Con '-' regresa al directorio anterior ($OLDPWD).",
    nano: 'NOMBRE\n  nano - editor de texto integrado en la consola\n\nSINOPSIS\n  nano <archivo>\n\nDETALLES\n  Abre el archivo en el editor de texto para modificarlo y guardarlo directamente en el VFS.',
    service: 'NOMBRE\n  service / systemctl - administra demonios de WasmOS\n\nSINOPSIS\n  service <sshd|nginx|postgresql|dockerd|cron> <start|stop|restart|status>',
    systemctl: 'NOMBRE\n  systemctl - administra unidades systemd de WasmOS\n\nSINOPSIS\n  systemctl <status|start|stop|restart> [unidad]',
    curl: 'NOMBRE\n  curl - cliente HTTP local contra servicios de la VM\n\nSINOPSIS\n  curl [-I] http://localhost',
    pkg: 'NOMBRE\n  pkg - gestor de paquetes virtuales\n\nSINOPSIS\n  pkg <list|install|remove> [paquete]',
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
    ['PATH', '/usr/local/bin:/usr/bin:/bin'],
    ['SHELL', '/bin/wasm-sh'],
    ['TERM', 'xterm-256color'],
    ['LANG', 'es_ES.UTF-8'],
    ['HOSTNAME', 'wasm-vm'],
  ]);
  #aliases = new Map();
  #history = [];
  #failed = false;
  #lastExitCode = 0;
  #processes = [
    { pid: 1, user: 'root', stat: 'Ss', cpu: '0.1', memKb: 4120, command: '/sbin/systemd --init', protected: true },
    { pid: 42, user: 'root', stat: 'S<', cpu: '0.0', memKb: 1840, command: '/lib/systemd/systemd-udevd', protected: true },
    { pid: 108, user: 'root', stat: 'Ss', cpu: '0.2', memKb: 3250, command: 'sshd: /usr/sbin/sshd -D', protected: false },
    { pid: 214, user: 'guest', stat: 'R+', cpu: '0.4', memKb: 2680, command: '/bin/wasm-sh --login', protected: true },
  ];
  #services = [
    { name: 'sshd', description: 'OpenSSH Daemon', active: true, port: 22, pid: 108 },
    { name: 'nginx', description: 'HTTP Web Server', active: false, port: 80, pid: null },
    { name: 'postgresql', description: 'PostgreSQL Database', active: false, port: 5432, pid: null },
    { name: 'dockerd', description: 'Container Engine', active: false, port: null, pid: null },
    { name: 'cron', description: 'Periodic Scheduler', active: true, port: null, pid: 140 },
  ];
  #dmesg = initialBootLog();
  #packages = new Set(['coreutils', 'wasm-sh', 'openssh', 'nano', 'curl']);
  #snapshots = new Map();
  #nextPid = 300;
  #pendingEditorPath = '';
  #pendingReboot = false;
  #totalRamKb = 262144;

  cwd() { return this.#cwd; }
  current_user() { return this.#env.get('USER') ?? 'guest'; }
  hostname() { return this.#env.get('HOSTNAME') ?? 'wasm-vm'; }
  entry_count() { return Math.max(0, this.#nodes.size - 1); }
  file_count() {
    let files = 0;
    for (const [p, n] of this.#nodes) if (p !== '/' && n.type === 'file') files += 1;
    return files;
  }
  dir_count() {
    let dirs = 0;
    for (const [p, n] of this.#nodes) if (p !== '/' && n.type === 'dir') dirs += 1;
    return dirs;
  }
  total_bytes() {
    let total = 0;
    for (const [p, n] of this.#nodes) if (p !== '/' && n.type === 'file') total += utf8Len(n.content);
    return total;
  }
  last_exit_code() { return this.#lastExitCode; }
  failed() { return this.#failed; }
  free() {}

  take_pending_editor() {
    const p = this.#pendingEditorPath;
    this.#pendingEditorPath = '';
    return p;
  }

  take_pending_reboot() {
    const r = this.#pendingReboot;
    this.#pendingReboot = false;
    return r;
  }

  #home() { return this.#env.get('HOME') ?? '/home/guest'; }
  #nextTick() { const t = this.#tick; this.#tick += 1; return t; }

  #logKernel(msg) {
    const secs = (this.#tick * 0.125).toFixed(6).padStart(10, ' ');
    this.#dmesg.push(`[${secs}] ${msg}`);
    if (this.#dmesg.length > 200) this.#dmesg.shift();
    try {
      this.#writeFile('/var/log/syslog', `${msg}\n`, true, 'root');
    } catch {
      // ignore if /var/log removed
    }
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
    if (expanded.endsWith('/') && expanded !== '/') this.#requireDir(current);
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

  #writeFile(path, content, append, owner = this.current_user()) {
    if (path === '/dev/null') return;
    const existing = this.#nodes.get(path);
    if (existing?.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
    if (!existing) this.#requireDir(parentOf(path));
    const tick = this.#nextTick();
    if (existing) {
      existing.content = append ? existing.content + content : content;
      existing.modifiedTick = tick;
    } else {
      this.#nodes.set(path, { type: 'file', content, mode: 0o644, owner, modifiedTick: tick });
    }
  }

  #readVirtualProc(path) {
    const usedBytes = this.total_bytes();
    if (path === '/proc/version') {
      return 'Linux version 6.8.0-wasm32 (rustc@wasm-vm) (wasm-bindgen 0.2.100) #1 SMP';
    }
    if (path === '/proc/cpuinfo') {
      return 'processor\t: 0\nvendor_id\t: QEMU-WASM\nmodel name\t: WebAssembly Virtual CPU @ 3.20GHz\ncpu cores\t: 1\nflags\t\t: wasm32 simd128 bulk-memory\n';
    }
    if (path === '/proc/meminfo') {
      const usedKb = this.#processes.reduce((s, p) => s + p.memKb, 0) + Math.floor(usedBytes / 1024);
      const freeKb = Math.max(0, this.#totalRamKb - usedKb);
      return `MemTotal:       ${String(this.#totalRamKb).padStart(8)} kB\nMemFree:        ${String(freeKb).padStart(8)} kB\nMemAvailable:   ${String(freeKb + 4096).padStart(8)} kB\nCached:         ${String(Math.floor(usedBytes / 1024)).padStart(8)} kB\n`;
    }
    if (path === '/proc/uptime') {
      return `${(this.#tick * 1.4).toFixed(2)} ${(this.#tick * 1.1).toFixed(2)}\n`;
    }
    return null;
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

  execute_monitor(input) {
    const parts = input.trim().split(/\s+/).filter(Boolean);
    if (parts.length === 0) return '';
    this.#failed = false;
    const [cmd, arg] = parts;
    if (cmd === 'help' && parts.length === 1) {
      return [
        'Comandos del monitor QEMU:',
        '  info status      Estado de la máquina virtual',
        '  info mem         Uso de memoria RAM virtual',
        '  info block       Dispositivos de almacenamiento VFS',
        '  info network     Adaptadores de red y puertos',
        '  info snapshots   Lista instantáneas guardadas',
        '  savevm <nombre>  Guarda instantánea completa de la VM',
        '  loadvm <nombre>  Restaura instantánea guardada',
        '  delvm <nombre>   Elimina instantánea',
        '  system_reset     Reinicia la máquina virtual',
      ].join('\n');
    }
    if (cmd === 'info' && arg === 'status') return 'VM status: running (QEMU-WASM Q35 / wasm32)';
    if (cmd === 'info' && arg === 'mem') {
      const usedKb = this.#processes.reduce((s, p) => s + p.memKb, 0) + Math.floor(this.total_bytes() / 1024);
      return `RAM total: 256 MB (262144 KB) | Usada: ${usedKb} KB | Libre: ${Math.max(0, this.#totalRamKb - usedKb)} KB`;
    }
    if (cmd === 'info' && arg === 'block') {
      return `virtio0 (/): tmpfs-wasm rw | ${this.file_count()} archivos, ${this.dir_count()} directorios, ${this.total_bytes()} bytes usados`;
    }
    if (cmd === 'info' && arg === 'network') {
      const open = this.#services.filter(s => s.active && s.port).map(s => `:${s.port} (${s.name})`);
      return `eth0: user-net 10.0.2.15/24 | Puertos activos: ${open.length ? open.join(', ') : 'ninguno'}`;
    }
    if (cmd === 'info' && arg === 'snapshots') {
      if (this.#snapshots.size === 0) return 'No hay instantáneas guardadas.';
      return Array.from(this.#snapshots.keys()).join('\n');
    }
    if (cmd === 'savevm' && arg) {
      this.save_snapshot(arg);
      return `Instantánea '${arg}' guardada.`;
    }
    if (cmd === 'loadvm' && arg) {
      if (!this.load_snapshot(arg)) {
        this.#failed = true;
        return `No existe la instantánea: '${arg}'`;
      }
      return `Instantánea '${arg}' restaurada.`;
    }
    if (cmd === 'delvm' && arg) {
      if (!this.delete_snapshot(arg)) {
        this.#failed = true;
        return `No existe la instantánea: '${arg}'`;
      }
      return `Instantánea '${arg}' eliminada.`;
    }
    if (cmd === 'system_reset') {
      this.#pendingReboot = true;
      this.#dmesg = initialBootLog();
      return 'Señal system_reset enviada al kernel.';
    }
    this.#failed = true;
    return `Comando de monitor desconocido: '${cmd}' (usa 'help')`;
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
      const proc = this.#readVirtualProc(path);
      if (proc !== null) {
        chunks.push(proc);
        continue;
      }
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

    if (name.startsWith('./') || name.startsWith('/')) {
      const scriptPath = this.#resolve(name);
      const node = this.#nodes.get(scriptPath);
      if (node && node.type === 'file') {
        if ((node.mode & 0o111) !== 0) return this.#runScript(scriptPath);
        throw new ShellError(126, `Permiso denegado: ${scriptPath} (usa chmod +x / 755)`);
      }
    }

    switch (name) {
      case 'help':
        if (args.length > 0) throw new ShellError(2, 'Uso: help');
        return [
          'Comandos disponibles:',
          ...COMMAND_LIST.map(([, usage, desc]) => `${usage.padEnd(46, ' ')} ${desc}`),
        ].join('\n');
      case 'man': {
        if (args.length !== 1) throw new ShellError(2, 'Uso: man <comando>');
        const page = manPage(args[0]);
        if (!page) throw new ShellError(1, `No hay manual para '${args[0]}'`);
        return page;
      }
      case 'pwd':
        if (args.length > 0) throw new ShellError(2, 'Uso: pwd');
        return this.#cwd;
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
      case 'ls': return this.#cmdLs(args);
      case 'tree': return this.#cmdTree(args);
      case 'find': return this.#cmdFind(args);
      case 'stat': return this.#cmdStat(args);
      case 'du': return this.#cmdDu(args);
      case 'df': return this.#cmdDf();
      case 'mkdir': return this.#cmdMkdir(args);
      case 'rmdir': return this.#cmdRmdir(args);
      case 'touch': {
        if (args.length === 0) throw new ShellError(2, 'Uso: touch <archivo...>');
        for (const raw of args) {
          const path = this.#resolve(raw);
          this.#requireDir(parentOf(path));
          const existing = this.#nodes.get(path);
          if (existing?.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
          const tick = this.#nextTick();
          if (existing) existing.modifiedTick = tick;
          else {
            this.#nodes.set(path, {
              type: 'file', content: '', mode: 0o644, owner: this.current_user(), modifiedTick: tick,
            });
          }
        }
        return '';
      }
      case 'cat': return this.#cmdCat(args, stdin);
      case 'nano':
      case 'edit': {
        if (args.length !== 1) throw new ShellError(2, `Uso: ${name} <archivo>`);
        const path = this.#resolve(args[0]);
        if (this.#nodes.get(path)?.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
        this.#requireDir(parentOf(path));
        this.#pendingEditorPath = path;
        return `Abriendo editor para ${path}`;
      }
      case 'cp': return this.#cmdCp(args);
      case 'mv': return this.#cmdMv(args);
      case 'rm': return this.#cmdRm(args);
      case 'chmod': return this.#cmdChmod(args);
      case 'echo': return (args[0] === '-n' ? args.slice(1) : args).join(' ');
      case 'tee': return this.#cmdTee(args, stdin);
      case 'grep': return this.#cmdGrep(args, stdin);
      case 'head': return this.#cmdHeadTail(args, stdin, true);
      case 'tail': return this.#cmdHeadTail(args, stdin, false);
      case 'wc': return this.#cmdWc(args, stdin);
      case 'sort': return this.#cmdSort(args, stdin);
      case 'uniq': {
        const text = this.#readInputOrFiles(args, stdin);
        if (!text) return '';
        const out = [];
        for (const line of text.split(/\r?\n/)) if (out[out.length - 1] !== line) out.push(line);
        return out.join('\n');
      }
      case 'nl': {
        const text = this.#readInputOrFiles(args, stdin);
        if (!text) return '';
        return text.split(/\r?\n/).map((l, i) => `${String(i + 1).padStart(4, ' ')}  ${l}`).join('\n');
      }
      case 'cut': return this.#cmdCut(args, stdin);
      case 'tr': return this.#cmdTr(args, stdin);
      case 'base64': return this.#cmdBase64(args, stdin);
      case 'cksum': return this.#cmdCksum(args, stdin);
      case 'sh': {
        if (args.length !== 1) throw new ShellError(2, 'Uso: sh <archivo.sh>');
        return this.#runScript(this.#resolve(args[0]));
      }
      case 'ps': return this.#cmdPs();
      case 'kill': return this.#cmdKill(args);
      case 'service':
        if (args.length !== 2) throw new ShellError(2, 'Uso: service <nombre> <start|stop|restart|status>');
        return this.#controlService(args[0], args[1]);
      case 'systemctl': return this.#cmdSystemctl(args);
      case 'dmesg': return this.#dmesg.join('\n');
      case 'free': return this.#cmdFree(args);
      case 'ss':
      case 'netstat': return this.#cmdSs();
      case 'ping': return this.#cmdPing(args);
      case 'curl': return this.#cmdCurl(args);
      case 'pkg': return this.#cmdPkg(args);
      case 'id':
        return this.current_user() === 'root'
          ? 'uid=0(root) gid=0(root) groups=0(root)'
          : 'uid=1000(guest) gid=1000(guest) groups=1000(guest),27(sudo)';
      case 'su': {
        const target = args[0] ?? 'root';
        if (target === 'root') {
          this.#env.set('USER', 'root');
          this.#env.set('HOME', '/');
          return 'Sesión cambiada a root.';
        }
        if (target === 'guest') {
          this.#env.set('USER', 'guest');
          this.#env.set('HOME', '/home/guest');
          return 'Sesión cambiada a guest.';
        }
        throw new ShellError(1, `Usuario desconocido: ${target}`);
      }
      case 'sudo': {
        if (args.length === 0) throw new ShellError(2, 'Uso: sudo <comando>');
        const prev = this.current_user();
        this.#env.set('USER', 'root');
        try {
          return this.#executeSimple({ args, redirect: null }, stdin);
        } finally {
          this.#env.set('USER', prev);
        }
      }
      case 'env':
        if (args.length > 0) throw new ShellError(2, 'Uso: env');
        return Array.from(this.#env.entries())
          .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
          .map(([k, v]) => `${k}=${v}`).join('\n');
      case 'export': {
        if (args.length === 0) {
          return Array.from(this.#env.entries())
            .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
            .map(([k, v]) => `export ${k}="${v}"`).join('\n');
        }
        for (const arg of args) {
          const eq = arg.indexOf('=');
          if (eq === -1) throw new ShellError(2, 'Uso: export CLAVE=VALOR');
          const key = arg.slice(0, eq);
          if (!key || !/^[A-Za-z0-9_]+$/.test(key)) throw new ShellError(1, `Nombre de variable inválido: '${key}'`);
          this.#env.set(key, arg.slice(eq + 1));
        }
        return '';
      }
      case 'unset':
        if (args.length === 0) throw new ShellError(2, 'Uso: unset <CLAVE...>');
        for (const k of args) this.#env.delete(k);
        return '';
      case 'alias': {
        if (args.length === 0) {
          if (this.#aliases.size === 0) return 'Sin alias definidos.';
          return Array.from(this.#aliases.entries())
            .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
            .map(([k, v]) => `alias ${k}='${v}'`).join('\n');
        }
        for (const arg of args) {
          const eq = arg.indexOf('=');
          if (eq !== -1) {
            const k = arg.slice(0, eq);
            if (!k) throw new ShellError(2, 'Uso: alias nombre=comando');
            this.#aliases.set(k, arg.slice(eq + 1));
          } else if (this.#aliases.has(arg)) {
            return `alias ${arg}='${this.#aliases.get(arg)}'`;
          } else {
            throw new ShellError(1, `Alias no encontrado: ${arg}`);
          }
        }
        return '';
      }
      case 'unalias':
        if (args.length !== 1) throw new ShellError(2, 'Uso: unalias <nombre>');
        if (!this.#aliases.delete(args[0])) throw new ShellError(1, `Alias no encontrado: ${args[0]}`);
        return '';
      case 'history':
        if (args.length > 0) throw new ShellError(2, 'Uso: history');
        return this.#history.map((c, i) => `${String(i + 1).padStart(4, ' ')}  ${c}`).join('\n');
      case 'which': {
        if (args.length !== 1) throw new ShellError(2, 'Uso: which <comando>');
        const q = args[0];
        if (this.#aliases.has(q)) return `${q}: alias de '${this.#aliases.get(q)}'`;
        if (q === 'clear' || q === 'reset') return `${q}: comando integrado de interfaz`;
        if (COMMAND_SET.has(q) || this.#packages.has(q)) return `/bin/${q}`;
        throw new ShellError(1, `${q} no encontrado`);
      }
      case 'whoami': return this.current_user();
      case 'hostname': return this.hostname();
      case 'uname':
        return args[0] === '-a'
          ? 'WasmOS wasm-vm 6.8.0-wasm32 #1 SMP QEMU-WASM wasm32 Rust/WebAssembly'
          : 'WasmOS';
      case 'date': return `Tick lógico #${this.#tick} (UTC simulado)`;
      case 'true': return '';
      case 'false': throw new ShellError(1, '');
      case 'reboot':
        this.#pendingReboot = true;
        this.#dmesg = initialBootLog();
        this.#logKernel('systemd[1]: System reboot triggered by user');
        return 'Reiniciando máquina virtual WasmOS...';
      default:
        throw new ShellError(127, `Comando desconocido: ${name}`);
    }
  }

  #runScript(path) {
    const node = this.#nodes.get(path);
    if (!node) throw new ShellError(1, `No existe el script: ${path}`);
    if (node.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
    const out = [];
    for (const rawLine of node.content.split(/\r?\n/)) {
      const line = rawLine.trim();
      if (!line || line.startsWith('#')) continue;
      const chain = splitChain(line);
      const res = this.#executeChain(chain);
      if (res) out.push(res);
    }
    return out.join('\n');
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
      } else targets.push(arg);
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
            ? `${formatMode(node)}  ${(node.owner || 'root').padEnd(6, ' ')}  ${String(utf8Len(node.content)).padStart(6, ' ')}  ${fileName(path)}`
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
        ? entries.map(([n, item]) => {
            const display = item.type === 'dir' && n !== '.' && n !== '..' ? `${n}/` : n;
            const size = item.type === 'dir' ? 0 : utf8Len(item.content);
            return `${formatMode(item)}  ${(item.owner || 'root').padEnd(6, ' ')}  ${String(size).padStart(6, ' ')}  ${display}`;
          }).join('\n')
        : entries.map(([n, item]) => (item.type === 'dir' && n !== '.' && n !== '..' ? `${n}/` : n)).join('  ');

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
      } else if (target === null) target = args[i];
      else throw new ShellError(2, 'Uso: tree [-L nivel] [ruta]');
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
        this.#appendTree(child, `${prefix}${last ? '    ' : '│   '}`, depth + 1, maxDepth, lines, counts);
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
        if (t !== 'f' && t !== 'd') throw new ShellError(2, `Tipo desconocido en -type: ${t ?? ''} (usa f o d)`);
        typeFilter = t;
        i += 1;
      } else if (args[i].startsWith('-')) throw new ShellError(2, `Opción desconocida en find: ${args[i]}`);
      else root = args[i];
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
    const size = node.type === 'dir' ? 0 : utf8Len(node.content);
    const extra = node.type === 'dir'
      ? `Entradas:   ${this.#children(path).length}`
      : `Líneas:     ${node.content ? node.content.split(/\r?\n/).length : 0}`;
    return [
      `Ruta:       ${path}`,
      `Tipo:       ${node.type === 'dir' ? 'directorio' : 'archivo regular'}`,
      `Propiet.:   ${node.owner || 'root'}`,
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
      if (node.type !== 'dir') total = utf8Len(node.content);
      else {
        const prefix = path === '/' ? '/' : `${path}/`;
        for (const [k, v] of this.#nodes) {
          if ((k === path || k.startsWith(prefix)) && v.type === 'file') total += utf8Len(v.content);
        }
      }
      lines.push(`${String(total).padStart(8, ' ')} B  ${path}`);
    }
    return lines.join('\n');
  }

  #cmdDf() {
    const usedKb = Math.max(1, Math.floor(this.total_bytes() / 1024));
    const totalKb = 65536;
    const availMb = Math.floor((totalKb - usedKb) / 1024);
    const pct = Math.max(1, Math.floor((usedKb * 100) / totalKb));
    return [
      'S.ficheros     Tamaño  Usado   Disp Uso% Montado en',
      `tmpfs-wasm        64M   ${String(usedKb).padStart(3, ' ')}K    ${String(availMb).padStart(2, ' ')}M  ${String(pct).padStart(2, ' ')}% /`,
      'proc               0B     0B     0B   0% /proc',
      'udev             128M     0B   128M   0% /dev',
    ].join('\n');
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
          if (part === '..') current = current.slice(0, Math.max(current.lastIndexOf('/'), 1));
          else {
            if (current !== '/') current += '/';
            current += part;
            const existing = this.#nodes.get(current);
            if (existing) {
              if (existing.type !== 'dir') throw new ShellError(1, `No es un directorio: ${current}`);
            } else {
              this.#nodes.set(current, {
                type: 'dir', mode: 0o755, owner: this.current_user(), modifiedTick: this.#nextTick(),
              });
            }
          }
        }
      } else {
        const trimmed = raw.replace(/\/+$/, '');
        const path = this.#resolve(trimmed === '' ? raw : trimmed);
        if (this.#nodes.has(path)) throw new ShellError(1, `Ya existe: ${path}`);
        this.#requireDir(parentOf(path));
        this.#nodes.set(path, {
          type: 'dir', mode: 0o755, owner: this.current_user(), modifiedTick: this.#nextTick(),
        });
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
      if (this.#children(path).length > 0) throw new ShellError(1, `El directorio no está vacío: ${path}`);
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
    return text.split(/\r?\n/).map((l, i) => `${String(i + 1).padStart(4, ' ')}  ${l}`).join('\n');
  }

  #copyNode(src, dst, recursive) {
    if (src === dst) throw new ShellError(1, `'${src}' y '${dst}' son el mismo archivo`);
    const srcNode = this.#nodes.get(src);
    if (!srcNode) throw new ShellError(1, `No existe el origen: ${src}`);
    const dstNode = this.#nodes.get(dst);
    const finalDst = dstNode?.type === 'dir' ? (dst === '/' ? `/${fileName(src)}` : `${dst}/${fileName(src)}`) : dst;
    if (srcNode.type === 'dir') {
      if (!recursive) throw new ShellError(1, `Omitiendo directorio '${src}' (usa -r)`);
      if (finalDst === src || finalDst.startsWith(`${src}/`)) {
        throw new ShellError(1, `No se puede copiar un directorio dentro de sí mismo: ${src}`);
      }
      const prefix = src === '/' ? '/' : `${src}/`;
      const toCopy = Array.from(this.#nodes.entries()).filter(([k]) => k === src || k.startsWith(prefix));
      const tick = this.#nextTick();
      for (const [k, node] of toCopy) {
        const targetPath = finalDst === '/' ? k.slice(src.length) : `${finalDst}${k.slice(src.length)}`;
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
    } else this.#nodes.delete(path);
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
      } else targets.push(arg);
    }
    if (targets.length === 0) throw new ShellError(2, 'Uso: rm [-r] [-f] <ruta...>');
    for (const raw of targets) {
      let path;
      try { path = this.#resolve(raw); } catch (err) { if (force) continue; throw err; }
      if (this.#cwd === path || this.#cwd.startsWith(`${path}/`)) {
        throw new ShellError(1, 'No se puede eliminar el directorio actual');
      }
      try { this.#removeSubtree(path, recursive); } catch (err) {
        if (force && !this.#nodes.has(path)) continue;
        throw err;
      }
    }
    return '';
  }

  #cmdChmod(args) {
    if (args.length !== 2) throw new ShellError(2, 'Uso: chmod <modo-octal|+x> <ruta>');
    const path = this.#resolve(args[1]);
    const node = this.#nodes.get(path);
    if (!node) throw new ShellError(1, `No existe la ruta: ${path}`);
    if (args[0] === '+x') node.mode |= 0o111;
    else if (args[0] === '-x') node.mode &= ~0o111;
    else if (/^[0-7]{1,3}$/.test(args[0])) node.mode = parseInt(args[0], 8);
    else throw new ShellError(2, `Modo inválido: '${args[0]}' (usa octal 000..777 o +x)`);
    node.modifiedTick = this.#nextTick();
    return '';
  }

  #cmdTee(args, stdin) {
    let append = false;
    let target = null;
    for (const arg of args) {
      if (arg === '-a') append = true;
      else if (!target) target = arg;
      else throw new ShellError(2, 'Uso: tee [-a] <archivo>');
    }
    if (!target) throw new ShellError(2, 'Uso: tee [-a] <archivo>');
    const text = stdin ?? '';
    this.#writeFile(this.#resolve(target), text, append);
    return text;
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
      } else positional.push(arg);
    }
    if (positional.length === 0) throw new ShellError(2, 'Uso: grep [-i] [-n] [-v] <patron> [archivo...]');
    const pattern = ignoreCase ? positional[0].toLowerCase() : positional[0];
    const text = this.#readInputOrFiles(positional.slice(1), stdin);
    if (!text) return '';
    const lines = text.split(/\r?\n/);
    const matched = [];
    for (let i = 0; i < lines.length; i += 1) {
      const hay = ignoreCase ? lines[i].toLowerCase() : lines[i];
      if (hay.includes(pattern) !== invert) matched.push(lineNumbers ? `${i + 1}:${lines[i]}` : lines[i]);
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
      } else if (args[i].startsWith('-')) throw new ShellError(2, `Opción inválida: ${args[i]}`);
      else files.push(args[i]);
    }
    const text = this.#readInputOrFiles(files, stdin);
    if (!text) return '';
    const lines = text.split(/\r?\n/);
    return (isHead ? lines.slice(0, count) : lines.slice(Math.max(0, lines.length - count))).join('\n');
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
      } else files.push(arg);
    }
    if (!showL && !showW && !showC) showL = showW = showC = true;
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
      } else files.push(arg);
    }
    const text = this.#readInputOrFiles(files, stdin);
    if (!text) return '';
    let lines = text.split(/\r?\n/).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    if (reverse) lines.reverse();
    if (unique) lines = Array.from(new Set(lines));
    return lines.join('\n');
  }

  #cmdCut(args, stdin) {
    let delim = '\t';
    let field = null;
    const files = [];
    for (let i = 0; i < args.length; i += 1) {
      if (args[i] === '-d') {
        if (args[i + 1] === undefined) throw new ShellError(2, 'Falta delimitador después de -d');
        delim = args[i + 1][0] ?? '\t';
        i += 1;
      } else if (args[i] === '-f') {
        const val = Number(args[i + 1]);
        if (!Number.isInteger(val) || val < 1) throw new ShellError(2, `Columna inválida: ${args[i + 1] ?? ''}`);
        field = val - 1;
        i += 1;
      } else if (args[i].startsWith('-')) throw new ShellError(2, `Opción inválida en cut: ${args[i]}`);
      else files.push(args[i]);
    }
    if (field === null) throw new ShellError(2, 'Uso: cut -d <sep> -f <N> [archivo]');
    const text = this.#readInputOrFiles(files, stdin);
    if (!text) return '';
    return text.split(/\r?\n/).map(l => l.split(delim)[field] ?? '').join('\n');
  }

  #cmdTr(args, stdin) {
    if (args.length !== 2) throw new ShellError(2, 'Uso: tr <origen> <destino>');
    const from = expandTrSet(args[0]);
    const to = expandTrSet(args[1]);
    if (to.length === 0) throw new ShellError(2, 'El conjunto destino no puede estar vacío');
    const text = stdin ?? '';
    return Array.from(text).map(c => {
      const idx = from.indexOf(c);
      return idx === -1 ? c : (to[idx] ?? to[to.length - 1]);
    }).join('');
  }

  #cmdBase64(args, stdin) {
    let decode = false;
    const files = [];
    for (const arg of args) {
      if (arg === '-d') decode = true;
      else if (arg.startsWith('-')) throw new ShellError(2, `Opción inválida en base64: ${arg}`);
      else files.push(arg);
    }
    const text = this.#readInputOrFiles(files, stdin);
    return decode ? base64Decode(text.trim()) : base64Encode(text);
  }

  #cmdCksum(args, stdin) {
    const text = this.#readInputOrFiles(args, stdin);
    const bytes = utf8Enc.encode(text);
    let hash = 0xcbf29ce484222325n;
    const prime = 0x100000001b3n;
    const mask = 0xffffffffffffffffn;
    for (const b of bytes) {
      hash ^= BigInt(b);
      hash = (hash * prime) & mask;
    }
    return `${hash.toString(16).padStart(16, '0')}  ${bytes.length} bytes`;
  }

  #cmdPs() {
    const lines = ['  PID USER     STAT  %CPU   MEM(KB) COMMAND'];
    for (const p of this.#processes) {
      lines.push(
        `${String(p.pid).padStart(5, ' ')} ${p.user.padEnd(8, ' ')} ${p.stat.padEnd(4, ' ')} ${p.cpu.padStart(5, ' ')}  ${String(p.memKb).padStart(7, ' ')}  ${p.command}`
      );
    }
    return lines.join('\n');
  }

  #cmdKill(args) {
    const pidStr = args.find(a => !a.startsWith('-'));
    if (!pidStr) throw new ShellError(2, 'Uso: kill [-9] <pid>');
    const pid = Number(pidStr);
    if (!Number.isInteger(pid) || pid <= 0) throw new ShellError(2, `PID inválido: ${pidStr}`);
    const idx = this.#processes.findIndex(p => p.pid === pid);
    if (idx === -1) throw new ShellError(1, `No existe el proceso (${pid})`);
    if (this.#processes[idx].protected) {
      throw new ShellError(1, `No se puede terminar el proceso crítico del sistema (${pid})`);
    }
    const [removed] = this.#processes.splice(idx, 1);
    for (const s of this.#services) {
      if (s.pid === pid) { s.active = false; s.pid = null; }
    }
    this.#logKernel(`kernel: proceso ${pid} (${removed.command}) terminado`);
    return '';
  }

  #cmdSystemctl(args) {
    if (args.length === 0 || (args.length === 1 && args[0] === 'status')) {
      const lines = ['UNIT            LOAD    ACTIVE   SUB      DESCRIPTION'];
      for (const s of this.#services) {
        const active = s.active ? 'active  ' : 'inactive';
        const sub = s.active ? 'running' : 'dead   ';
        lines.push(`${s.name.padEnd(15, ' ')} loaded  ${active} ${sub}  ${s.description}`);
      }
      return lines.join('\n');
    }
    if (args.length !== 2) throw new ShellError(2, 'Uso: systemctl <status|start|stop|restart> <unidad>');
    return this.#controlService(args[1], args[0]);
  }

  #controlService(name, action) {
    const svc = this.#services.find(s => s.name === name);
    if (!svc) throw new ShellError(1, `Unidad de servicio no encontrada: ${name}`);
    if (action === 'status') {
      const st = svc.active ? 'active (running)' : 'inactive (dead)';
      const port = svc.port ? ` · puerto TCP :${svc.port}` : '';
      return `● ${name}.service - ${svc.description}\n   Active: ${st}${port}`;
    }
    if (action === 'start') {
      if (svc.active) return `${name} ya está en ejecución.`;
      const pid = this.#nextPid;
      this.#nextPid += 1;
      svc.active = true;
      svc.pid = pid;
      this.#processes.push({
        pid, user: 'root', stat: 'Ss', cpu: '0.2', memKb: 4800,
        command: `/usr/sbin/${name} --daemon`, protected: false,
      });
      this.#logKernel(`systemd[1]: Started ${svc.description} (pid ${pid}).`);
      return `Servicio ${name} iniciado (PID ${pid}).`;
    }
    if (action === 'stop') {
      if (!svc.active) return `${name} ya está detenido.`;
      if (svc.pid) this.#processes = this.#processes.filter(p => p.pid !== svc.pid);
      svc.active = false;
      svc.pid = null;
      this.#logKernel(`systemd[1]: Stopped ${name}.service.`);
      return `Servicio ${name} detenido.`;
    }
    if (action === 'restart') {
      this.#controlService(name, 'stop');
      return this.#controlService(name, 'start');
    }
    throw new ShellError(2, `Acción inválida: ${action} (usa start, stop, restart, status)`);
  }

  #cmdFree(args) {
    const human = args.includes('-h');
    const bytes = this.total_bytes();
    const usedKb = this.#processes.reduce((s, p) => s + p.memKb, 0) + Math.floor(bytes / 1024);
    const freeKb = Math.max(0, this.#totalRamKb - usedKb);
    if (human) {
      return [
        '               total        used        free      shared  buff/cache   available',
        `Mem:           256Mi       ${String(Math.floor(usedKb / 1024)).padStart(4, ' ')}Mi       ${String(Math.floor(freeKb / 1024)).padStart(4, ' ')}Mi        1.2Mi       ${String(Math.max(1, Math.floor(bytes / 1024))).padStart(4, ' ')}Mi       ${String(Math.floor(freeKb / 1024)).padStart(4, ' ')}Mi`,
      ].join('\n');
    }
    return [
      '               total        used        free',
      `Mem:       ${String(this.#totalRamKb).padStart(9, ' ')}   ${String(usedKb).padStart(9, ' ')}   ${String(freeKb).padStart(9, ' ')}`,
    ].join('\n');
  }

  #cmdSs() {
    const lines = ['Netid  State   Local Address:Port   Process'];
    for (const s of this.#services) {
      if (s.active && s.port) {
        lines.push(`tcp    LISTEN  0.0.0.0:${String(s.port).padEnd(11, ' ')}  users:(("${s.name}",pid=${s.pid ?? 1}))`);
      }
    }
    return lines.join('\n');
  }

  #cmdPing(args) {
    let count = 3;
    let host = null;
    for (let i = 0; i < args.length; i += 1) {
      if (args[i] === '-c') {
        const val = Number(args[i + 1]);
        if (!Number.isInteger(val) || val < 1 || val > 10) {
          throw new ShellError(2, `Conteo inválido (1..10): ${args[i + 1] ?? ''}`);
        }
        count = val;
        i += 1;
      } else host = args[i];
    }
    if (!host) throw new ShellError(2, 'Uso: ping [-c N] <host>');
    const table = {
      localhost: '127.0.0.1', '127.0.0.1': '127.0.0.1', 'wasm-vm': '127.0.0.1',
      gateway: '10.0.2.2', 'gateway.qemu': '10.0.2.2', '10.0.2.2': '10.0.2.2',
      eth0: '10.0.2.15', 'eth0.local': '10.0.2.15', '10.0.2.15': '10.0.2.15',
    };
    const ip = table[host];
    if (!ip) throw new ShellError(1, `ping: ${host}: Host inalcanzable desde red virtual QEMU aislada`);
    const lines = [`PING ${host} (${ip}) 56(84) bytes of data.`];
    for (let seq = 1; seq <= count; seq += 1) {
      lines.push(`64 bytes from ${ip}: icmp_seq=${seq} ttl=64 time=${(0.14 + seq * 0.03).toFixed(2)} ms`);
    }
    lines.push(`--- ${host} ping statistics ---\n${count} packets transmitted, ${count} received, 0% packet loss`);
    return lines.join('\n');
  }

  #cmdCurl(args) {
    const headersOnly = args.includes('-I');
    const url = args.find(a => !a.startsWith('-'));
    if (!url) throw new ShellError(2, 'Uso: curl [-I] <url>');
    const isLocal = url.startsWith('http://localhost') || url.startsWith('http://127.0.0.1') || url.startsWith('http://wasm-vm');
    if (!isLocal) throw new ShellError(1, `curl: (6) Sin salida externa desde sandbox QEMU: ${url}`);
    const nginxUp = this.#services.some(s => s.name === 'nginx' && s.active);
    if (!nginxUp) {
      throw new ShellError(7, "curl: (7) Failed to connect to localhost port 80: Connection refused (prueba 'service nginx start')");
    }
    return headersOnly
      ? 'HTTP/1.1 200 OK\r\nServer: nginx/wasm-vm\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close'
      : '<!doctype html>\n<html><body><h1>WasmOS nginx activo</h1><p>Servicio HTTP local funcionando en puerto 80.</p></body></html>';
  }

  #cmdPkg(args) {
    const sub = args[0] ?? 'list';
    if (sub === 'list') return Array.from(this.#packages).sort().map(p => `${p}  [instalado]`).join('\n');
    if (sub === 'install') {
      const pkg = args[1];
      if (!pkg) throw new ShellError(2, 'Uso: pkg install <paquete>');
      if (this.#packages.has(pkg)) return `El paquete '${pkg}' ya está instalado.`;
      this.#packages.add(pkg);
      const binPath = `/bin/${pkg}`;
      this.#writeFile(binPath, `#!/bin/wasm-sh\necho "${pkg} (paquete virtual WasmOS)"\n`, false, 'root');
      this.#nodes.get(binPath).mode = 0o755;
      this.#logKernel(`pkg: paquete '${pkg}' instalado en ${binPath}`);
      return `Paquete '${pkg}' instalado correctamente en ${binPath}.`;
    }
    if (sub === 'remove') {
      const pkg = args[1];
      if (!pkg) throw new ShellError(2, 'Uso: pkg remove <paquete>');
      if (!this.#packages.delete(pkg)) throw new ShellError(1, `Paquete no instalado: ${pkg}`);
      this.#nodes.delete(`/bin/${pkg}`);
      return `Paquete '${pkg}' eliminado.`;
    }
    throw new ShellError(2, 'Uso: pkg <list|install|remove> [paquete]');
  }

  preview_file(rawPath) {
    try {
      const path = this.#resolve(rawPath);
      const proc = this.#readVirtualProc(path);
      if (proc !== null) return proc;
      const node = this.#nodes.get(path);
      return node?.type === 'file' ? node.content : '';
    } catch { return ''; }
  }

  write_file_direct(rawPath, content) {
    try {
      const path = this.#resolve(rawPath);
      this.#writeFile(path, content, false, this.current_user());
      return true;
    } catch { return false; }
  }

  dmesg_text() { return this.#dmesg.join('\n'); }

  ps_json() {
    return JSON.stringify(this.#processes);
  }

  services_json() {
    return JSON.stringify(this.#services);
  }

  toggle_service(name, action) {
    try {
      const msg = this.#controlService(name, action);
      this.#failed = false;
      return msg;
    } catch (err) {
      this.#failed = true;
      return err instanceof Error ? err.message : String(err);
    }
  }

  snapshots_json() {
    return JSON.stringify(
      Array.from(this.#snapshots.values()).map(s => ({
        name: s.name, cwd: s.cwd, entries: Math.max(0, s.nodes.size - 1),
      }))
    );
  }

  save_snapshot(name) {
    if (!name || !name.trim()) return false;
    const clonedNodes = new Map();
    for (const [k, v] of this.#nodes) clonedNodes.set(k, { ...v });
    this.#snapshots.set(name, {
      name,
      cwd: this.#cwd,
      nodes: clonedNodes,
      env: new Map(this.#env),
      aliases: new Map(this.#aliases),
      services: this.#services.map(s => ({ ...s })),
      processes: this.#processes.map(p => ({ ...p })),
      nextPid: this.#nextPid,
    });
    this.#logKernel(`qemu-vm: snapshot '${name}' guardada`);
    return true;
  }

  load_snapshot(name) {
    const snap = this.#snapshots.get(name);
    if (!snap) return false;
    this.#cwd = snap.cwd;
    this.#nodes = new Map(Array.from(snap.nodes, ([k, v]) => [k, { ...v }]));
    this.#env = new Map(snap.env);
    this.#aliases = new Map(snap.aliases);
    this.#services = snap.services.map(s => ({ ...s }));
    this.#processes = snap.processes.map(p => ({ ...p }));
    this.#nextPid = snap.nextPid;
    this.#logKernel(`qemu-vm: snapshot '${name}' restaurada`);
    return true;
  }

  delete_snapshot(name) {
    return this.#snapshots.delete(name);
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
          name, path: full, isDir: node.type === 'dir',
          bytes: node.type === 'dir' ? 0 : utf8Len(node.content),
          mode: formatMode(node), owner: node.owner || 'root',
        });
      }
      return JSON.stringify(items);
    } catch { return '[]'; }
  }

  export_snapshot_json() {
    const entries = [];
    const keys = Array.from(this.#nodes.keys()).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    for (const path of keys) {
      const node = this.#nodes.get(path);
      entries.push(
        node.type === 'dir'
          ? { path, type: 'dir', mode: node.mode, owner: node.owner || 'root' }
          : { path, type: 'file', content: node.content, mode: node.mode, owner: node.owner || 'root' }
      );
    }
    return JSON.stringify({ cwd: this.#cwd, entries }, null, 2);
  }

  import_snapshot_json(rawJson) {
    const parsed = JSON.parse(rawJson);
    if (!parsed || !Array.isArray(parsed.entries)) {
      throw new Error('Formato de instantánea JSON inválido');
    }
    const nextNodes = new Map([['/', { type: 'dir', mode: 0o755, owner: 'root', modifiedTick: 1 }]]);
    for (const entry of parsed.entries) {
      if (typeof entry?.path !== 'string' || !entry.path.startsWith('/')) continue;
      if (entry.type === 'dir') {
        nextNodes.set(entry.path, {
          type: 'dir', mode: Number(entry.mode ?? 0o755), owner: String(entry.owner ?? 'root'), modifiedTick: this.#nextTick(),
        });
      } else if (entry.type === 'file') {
        nextNodes.set(entry.path, {
          type: 'file', content: String(entry.content ?? ''), mode: Number(entry.mode ?? 0o644), owner: String(entry.owner ?? 'guest'), modifiedTick: this.#nextTick(),
        });
      }
    }
    this.#nodes = nextNodes;
    this.#cwd = typeof parsed.cwd === 'string' && nextNodes.get(parsed.cwd)?.type === 'dir' ? parsed.cwd : '/';
    this.#logKernel('vfs: sistema de archivos importado desde JSON');
    return true;
  }

  complete(line) {
    const trimmedStart = line.trimStart();
    if (!trimmedStart || !/\s/.test(trimmedStart)) {
      const all = new Set([...COMMAND_LIST.map(([c]) => c), 'clear', 'reset', ...this.#aliases.keys()]);
      return Array.from(all).filter(c => c.startsWith(trimmedStart)).sort().join('\n');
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
    } catch { return ''; }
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
