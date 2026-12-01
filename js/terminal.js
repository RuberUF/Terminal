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
  ['checksec', 'checksec <binario>', 'Analiza mitigaciones ELF (RELRO, Canary, NX, PIE, CET)'],
  ['readelf', 'readelf [-h|-S|-s] <binario>', 'Inspecciona cabeceras, secciones y símbolos ELF'],
  ['objdump', 'objdump [-d] <binario>', 'Desensambla la sección .text del binario'],
  ['strings', 'strings [-n N] <archivo>', 'Extrae cadenas ASCII imprimibles del archivo'],
  ['xxd', 'xxd [archivo]', 'Volcado hexadecimal y ASCII byte a byte'],
  ['ropgadget', 'ropgadget <binario>', 'Busca gadgets ROP ejecutables en .text'],
  ['cyclic', 'cyclic <N> | cyclic -l <patron>', 'Genera patrón De Bruijn o calcula offset'],
  ['gdb', 'gdb <binario> [vmmap|regs|stack|disass]', 'Depurador PWN estilo pwndbg'],
  ['pwn', 'pwn <binario> <payload>', 'Ejecuta binario vulnerable contra payload de exploit'],
  ['strace', 'strace <comando...>', 'Traza llamadas al sistema emitidas por un comando'],
  ['ebpf', 'ebpf <list|stat|attach|detach>', 'Inspecciona sondas eBPF del kernel en vivo'],
  ['sysctl', 'sysctl [-a | clave | clave=valor]', 'Lee o ajusta parámetros del kernel (ASLR, etc.)'],
  ['seccomp', 'seccomp', 'Muestra perfil de filtrado de syscalls Seccomp-BPF'],
  ['lsm', 'lsm', 'Muestra módulos de seguridad del kernel (Landlock/BPF)'],
  ['cc', 'cc <archivo.c> [-fno-stack-protector] [-no-pie] [-o out]', 'Compila código C en binario ELF virtual'],
  ['rustc', 'rustc <archivo.rs> [-o out]', 'Compila código Rust en binario ejecutable'],
  ['python3', 'python3 [-c codigo | script.py]', 'Evalúa expresiones Python / Pwntools (p64, * )'],
  ['git', 'git <init|status|add|commit|log>', 'Control de versiones Git dentro del VFS'],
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

function parseElfProfile(path, content) {
  if (!content.startsWith('\x7fELF')) return null;
  const openIdx = content.indexOf('[');
  const closeIdx = openIdx !== -1 ? content.indexOf(']', openIdx) : -1;
  const meta = openIdx !== -1 && closeIdx !== -1 ? content.slice(openIdx + 1, closeIdx) : '';
  const map = new Map();
  for (const pair of meta.split('|')) {
    const eq = pair.indexOf('=');
    if (eq !== -1) map.set(pair.slice(0, eq).trim(), pair.slice(eq + 1).trim());
  }
  let flag = null;
  const flagIdx = content.indexOf('FLAG{');
  if (flagIdx !== -1) {
    const endBrace = content.indexOf('}', flagIdx);
    if (endBrace !== -1) flag = content.slice(flagIdx, endBrace + 1);
  }
  const bufVal = map.get('BUF');
  const parsedBuf = bufVal !== undefined ? Number(bufVal) : null;
  return {
    name: fileName(path),
    pie: map.get('PIE') === '1',
    nx: map.get('NX') === '1',
    canary: map.get('CANARY') === '1',
    relro: map.get('RELRO') ?? 'Partial',
    cet: map.get('CET') === '1',
    entry: map.get('ENTRY') ?? '0x401050',
    winAddr: map.get('WIN') ?? null,
    overflowOffset: Number.isInteger(parsedBuf) ? parsedBuf : null,
    flag,
  };
}

function formatChecksec(path, p) {
  return [
    `[*] '${path}'`,
    '    Arch:       amd64-64-little',
    `    RELRO:      ${p.relro}`,
    `    Stack:      ${p.canary ? 'Canary found' : 'No canary found'}`,
    `    NX:         ${p.nx ? 'NX enabled' : 'NX disabled (RWX stack)'}`,
    `    PIE:        ${p.pie ? 'PIE enabled' : 'No PIE (0x400000)'}`,
    `    IBT/SHSTK:  ${p.cet ? 'CET / Shadow Stack enabled' : 'Disabled'}`,
  ].join('\n');
}

function formatReadelf(p, mode) {
  if (mode === 'h') {
    return [
      'ELF Header:',
      '  Magic:   7f 45 4c 46 02 01 01 00 00 00 00 00 00 00 00 00',
      '  Class:                             ELF64',
      "  Data:                              2's complement, little endian",
      '  Machine:                           Advanced Micro Devices X86-64',
      `  Type:                              ${p.pie ? 'DYN (Position-Independent Executable)' : 'EXEC (Executable file)'}`,
      `  Entry point address:               ${p.entry}`,
    ].join('\n');
  }
  if (mode === 'S') {
    return [
      'Section Headers:',
      '  [Nr] Name              Type             Address           Size',
      '  [ 1] .interp           PROGBITS         0x0000000000000318  0x00001c',
      `  [ 2] .text             PROGBITS         ${p.entry}  0x000340`,
      '  [ 3] .rodata           PROGBITS         0x0000000000402000  0x000120',
      '  [ 4] .got.plt          PROGBITS         0x0000000000404000  0x000048',
      '  [ 5] .data             PROGBITS         0x0000000000404050  0x000020',
      '  [ 6] .bss              NOBITS           0x0000000000404070  0x000080',
    ].join('\n');
  }
  const syms = [
    `Symbol table '.symtab' for ${p.name}:`,
    '   Num:    Value          Size Type    Bind   Name',
    `     1: ${p.entry}    48 FUNC    GLOBAL _start`,
    '     2: 0000000000401136    64 FUNC    GLOBAL vuln',
    '     3: 0000000000401176    32 FUNC    GLOBAL main',
  ];
  if (p.winAddr) syms.push(`     4: ${p.winAddr.padEnd(16, ' ')}    42 FUNC    GLOBAL win`);
  if (p.name === 'vault_rev') syms.push('     4: 0000000000001120    58 FUNC    GLOBAL xor_verify');
  syms.push('     5: 0000000000000000     0 FUNC    GLOBAL gets@GLIBC_2.2.5');
  syms.push('     6: 0000000000000000     0 FUNC    GLOBAL system@GLIBC_2.2.5');
  return syms.join('\n');
}

function formatObjdump(p) {
  if (p.name === 'vault_rev') {
    return [
      'Disassembly of section .text:',
      '',
      '0000000000001120 <xor_verify>:',
      '  1120: 55                    push   rbp',
      '  1121: 48 89 e5              mov    rbp,rsp',
      '  1124: 80 34 07 5a           xor    BYTE PTR [rdi+rax*1],0x5a',
      '  1128: 48 83 c0 01           add    rax,0x1',
      '  112c: 75 f6                 jne    1124 <xor_verify+0x4>',
      '  112e: b8 01 00 00 00        mov    eax,0x1',
      '  1133: 5d                    pop    rbp',
      '  1134: c3                    ret',
    ].join('\n');
  }
  if (p.name === 'heap_notes') {
    return [
      'Disassembly of section .text:',
      '',
      '0000000000001140 <alloc_note>:',
      '  1140: f3 0f 1e fa           endbr64',
      '  1144: 55                    push   rbp',
      '  1145: 48 89 e5              mov    rbp,rsp',
      '  1148: bf 40 00 00 00        mov    edi,0x40',
      '  114d: e8 fe fe ff ff        call   malloc@plt',
      '  1152: 5d                    pop    rbp',
      '  1153: c3                    ret',
      '',
      '0000000000001160 <delete_note>:',
      '  1160: f3 0f 1e fa           endbr64',
      '  1164: e8 c7 fe ff ff        call   free@plt  ; pointer not nulled (UAF)',
      '  1169: c3                    ret',
    ].join('\n');
  }
  const winBlock = p.winAddr
    ? [
        '',
        `${p.winAddr} <win>:`,
        '  401196: 55                    push   rbp',
        '  401197: 48 89 e5              mov    rbp,rsp',
        "  40119a: 48 8d 3d 63 0e 00 00  lea    rdi,[rip+0xe63]  # '/bin/sh'",
        '  4011a1: e8 9a fe ff ff        call   system@plt',
        '  4011a6: 5d                    pop    rbp',
        '  4011a7: c3                    ret',
      ].join('\n')
    : '';
  return [
    'Disassembly of section .text:',
    '',
    '0000000000401136 <vuln>:',
    '  401136: 55                    push   rbp',
    '  401137: 48 89 e5              mov    rbp,rsp',
    '  40113a: 48 83 ec 40           sub    rsp,0x40        ; buffer 64 bytes + saved RBP (8) = offset 72',
    '  40113e: 48 8d 45 c0           lea    rax,[rbp-0x40]',
    '  401142: 48 89 c7              mov    rdi,rax',
    '  401145: e8 e6 fe ff ff        call   gets@plt        ; <-- buffer overflow sin límites',
    '  40114a: c9                    leave',
    '  40114b: c3                    ret',
    '',
    '0000000000401176 <main>:',
    '  401176: 55                    push   rbp',
    '  401177: 48 89 e5              mov    rbp,rsp',
    '  40117a: e8 b7 ff ff ff        call   401136 <vuln>',
    '  40117f: b8 00 00 00 00        mov    eax,0x0',
    '  401184: 5d                    pop    rbp',
    `  401185: c3                    ret${winBlock}`,
  ].join('\n');
}

function formatRopGadgets(p) {
  const base = p.pie ? '0x000000000000' : '0x000000000040';
  return [
    `Gadgets encontrados en ${p.name}:`,
    `${base}1016 : ret`,
    `${base}114a : leave ; ret`,
    `${base}123b : pop rdi ; ret`,
    `${base}1239 : pop rsi ; pop r15 ; ret`,
    `${base}1241 : pop rbp ; ret`,
    `${base}1280 : xor eax, eax ; ret`,
    `${base}1294 : syscall ; ret`,
  ].join('\n');
}

function generateCyclic(len) {
  let out = '';
  for (let a = 97; a <= 122; a += 1) {
    for (let b = 97; b <= 122; b += 1) {
      for (let c = 97; c <= 122; c += 1) {
        for (let d = 97; d <= 122; d += 1) {
          for (const ch of [a, b, c, d]) {
            if (out.length >= len) return out;
            out += String.fromCharCode(ch);
          }
        }
      }
    }
  }
  return out;
}

function findCyclicOffset(needle) {
  const hay = generateCyclic(4096);
  if (needle.startsWith('0x')) {
    try {
      let val = BigInt(needle);
      let ascii = '';
      for (let i = 0; i < 8; i += 1) {
        const byte = Number(val & 0xffn);
        if (byte === 0) break;
        ascii += String.fromCharCode(byte);
        val >>= 8n;
      }
      if (ascii.length >= 4) {
        const pos = hay.indexOf(ascii.slice(0, 4));
        return pos === -1 ? null : pos;
      }
    } catch {
      // fall back to literal search
    }
  }
  const pos = hay.indexOf(needle);
  return pos === -1 ? null : pos;
}

function formatXxd(text) {
  const data = utf8Enc.encode(text);
  const lines = [];
  const limit = Math.min(data.length, 1024);
  for (let offset = 0; offset < limit; offset += 16) {
    const chunk = data.slice(offset, Math.min(offset + 16, limit));
    let hexPart = '';
    let asciiPart = '';
    for (let j = 0; j < chunk.length; j += 1) {
      const b = chunk[j];
      hexPart += b.toString(16).padStart(2, '0');
      if (j % 2 === 1) hexPart += ' ';
      asciiPart += b >= 0x20 && b <= 0x7e ? String.fromCharCode(b) : '.';
    }
    lines.push(`${offset.toString(16).padStart(8, '0')}: ${hexPart.padEnd(40, ' ')} ${asciiPart}`);
  }
  if (data.length > 1024) lines.push(`... (${data.length - 1024} bytes más omitidos)`);
  return lines.join('\n');
}

function formatStrings(text, minLen) {
  const data = utf8Enc.encode(text);
  const out = [];
  let cur = '';
  for (const b of data) {
    if (b >= 0x20 && b <= 0x7e) cur += String.fromCharCode(b);
    else {
      if (cur.length >= minLen) out.push(cur);
      cur = '';
    }
  }
  if (cur.length >= minLen) out.push(cur);
  return out.join('\n');
}

function parsePwnPayload(spec) {
  let totalLen = 0;
  let lastAddr = null;
  for (const rawPart of spec.split('+')) {
    const p = rawPart.trim();
    const star = p.indexOf('*');
    if (star !== -1) {
      const ch = p.slice(0, star).trim().replace(/^['"]|['"]$/g, '');
      const mult = Number.parseInt(p.slice(star + 1).trim(), 10);
      totalLen += Math.max(1, ch.length) * (Number.isFinite(mult) && mult > 0 ? mult : 1);
    } else if (p.startsWith('0x')) {
      totalLen += 8;
      lastAddr = p;
    } else {
      totalLen += p.length;
    }
  }
  return { totalLen, lastAddr };
}

function evalMiniPython(expr) {
  const trimmed = expr.trim();
  let inner = trimmed;
  if (trimmed.startsWith('print(') && trimmed.endsWith(')')) {
    inner = trimmed.slice(6, -1);
  }
  let out = '';
  for (const rawPart of inner.split('+')) {
    const p = rawPart.trim();
    if (p.startsWith('p64(') && p.endsWith(')')) {
      out += p.slice(4, -1).trim();
    } else if (p.includes('*')) {
      const star = p.indexOf('*');
      const s = p.slice(0, star).trim().replace(/^b/, '').replace(/^['"]|['"]$/g, '');
      const mult = Number.parseInt(p.slice(star + 1).trim(), 10);
      const count = Math.min(512, Number.isFinite(mult) && mult > 0 ? mult : 1);
      out += s.repeat(count);
    } else {
      out += p.replace(/^b/, '').replace(/^['"]|['"]$/g, '');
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
    '/home/guest/proyectos', '/opt', '/opt/ctf', '/proc', '/tmp', '/var', '/var/log',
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
    content: 'NAME="WasmOS Linux"\nVERSION="2.6 LTS (QEMU-WASM Kernel 6.12)"\nID=wasmos\nPRETTY_NAME="WasmOS Linux 2.6 LTS"\nKERNEL="6.12.0-wasm64-ebpf"\n',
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
    content: 'WasmOS 2.6 LTS (QEMU-WASM) · Kernel 6.12-ebpf · Reversing & PWN Lab\nComandos pro: checksec, readelf, objdump, ropgadget, cyclic, gdb, pwn, strace, ebpf, sysctl, cc, rustc, git',
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/docs/guia.txt', {
    type: 'file',
    content:
      'Guía avanzada WasmOS\n1. Reversing & PWN: checksec, readelf -s, objdump -d, strings, xxd, ropgadget, cyclic, gdb, pwn\n2. Kernel & Tracing: dmesg, strace <cmd>, ebpf list|stat, sysctl -a, seccomp, lsm\n3. Desarrollo: cc vuln.c -fno-stack-protector -no-pie -o app, rustc main.rs, python3 -c "...", git init\n4. Sistema & Red: ps, kill, systemctl, ss, ping, curl, pkg, sh script.sh, nano archivo',
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/home/guest/notas.txt', {
    type: 'file',
    content:
      'Retos en /opt/ctf:\n- /opt/ctf/vuln_stack: Stack overflow clásico (offset 72 -> win @ 0x00401196). Prueba:\n  pwn /opt/ctf/vuln_stack A*72+0x00401196\n- /opt/ctf/heap_notes: Binario endurecido (PIE + Full RELRO + Canary + CET).\n- /opt/ctf/vault_rev: Crackme reversing (revisa strings y objdump -d).',
    mode: 0o644,
    owner: 'guest',
    modifiedTick: 1,
  });
  map.set('/home/guest/proyectos/hola.sh', {
    type: 'file',
    content: '#!/bin/wasm-sh\necho "Diagnóstico de $HOSTNAME..."\nuname -a\nsysctl kernel.randomize_va_space\nebpf stat\n',
    mode: 0o755,
    owner: 'guest',
    modifiedTick: 1,
  });
  map.set('/home/guest/proyectos/vuln.c', {
    type: 'file',
    content: '#include <stdio.h>\n#include <stdlib.h>\n\nvoid win() {\n    system("/bin/sh");\n}\n\nvoid vuln() {\n    char buf[64];\n    gets(buf);\n}\n\nint main() {\n    vuln();\n    return 0;\n}\n',
    mode: 0o644,
    owner: 'guest',
    modifiedTick: 1,
  });
  map.set('/home/guest/proyectos/main.rs', {
    type: 'file',
    content: 'fn main() {\n    println!("Compilado con rustc en WasmOS 2.6!");\n}\n',
    mode: 0o644,
    owner: 'guest',
    modifiedTick: 1,
  });
  map.set('/home/guest/proyectos/exploit.py', {
    type: 'file',
    content: "# Exploit Pwntools para /opt/ctf/vuln_stack\nprint('A'*72 + p64(0x00401196))\n",
    mode: 0o644,
    owner: 'guest',
    modifiedTick: 1,
  });

  map.set('/opt/ctf/vuln_stack', {
    type: 'file',
    content: '\x7fELF\x02\x01\x01\x00[ELF64-x86_64|PIE=0|NX=0|CANARY=0|RELRO=Partial|ENTRY=0x401050|WIN=0x00401196|BUF=72]gets\0puts\0system\0/bin/sh\0FLAG{stack_smashed_like_a_pro}\0',
    mode: 0o755,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/opt/ctf/heap_notes', {
    type: 'file',
    content: '\x7fELF\x02\x01\x01\x00[ELF64-x86_64|PIE=1|NX=1|CANARY=1|RELRO=Full|CET=1|ENTRY=0x1140|HEAP=glibc-2.40-tcache]malloc\0free\0read\0tcache_entry_corrupted\0',
    mode: 0o755,
    owner: 'root',
    modifiedTick: 1,
  });
  map.set('/opt/ctf/vault_rev', {
    type: 'file',
    content: '\x7fELF\x02\x01\x01\x00[ELF64-x86_64|PIE=1|NX=1|CANARY=1|RELRO=Full|ENTRY=0x10a0|KEY=0x5a]xor_verify\0Access Denied\0FLAG{rev_xor_0x5a_master}\0',
    mode: 0o755,
    owner: 'root',
    modifiedTick: 1,
  });

  map.set('/dev/null', { type: 'file', content: '', mode: 0o666, owner: 'root', modifiedTick: 1 });
  map.set('/var/log/syslog', {
    type: 'file',
    content: '[boot] systemd[1]: Reached target Multi-User System.\n[boot] ebpf[12]: Loaded kprobe/sys_execve & xdp/eth0_filter.\n[boot] sshd[108]: Server listening on 0.0.0.0 port 22.\n',
    mode: 0o644,
    owner: 'root',
    modifiedTick: 1,
  });
  return map;
}

function initialBootLog() {
  return [
    '[    0.000000] Linux version 6.12.0-wasm64-ebpf (rustc@wasm-vm) (wasm-bindgen 0.2)',
    '[    0.004120] QEMU: Virtual Machine Q35-WASM (1 vCPU, 256MB RAM, CET/ASLR)',
    '[    0.011890] Memory: 249856K/262144K available (virtual heap)',
    '[    0.025400] VFS: Mounted root (tmpfs-wasm) read-write on /',
    '[    0.036500] LSM: Landlock & Seccomp-BPF initialized',
    '[    0.041010] bpf: Loaded 3 eBPF probes (sys_execve, openat, xdp/eth0)',
    '[    0.058320] systemd[1]: Started OpenSSH Daemon (port 22) & Periodic Scheduler.',
    '[    0.064900] systemd[1]: Reached target Multi-User System.',
  ];
}

function manPage(cmd) {
  const pages = {
    ls: 'NOMBRE\n  ls - lista el contenido de directorios\n\nSINOPSIS\n  ls [-a] [-l] [ruta...]\n\nOPCIONES\n  -a  Incluye entradas ocultas (. y ..)\n  -l  Formato largo con permisos, propietario y tamaño',
    cd: "NOMBRE\n  cd - cambia el directorio de trabajo\n\nSINOPSIS\n  cd [directorio]\n\nDETALLES\n  Sin argumentos vuelve a $HOME (~). Con '-' regresa al directorio anterior ($OLDPWD).",
    nano: 'NOMBRE\n  nano - editor de texto integrado en la consola\n\nSINOPSIS\n  nano <archivo>\n\nDETALLES\n  Abre el archivo en el editor de texto para modificarlo y guardarlo directamente en el VFS.',
    checksec: 'NOMBRE\n  checksec - inspecciona protecciones binarias ELF64\n\nSINOPSIS\n  checksec /opt/ctf/vuln_stack',
    pwn: 'NOMBRE\n  pwn - ejecuta un binario vulnerable contra un payload\n\nSINOPSIS\n  pwn <binario> <payload>\n\nEJEMPLO\n  pwn /opt/ctf/vuln_stack A*72+0x00401196',
    gdb: 'NOMBRE\n  gdb - depurador pwndbg simulado\n\nSINOPSIS\n  gdb <binario> [vmmap|regs|stack|disass]',
    ebpf: 'NOMBRE\n  ebpf - controla sondas eBPF del kernel\n\nSINOPSIS\n  ebpf <list|stat|attach|detach> [programa]',
    sysctl: 'NOMBRE\n  sysctl - ajusta parámetros del kernel en caliente\n\nEJEMPLO\n  sysctl kernel.randomize_va_space=0',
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
  #sysctl = new Map([
    ['kernel.randomize_va_space', '2'],
    ['kernel.kptr_restrict', '1'],
    ['kernel.unprivileged_bpf_disabled', '0'],
    ['kernel.io_uring_disabled', '0'],
    ['vm.swappiness', '10'],
    ['net.ipv4.ip_forward', '0'],
  ]);
  #ebpfProbes = [
    { id: 1, hook: 'kprobe/sys_execve', name: 'trace_exec', attached: true, hits: 14 },
    { id: 2, hook: 'tp/syscalls/sys_enter_openat', name: 'audit_open', attached: true, hits: 32 },
    { id: 3, hook: 'xdp/eth0', name: 'xdp_drop_bogons', attached: true, hits: 8 },
  ];
  #dmesg = initialBootLog();
  #packages = new Set(['coreutils', 'wasm-sh', 'openssh', 'nano', 'curl', 'gdb', 'rustc']);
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
      return 'Linux version 6.12.0-wasm64-ebpf (rustc@wasm-vm) (wasm-bindgen 0.2.100) #1 SMP';
    }
    if (path === '/proc/cpuinfo') {
      return 'processor\t: 0\nvendor_id\t: QEMU-WASM\nmodel name\t: WebAssembly Virtual CPU @ 3.20GHz\ncpu cores\t: 1\nflags\t\t: wasm32 simd128 bulk-memory cet ibt\n';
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
    if (cmd === 'info' && arg === 'status') return 'VM status: running (QEMU-WASM Q35 / Kernel 6.12-ebpf)';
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
      for (const probe of this.#ebpfProbes) {
        if (probe.attached && probe.name === 'trace_exec') probe.hits += 1;
      }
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
      for (const probe of this.#ebpfProbes) {
        if (probe.attached && probe.name === 'audit_open') probe.hits += 1;
      }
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
        if ((node.mode & 0o111) !== 0) {
          if (node.content.startsWith('\x7fELF')) {
            return `[WasmOS ELF Loader] Ejecutando ${scriptPath}... (usa 'pwn ${scriptPath} <payload>' o 'gdb ${scriptPath}')`;
          }
          return this.#runScript(scriptPath);
        }
        throw new ShellError(126, `Permiso denegado: ${scriptPath} (usa chmod +x / 755)`);
      }
    }

    switch (name) {
      case 'help':
        if (args.length > 0) throw new ShellError(2, 'Uso: help');
        return [
          'Comandos disponibles:',
          ...COMMAND_LIST.map(([, usage, desc]) => `${usage.padEnd(52, ' ')} ${desc}`),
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
      case 'checksec': return this.#cmdChecksec(args);
      case 'readelf': return this.#cmdReadelf(args);
      case 'objdump': return this.#cmdObjdump(args);
      case 'strings': return this.#cmdStrings(args, stdin);
      case 'xxd':
      case 'hexdump': return this.#cmdXxd(args, stdin);
      case 'ropgadget': return this.#cmdRopgadget(args);
      case 'cyclic': return this.#cmdCyclic(args);
      case 'gdb':
      case 'pwndbg': return this.#cmdGdb(args);
      case 'pwn': return this.#cmdPwn(args);
      case 'strace': return this.#cmdStrace(args);
      case 'ebpf': return this.#cmdEbpf(args);
      case 'sysctl': return this.#cmdSysctl(args);
      case 'seccomp':
        return 'Seccomp-BPF: SECCOMP_MODE_FILTER (activo)\nSyscalls permitidas: read, write, openat, close, mmap, execve, exit_group\nSyscalls bloqueadas: ptrace_raw, kexec_load, init_module';
      case 'lsm':
        return 'LSM activos: capability, landlock (v5), bpf, yama (ptrace_scope=1)';
      case 'cc':
      case 'gcc': return this.#cmdCc(args);
      case 'rustc': return this.#cmdRustc(args);
      case 'python3': return this.#cmdPython3(args);
      case 'git': return this.#cmdGit(args);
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
          ? 'WasmOS wasm-vm 6.12.0-wasm64-ebpf #1 SMP QEMU-WASM wasm32/x86_64 Rust'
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

  #aslrEnabled() {
    return this.#sysctl.get('kernel.randomize_va_space') !== '0';
  }

  #loadElf(raw) {
    const path = this.#resolve(raw);
    const node = this.#nodes.get(path);
    if (!node) throw new ShellError(1, `No existe el binario: ${path}`);
    if (node.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
    const profile = parseElfProfile(path, node.content);
    if (!profile) throw new ShellError(1, `No es un binario ELF64 válido: ${path}`);
    return { path, profile };
  }

  #cmdChecksec(args) {
    if (!args[0]) throw new ShellError(2, 'Uso: checksec <binario>');
    const { path, profile } = this.#loadElf(args[0]);
    return formatChecksec(path, profile);
  }

  #cmdReadelf(args) {
    let mode = 's';
    let target = null;
    for (const arg of args) {
      if (arg === '-h') mode = 'h';
      else if (arg === '-S') mode = 'S';
      else if (arg === '-s') mode = 's';
      else if (arg.startsWith('-')) throw new ShellError(2, `Opción inválida en readelf: ${arg}`);
      else target = arg;
    }
    if (!target) throw new ShellError(2, 'Uso: readelf [-h|-S|-s] <binario>');
    const { profile } = this.#loadElf(target);
    return formatReadelf(profile, mode);
  }

  #cmdObjdump(args) {
    const raw = args.find(a => !a.startsWith('-'));
    if (!raw) throw new ShellError(2, 'Uso: objdump [-d] <binario>');
    const { profile } = this.#loadElf(raw);
    return formatObjdump(profile);
  }

  #cmdStrings(args, stdin) {
    let minLen = 4;
    const files = [];
    for (let i = 0; i < args.length; i += 1) {
      if (args[i] === '-n') {
        const v = args[i + 1];
        if (v === undefined) throw new ShellError(2, 'Falta N después de -n');
        const n = Number(v);
        if (!Number.isInteger(n) || n < 1) throw new ShellError(2, 'Número inválido');
        minLen = n;
        i += 1;
      } else {
        files.push(args[i]);
      }
    }
    const text = this.#readInputOrFiles(files, stdin);
    return formatStrings(text, minLen);
  }

  #cmdXxd(args, stdin) {
    const files = args.filter(a => !a.startsWith('-'));
    const text = this.#readInputOrFiles(files, stdin);
    return formatXxd(text);
  }

  #cmdRopgadget(args) {
    const raw = args.find(a => !a.startsWith('-'));
    if (!raw) throw new ShellError(2, 'Uso: ropgadget <binario>');
    const { profile } = this.#loadElf(raw);
    return formatRopGadgets(profile);
  }

  #cmdCyclic(args) {
    if (args.length === 2 && args[0] === '-l') {
      const off = findCyclicOffset(args[1]);
      if (off === null) throw new ShellError(1, `Patrón '${args[1]}' no encontrado en el ciclo`);
      return `Patrón '${args[1]}' encontrado en el offset: ${off}`;
    }
    const len = Number(args[0]);
    if (!Number.isInteger(len) || len <= 0 || len > 2048) {
      throw new ShellError(2, 'Uso: cyclic <N (1..2048)> | cyclic -l <patron>');
    }
    return generateCyclic(len);
  }

  #cmdGdb(args) {
    const subs = new Set(['vmmap', 'regs', 'stack', 'disass']);
    const raw = args.find(a => !a.startsWith('-') && !subs.has(a));
    if (!raw) throw new ShellError(2, 'Uso: gdb <binario> [vmmap|regs|stack|disass]');
    const { path, profile } = this.#loadElf(raw);
    const sub = args.find(a => subs.has(a)) ?? 'regs';
    const aslr = this.#aslrEnabled();
    if (sub === 'vmmap') {
      const textBase = profile.pie
        ? (aslr ? '0x555555554000' : '0x555555554000 (ASLR OFF)')
        : '0x000000400000';
      const libcBase = aslr ? '0x7ffff7d90000' : '0x7ffff7d80000 (ASLR OFF)';
      const stackPerm = profile.nx ? 'rw-p' : 'rwxp (NX OFF)';
      return [
        'LEGEND: STACK | HEAP | CODE | DATA',
        'Start              End                Perm  File',
        `${textBase}     0x000000403000     r-xp  ${path}`,
        '0x000000604000     0x000000625000     rw-p  [heap]',
        `${libcBase}     0x7ffff7f40000     r-xp  /lib/x86_64-linux-gnu/libc.so.6`,
        `0x7ffffffde000     0x7ffffffff000     ${stackPerm}  [stack]`,
      ].join('\n');
    }
    if (sub === 'stack') {
      return "00:0000│ rsp  0x7fffffffe100 ◂— 'aaaaaaaabaaaaaaacaaaaaaadaaaaaaa'\n01:0008│      0x7fffffffe108 ◂— 0x00007fffffffe210\n08:0040│ rbp  0x7fffffffe140 ◂— 0x00007fffffffe160\n09:0048│      0x7fffffffe148 —▸ 0x000000000040117f (main+9) ◂— mov eax, 0";
    }
    if (sub === 'disass') return formatObjdump(profile);
    return [
      `pwndbg> target: ${path} (ASLR: ${aslr ? 'ON' : 'OFF'})`,
      ' RAX  0x0',
      ' RBX  0x401050',
      ' RCX  0x7ffff7e1a200',
      ' RDX  0x0',
      ' RDI  0x7fffffffe100',
      ' RSI  0x7fffffffe228',
      ' RBP  0x7fffffffe140',
      ' RSP  0x7fffffffe100',
      ` RIP  ${profile.entry}`,
      ' EFLAGS 0x246 [ PF ZF IF ]',
    ].join('\n');
  }

  #cmdPwn(args) {
    if (args.length < 2) {
      throw new ShellError(2, 'Uso: pwn <binario> <payload> (ej. pwn /opt/ctf/vuln_stack A*72+0x00401196)');
    }
    const { path, profile } = this.#loadElf(args[0]);
    const payloadSpec = args.slice(1).join('');
    const { totalLen, lastAddr } = parsePwnPayload(payloadSpec);
    if (profile.overflowOffset === null) {
      return `[*] Ejecutando ${path} con payload de ${totalLen} bytes...\n[+] El binario procesó la entrada de forma segura (sin overflow directo de stack).`;
    }
    const offset = profile.overflowOffset;
    if (totalLen <= offset) {
      return `[*] Ejecutando ${path} con ${totalLen} bytes (offset crítico: ${offset}).\n[+] Salida normal (exit 0). Prueba incrementar el payload.`;
    }
    if (profile.canary) {
      this.#logKernel(`kernel: ${path}[998]: stack smashing detected (canary corrupted)`);
      throw new ShellError(
        134,
        `*** stack smashing detected ***: ${path} terminated (SIGABRT)\n[!] Stack Canary intacto requerido antes del offset ${offset}. Recompila con -fno-stack-protector.`
      );
    }
    if (lastAddr && profile.winAddr) {
      const normAddr = lastAddr.replace(/^0x/i, '').replace(/^0+/, '').toLowerCase();
      const normWin = profile.winAddr.replace(/^0x/i, '').replace(/^0+/, '').toLowerCase();
      if (normAddr === normWin && totalLen >= offset + 4) {
        this.#logKernel(`pwn: RIP hijacked in ${path} -> ${profile.winAddr}`);
        const flag = profile.flag ?? 'FLAG{pwned}';
        return `[*] Ejecutando ${path}...\n[+] Buffer overflow detectado en offset ${offset}!\n[+] RIP sobrescrito -> ${profile.winAddr} <win>\n[+] Shell interactiva obtenida (# root)\n${flag}`;
      }
    }
    this.#logKernel(`kernel: ${path}[999]: segfault at 0x4141414141414141 ip 0x4141414141414141`);
    throw new ShellError(
      139,
      `SIGSEGV (Segmentation fault) en ${path}!\nRSP = 0x7fffffffe148 | RBP = 0x4141414141414141 | RIP = ${lastAddr ?? '0x4141414141414141'}\nPista: offset al saved RIP es ${offset} bytes.`
    );
  }

  #cmdStrace(args) {
    if (args.length === 0) throw new ShellError(2, 'Uso: strace <comando...>');
    const targetCmd = args.join(' ');
    const bin = args[0];
    const trace = [
      `execve("/bin/${bin}", ["${bin}"], 0x7ffd8a10 /* 9 vars */) = 0`,
      'brk(NULL)                               = 0x555555559000',
      'mmap(NULL, 8192, PROT_READ|PROT_WRITE, MAP_PRIVATE|MAP_ANONYMOUS, -1, 0) = 0x7ffff7ff8000',
    ];
    if (args[1] && !args[1].startsWith('-')) {
      trace.push(`openat(AT_FDCWD, "${args[1]}", O_RDONLY) = 3`);
    }
    try {
      const out = this.#executeSimple({ args, redirect: null }, null);
      const preview = out.slice(0, 24).replace(/\n/g, '\\n');
      const len = utf8Len(out);
      trace.push(`write(1, "${preview}"..., ${len}) = ${len}`);
      trace.push('exit_group(0)                           = ?');
      trace.push(`+++ exited with 0 (${targetCmd}) +++`);
      return out ? `${out}\n\n${trace.join('\n')}` : trace.join('\n');
    } catch (err) {
      const code = err instanceof ShellError ? err.code : 1;
      const msg = err instanceof Error ? err.message : String(err);
      trace.push(`exit_group(${code})                           = ?`);
      throw new ShellError(code, `${msg}\n\n${trace.join('\n')}`);
    }
  }

  #cmdEbpf(args) {
    const sub = args[0] ?? 'list';
    if (sub === 'list' || sub === 'stat') {
      const lines = ['ID  HOOK                           PROGRAM           STATE     HITS'];
      for (const p of this.#ebpfProbes) {
        lines.push(
          `${String(p.id).padEnd(3, ' ')} ${p.hook.padEnd(30, ' ')} ${p.name.padEnd(17, ' ')} ${(p.attached ? 'attached' : 'detached').padEnd(9, ' ')} ${p.hits}`
        );
      }
      return lines.join('\n');
    }
    if (sub === 'attach' || sub === 'detach') {
      const name = args[1];
      if (!name) throw new ShellError(2, `Uso: ebpf ${sub} <programa>`);
      const probe = this.#ebpfProbes.find(p => p.name === name);
      if (!probe) throw new ShellError(1, `Programa eBPF no encontrado: ${name}`);
      probe.attached = sub === 'attach';
      return `Sonda eBPF '${name}' ${probe.attached ? 'adjuntada' : 'desadjuntada'}.`;
    }
    throw new ShellError(2, 'Uso: ebpf <list|stat|attach|detach> [programa]');
  }

  #cmdSysctl(args) {
    if (args.length === 0 || (args.length === 1 && args[0] === '-a')) {
      return Array.from(this.#sysctl.entries())
        .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
        .map(([k, v]) => `${k} = ${v}`)
        .join('\n');
    }
    const arg = args[0];
    const eq = arg.indexOf('=');
    if (eq !== -1) {
      const k = arg.slice(0, eq);
      const v = arg.slice(eq + 1);
      if (!this.#sysctl.has(k)) throw new ShellError(1, `sysctl: clave desconocida '${k}'`);
      this.#sysctl.set(k, v);
      this.#logKernel(`sysctl: ${k} ajustado a ${v}`);
      return `${k} = ${v}`;
    }
    if (this.#sysctl.has(arg)) return `${arg} = ${this.#sysctl.get(arg)}`;
    throw new ShellError(1, `sysctl: clave desconocida '${arg}'`);
  }

  #cmdCc(args) {
    let srcFile = null;
    let outFile = 'a.out';
    let pie = true;
    let nx = true;
    let canary = true;
    for (let i = 0; i < args.length; i += 1) {
      const a = args[i];
      if (a === '-fno-stack-protector') canary = false;
      else if (a === '-no-pie') pie = false;
      else if (a === '-z' && args[i + 1] === 'execstack') {
        nx = false;
        i += 1;
      } else if (a === '-o') {
        if (args[i + 1] === undefined) throw new ShellError(2, 'Falta nombre después de -o');
        outFile = args[i + 1];
        i += 1;
      } else if (!a.startsWith('-')) {
        srcFile = a;
      }
    }
    if (!srcFile) {
      throw new ShellError(2, 'Uso: cc <archivo.c> [-fno-stack-protector] [-z execstack] [-no-pie] [-o salida]');
    }
    const srcPath = this.#resolve(srcFile);
    const srcNode = this.#nodes.get(srcPath);
    if (!srcNode || srcNode.type === 'dir') throw new ShellError(1, `No existe el fuente: ${srcPath}`);
    const outPath = this.#resolve(outFile);
    const hasWin = srcNode.content.includes('win(');
    const elf = `\x7fELF\x02\x01\x01\x00[ELF64-x86_64|PIE=${pie ? 1 : 0}|NX=${nx ? 1 : 0}|CANARY=${canary ? 1 : 0}|RELRO=${pie ? 'Full' : 'Partial'}|ENTRY=0x401050${hasWin ? '|WIN=0x00401196' : ''}|BUF=72]compiled_from_${fileName(srcPath)}\0FLAG{compiled_custom_elf}\0`;
    this.#writeFile(outPath, elf, false);
    this.#nodes.get(outPath).mode = 0o755;
    return `cc: compilado ${srcPath} -> ${outPath} (ELF64 x86_64)`;
  }

  #cmdRustc(args) {
    let srcFile = null;
    let outFile = null;
    for (let i = 0; i < args.length; i += 1) {
      if (args[i] === '-o') {
        if (args[i + 1] === undefined) throw new ShellError(2, 'Falta nombre después de -o');
        outFile = args[i + 1];
        i += 1;
      } else if (!args[i].startsWith('-')) {
        srcFile = args[i];
      }
    }
    if (!srcFile) throw new ShellError(2, 'Uso: rustc <archivo.rs> [-o salida]');
    const srcPath = this.#resolve(srcFile);
    const srcNode = this.#nodes.get(srcPath);
    if (!srcNode || srcNode.type === 'dir') throw new ShellError(1, `No existe el fuente Rust: ${srcPath}`);
    const outName = outFile ?? fileName(srcPath).replace(/\.rs$/, '');
    const outPath = this.#resolve(outName);
    const elf = `\x7fELF\x02\x01\x01\x00[ELF64-x86_64|PIE=1|NX=1|CANARY=1|RELRO=Full|CET=1|ENTRY=0x1140]rustc_binary_${fileName(srcPath)}\0`;
    this.#writeFile(outPath, elf, false);
    this.#nodes.get(outPath).mode = 0o755;
    return `rustc: compilado ${srcPath} -> ${outPath} (release, CET+PIE)`;
  }

  #cmdPython3(args) {
    if (args.length >= 2 && args[0] === '-c') {
      return evalMiniPython(args.slice(1).join(' '));
    }
    const file = args[0];
    if (!file) throw new ShellError(2, 'Uso: python3 -c "<expr>" | python3 <script.py>');
    const path = this.#resolve(file);
    const node = this.#nodes.get(path);
    if (!node) throw new ShellError(1, `No existe: ${path}`);
    if (node.type === 'dir') throw new ShellError(1, `Es un directorio: ${path}`);
    const out = [];
    for (const line of node.content.split(/\r?\n/)) {
      const trimmed = line.trim();
      if (!trimmed || trimmed.startsWith('#')) continue;
      out.push(evalMiniPython(trimmed));
    }
    return out.join('\n');
  }

  #cmdGit(args) {
    const sub = args[0] ?? 'status';
    const gitDir = this.#resolve('.git');
    if (sub === 'init') {
      this.#cmdMkdir(['-p', '.git']);
      this.#writeFile(`${gitDir}/HEAD`, 'ref: refs/heads/main\n', false);
      this.#writeFile(`${gitDir}/log`, '', false);
      return `Repositorio Git vacío inicializado en ${gitDir}/`;
    }
    this.#requireDir(gitDir);
    if (sub === 'status') {
      const entries = this.#children(this.#cwd).length;
      return `En la rama main\nDirectorio actual con ${entries} entradas bajo control.`;
    }
    if (sub === 'add') return 'Cambios preparados en el índice (stage).';
    if (sub === 'commit') {
      const mIdx = args.indexOf('-m');
      const msg = mIdx !== -1 && args[mIdx + 1] !== undefined ? args[mIdx + 1] : 'commit';
      const hash = ((this.#tick * 2654435761) & 0xfffffff).toString(16).padStart(7, '0');
      this.#writeFile(`${gitDir}/log`, `${hash} ${msg}\n`, true);
      return `[main ${hash}] ${msg}`;
    }
    if (sub === 'log') {
      const logNode = this.#nodes.get(`${gitDir}/log`);
      return logNode && logNode.type === 'file' && logNode.content ? logNode.content.trimEnd() : 'Sin commits todavía.';
    }
    throw new ShellError(2, 'Uso: git <init|status|add|commit -m msg|log>');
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

  list_elf_binaries_json() {
    const items = [];
    const keys = Array.from(this.#nodes.keys()).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    for (const path of keys) {
      const node = this.#nodes.get(path);
      if (node?.type !== 'file') continue;
      const prof = parseElfProfile(path, node.content);
      if (prof) {
        items.push({
          path,
          name: prof.name,
          pie: prof.pie,
          nx: prof.nx,
          canary: prof.canary,
          relro: prof.relro,
        });
      }
    }
    return JSON.stringify(items);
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
      sysctl: new Map(this.#sysctl),
      ebpfProbes: this.#ebpfProbes.map(p => ({ ...p })),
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
    if (snap.sysctl) this.#sysctl = new Map(snap.sysctl);
    if (snap.ebpfProbes) this.#ebpfProbes = snap.ebpfProbes.map(p => ({ ...p }));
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
