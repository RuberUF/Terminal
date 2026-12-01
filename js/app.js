const el = id => document.getElementById(id);
const input = el('comando');
const log = el('historial');

const state = {
  Session: null,
  session: null,
  activeTab: 'tty1',
  paused: false,
  snapshotSeq: 1,
  previewPath: '',
  editorPath: '',
  history: [],
  cursor: 0,
  draft: '',
  catalog: [],
  engineLabel: 'JS',
  revMode: 'disass',
  revBinary: '/opt/ctf/vuln_stack',
  ttyLogs: { tty1: [], tty2: [], monitor: [] },
};

const uiCommands = ['clear', 'reset'];

function preference(key, value) {
  const name = `wasmos-workstation:${key}`;
  const legacyName = `terminal-l0l:${key}`;
  try {
    if (value === undefined) {
      const current = localStorage.getItem(name);
      if (current !== null) return JSON.parse(current);
      const legacy = localStorage.getItem(legacyName);
      return legacy !== null ? JSON.parse(legacy) : null;
    }
    if (value === null) {
      localStorage.removeItem(name);
      localStorage.removeItem(legacyName);
    } else {
      localStorage.setItem(name, JSON.stringify(value));
    }
  } catch {
    return null;
  }
}

let feedbackTimer = null;
function feedback(text) {
  const node = el('feedback');
  if (!node) return;
  node.textContent = text;
  if (feedbackTimer) clearTimeout(feedbackTimer);
  if (text) {
    feedbackTimer = setTimeout(() => {
      node.textContent = '';
    }, 3200);
  }
}

function setTheme(theme) {
  document.documentElement.dataset.theme = theme;
  const btn = el('theme');
  if (!btn) return;
  const isLight = theme === 'light';
  btn.setAttribute('aria-pressed', String(isLight));
  btn.textContent = isLight ? 'Tema oscuro' : 'Tema claro';
}

setTheme(preference('theme') === 'light' ? 'light' : 'dark');
el('theme').onclick = () => {
  const next = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
  setTheme(next);
  preference('theme', next);
  feedback(next === 'light' ? 'Tema claro activado.' : 'Tema oscuro activado.');
};

el('remember').checked = preference('remember') === true;
if (el('remember').checked) {
  const saved = preference('history');
  if (Array.isArray(saved)) {
    state.history = saved.filter(item => typeof item === 'string').slice(-200);
  }
}
el('remember').onchange = () => {
  const remember = el('remember').checked;
  preference('remember', remember);
  preference('history', remember ? state.history : null);
  feedback(remember ? 'Historial persistente activado.' : 'Historial local borrado.');
};

function formatBytes(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  return `${(bytes / 1024).toFixed(1)} KB`;
}

function currentLogBucket() {
  if (state.activeTab === 'tty2') return 'tty2';
  if (state.activeTab === 'monitor') return 'monitor';
  return 'tty1';
}

function renderActiveLog() {
  const bucket = currentLogBucket();
  const entries = state.ttyLogs[bucket];
  const fragment = document.createDocumentFragment();
  for (const item of entries) {
    const line = document.createElement('div');
    line.className = `line ${item.kind}`;
    line.textContent = item.text;
    fragment.append(line);
  }
  log.replaceChildren(fragment);
  applyLogFilter();
  log.scrollTop = log.scrollHeight;
  el('copy').disabled = entries.length === 0;
}

function printTo(bucket, text, kind) {
  state.ttyLogs[bucket].push({ text, kind });
  if (state.ttyLogs[bucket].length > 500) state.ttyLogs[bucket].shift();
  if (currentLogBucket() === bucket) {
    const follow = log.scrollHeight - log.clientHeight - log.scrollTop < 48;
    const line = document.createElement('div');
    line.className = `line ${kind}`;
    line.textContent = text;
    log.append(line);
    applyLogFilter();
    if (follow) log.scrollTop = log.scrollHeight;
    el('copy').disabled = false;
  }
}

function print(text, kind) {
  printTo(currentLogBucket(), text, kind);
}

function applyLogFilter() {
  const q = (el('log-filter')?.value ?? '').trim().toLowerCase();
  for (const line of log.children) {
    if (!q || line.textContent.toLowerCase().includes(q)) {
      line.classList.remove('filtered-out');
    } else {
      line.classList.add('filtered-out');
    }
  }
}

el('log-filter').oninput = applyLogFilter;

function hideCompletions() {
  const box = el('completions');
  if (!box) return;
  box.hidden = true;
  box.replaceChildren();
}

function showCompletions(items) {
  const box = el('completions');
  if (!box) return;
  const nodes = items.map(item => {
    const span = document.createElement('span');
    span.textContent = item;
    return span;
  });
  box.replaceChildren(...nodes);
  box.hidden = false;
}

function updatePromptLabel() {
  if (!state.session) return;
  if (state.activeTab === 'monitor') {
    el('prompt').textContent = 'qemu>';
    input.placeholder = 'Comando del monitor QEMU (ej. info status, info mem, savevm base, system_reset)';
    return;
  }
  const user = state.session.current_user();
  const host = state.session.hostname();
  const cwd = state.session.cwd();
  const sigil = user === 'root' ? '#' : '$';
  el('prompt').textContent = `${user}@${host}:${cwd} ${sigil}`;
  input.placeholder = 'Escribe un comando (ej. help, service nginx start, nano notas.txt, sh ~/proyectos/hola.sh)';
}

function renderExplorer(cwd) {
  const explorer = el('explorer');
  if (!explorer || !state.session) return;
  el('up-dir').disabled = cwd === '/';

  let entries = [];
  try {
    entries = JSON.parse(state.session.list_entries_json('.'));
  } catch {
    entries = [];
  }

  if (entries.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'muted-meta';
    empty.textContent = '(directorio vacío)';
    explorer.replaceChildren(empty);
    return;
  }

  entries.sort((a, b) => {
    if (a.isDir !== b.isDir) return a.isDir ? -1 : 1;
    return a.name.localeCompare(b.name);
  });

  const buttons = entries.map(entry => {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = `explorer-item ${entry.isDir ? 'is-dir' : 'is-file'}`;
    btn.title = `${entry.mode} · ${entry.owner} · ${entry.path}`;

    const nameSpan = document.createElement('span');
    nameSpan.className = 'explorer-name';
    nameSpan.textContent = entry.isDir ? `${entry.name}/` : entry.name;

    const metaSpan = document.createElement('span');
    metaSpan.className = 'explorer-size';
    metaSpan.textContent = entry.isDir ? 'dir' : formatBytes(entry.bytes);

    btn.append(nameSpan, metaSpan);
    btn.onclick = () => {
      if (entry.isDir) {
        runCommandLine(`cd ${quoteArg(entry.path)}`);
      } else {
        openPreview(entry.path);
      }
      input.focus();
    };
    return btn;
  });

  explorer.replaceChildren(...buttons);
}

function quoteArg(arg) {
  return /\s/.test(arg) ? `'${arg}'` : arg;
}

function openPreview(path) {
  state.previewPath = path;
  const content = state.session.preview_file(path);
  el('preview-title').textContent = path;
  el('preview-content').textContent = content || '(archivo vacío)';
  el('preview-box').hidden = false;
}

el('preview-close').onclick = () => {
  el('preview-box').hidden = true;
  state.previewPath = '';
};

el('preview-edit').onclick = () => {
  if (state.previewPath) openEditor(state.previewPath);
};

el('up-dir').onclick = () => {
  runCommandLine('cd ..');
  input.focus();
};

el('new-file-btn').onclick = () => {
  const row = el('new-file-row');
  row.hidden = !row.hidden;
  if (!row.hidden) el('new-file-name').focus();
};

function createFromExplorer() {
  const raw = el('new-file-name').value.trim();
  if (!raw || !state.session) return;
  if (raw.endsWith('/')) {
    runCommandLine(`mkdir -p ${quoteArg(raw.slice(0, -1))}`);
  } else {
    runCommandLine(`touch ${quoteArg(raw)}`);
  }
  el('new-file-name').value = '';
  el('new-file-row').hidden = true;
  input.focus();
}

el('new-file-create').onclick = createFromExplorer;
el('new-file-name').onkeydown = event => {
  if (event.key === 'Enter') {
    event.preventDefault();
    createFromExplorer();
  }
};

function isBinaryUpload(bytes) {
  if (
    bytes.length >= 4 &&
    bytes[0] === 0x7f &&
    bytes[1] === 0x45 &&
    bytes[2] === 0x4c &&
    bytes[3] === 0x46
  ) {
    return true;
  }
  for (let i = 0; i < Math.min(bytes.length, 4096); i += 1) {
    if (bytes[i] === 0) return true;
  }
  try {
    new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    return false;
  } catch {
    return true;
  }
}

async function uploadFileIntoVfs(file, destDir) {
  const bytes = new Uint8Array(await file.arrayBuffer());
  const safeName = (file.name || 'uploaded.bin').replace(/[/\\]/g, '_');
  const base = destDir === '/' ? '' : destDir.replace(/\/+$/, '');
  const targetPath = `${base}/${safeName}`;
  const binary = isBinaryUpload(bytes);
  const ok = binary
    ? state.session.write_binary_direct(targetPath, bytes)
    : state.session.write_file_direct(targetPath, new TextDecoder('utf-8').decode(bytes));
  if (!ok) return { ok: false, path: targetPath, isElf: false };
  let isElf = false;
  try {
    const elfs = JSON.parse(state.session.list_elf_binaries_json());
    isElf = elfs.some(item => item.path === targetPath);
  } catch {
    isElf = false;
  }
  return { ok: true, path: targetPath, isElf, size: bytes.length };
}

el('upload-file-btn').onclick = () => el('upload-file-input').click();
el('upload-file-input').onchange = async event => {
  const files = Array.from(event.target.files ?? []);
  event.target.value = '';
  if (files.length === 0 || !state.session) return;
  const cwd = state.session.cwd();
  let lastElf = '';
  let uploadedCount = 0;
  for (const file of files) {
    const res = await uploadFileIntoVfs(file, cwd);
    if (res.ok) {
      uploadedCount += 1;
      print(`Archivo subido: ${res.path} (${formatBytes(res.size)})${res.isElf ? ' [ELF]' : ''}`, 'notice');
      if (res.isElf) lastElf = res.path;
    }
  }
  if (lastElf) state.revBinary = lastElf;
  if (uploadedCount > 0) {
    feedback(`${uploadedCount} archivo(s) cargado(s) en ${cwd}.`);
    refresh('upload');
  } else {
    feedback('No se pudieron cargar los archivos seleccionados.');
  }
};

function openEditor(path) {
  const content = state.session.preview_file(path);
  if (content.startsWith('[Archivo binario:')) {
    feedback('Archivo binario: usa xxd, file, readelf u objdump para analizarlo.');
    return;
  }
  state.editorPath = path;
  el('editor-path').textContent = path;
  el('editor-textarea').value = content;
  el('editor-panel').hidden = false;
  el('editor-textarea').focus();
}

function closeEditor() {
  el('editor-panel').hidden = true;
  state.editorPath = '';
  input.focus();
}

function saveEditor() {
  if (!state.editorPath || !state.session) return;
  const ok = state.session.write_file_direct(state.editorPath, el('editor-textarea').value);
  if (ok) {
    feedback(`Archivo guardado: ${state.editorPath}`);
    if (state.previewPath === state.editorPath) openPreview(state.editorPath);
    refresh('editor');
  } else {
    feedback('No se pudo guardar el archivo.');
  }
}

el('editor-save').onclick = saveEditor;
el('editor-cancel').onclick = closeEditor;
el('editor-textarea').onkeydown = event => {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
    event.preventDefault();
    saveEditor();
  }
};

function renderSnapshots() {
  const box = el('snapshots-list');
  if (!box || !state.session) return;
  let snaps = [];
  try {
    snaps = JSON.parse(state.session.snapshots_json());
  } catch {
    snaps = [];
  }
  el('snapshot-count').textContent = `${snaps.length} guardadas`;

  if (snaps.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'muted-meta';
    empty.textContent = 'Sin instantáneas. Usa «Guardar instantánea» o savevm.';
    box.replaceChildren(empty);
    return;
  }

  const rows = snaps.map(snap => {
    const row = document.createElement('div');
    row.className = 'snapshot-row';

    const label = document.createElement('span');
    label.className = 'mono';
    label.textContent = `${snap.name} (${snap.entries})`;

    const actions = document.createElement('div');
    actions.className = 'snapshot-actions';

    const loadBtn = document.createElement('button');
    loadBtn.type = 'button';
    loadBtn.className = 'btn-inline';
    loadBtn.textContent = 'Restaurar';
    loadBtn.onclick = () => {
      if (state.session.load_snapshot(snap.name)) {
        print(`Instantánea '${snap.name}' restaurada.`, 'notice');
        refresh('loadvm');
        feedback(`Estado '${snap.name}' restaurado.`);
      }
    };

    const delBtn = document.createElement('button');
    delBtn.type = 'button';
    delBtn.className = 'btn-inline';
    delBtn.textContent = 'Eliminar';
    delBtn.onclick = () => {
      state.session.delete_snapshot(snap.name);
      renderSnapshots();
    };

    actions.append(loadBtn, delBtn);
    row.append(label, actions);
    return row;
  });

  box.replaceChildren(...rows);
}

function renderProcessesAndServices() {
  if (!state.session) return;
  const svcTbody = el('services-tbody');
  const procTbody = el('processes-tbody');
  if (!svcTbody || !procTbody) return;

  let services = [];
  let processes = [];
  try {
    services = JSON.parse(state.session.services_json());
    processes = JSON.parse(state.session.ps_json());
  } catch {
    return;
  }

  svcTbody.replaceChildren(
    ...services.map(svc => {
      const tr = document.createElement('tr');
      const tdName = document.createElement('td');
      tdName.className = 'mono';
      tdName.textContent = svc.name;

      const tdDesc = document.createElement('td');
      tdDesc.textContent = svc.description;

      const tdPort = document.createElement('td');
      tdPort.className = 'tabular';
      tdPort.textContent = svc.port ? `:${svc.port}` : '—';

      const tdPid = document.createElement('td');
      tdPid.className = 'tabular';
      tdPid.textContent = svc.pid ?? '—';

      const tdState = document.createElement('td');
      tdState.className = svc.active ? 'state-active' : 'state-inactive';
      tdState.textContent = svc.active ? 'Activo' : 'Detenido';

      const tdAction = document.createElement('td');
      tdAction.className = 'align-right';
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'btn-inline';
      btn.textContent = svc.active ? 'Detener' : 'Iniciar';
      btn.onclick = () => {
        const msg = state.session.toggle_service(svc.name, svc.active ? 'stop' : 'start');
        feedback(msg);
        refresh('service');
      };
      tdAction.append(btn);

      tr.append(tdName, tdDesc, tdPort, tdPid, tdState, tdAction);
      return tr;
    })
  );

  procTbody.replaceChildren(
    ...processes.map(proc => {
      const tr = document.createElement('tr');

      const tdPid = document.createElement('td');
      tdPid.className = 'tabular';
      tdPid.textContent = proc.pid;

      const tdUser = document.createElement('td');
      tdUser.className = 'mono';
      tdUser.textContent = proc.user;

      const tdStat = document.createElement('td');
      tdStat.className = 'mono';
      tdStat.textContent = proc.stat;

      const tdCpu = document.createElement('td');
      tdCpu.className = 'tabular align-right';
      tdCpu.textContent = proc.cpu;

      const tdMem = document.createElement('td');
      tdMem.className = 'tabular align-right';
      tdMem.textContent = proc.memKb;

      const tdCmd = document.createElement('td');
      tdCmd.className = 'mono';
      tdCmd.textContent = proc.command;

      const tdSignal = document.createElement('td');
      tdSignal.className = 'align-right';
      if (!proc.protected) {
        const killBtn = document.createElement('button');
        killBtn.type = 'button';
        killBtn.className = 'btn-inline';
        killBtn.textContent = 'kill';
        killBtn.onclick = () => {
          state.session.execute(`kill ${proc.pid}`);
          feedback(`Proceso ${proc.pid} terminado.`);
          refresh('kill');
        };
        tdSignal.append(killBtn);
      } else {
        const span = document.createElement('span');
        span.className = 'muted-meta';
        span.textContent = 'Sistema';
        tdSignal.append(span);
      }

      tr.append(tdPid, tdUser, tdStat, tdCpu, tdMem, tdCmd, tdSignal);
      return tr;
    })
  );

  const labTbody = el('lab-nodes-tbody');
  if (labTbody) {
    const labNodes = [
      { ip: '10.0.2.20', host: 'dc-node01.ctf', os: 'WasmOS / Linux 6.12', ports: '22/ssh, 31337/rop-svc', level: 'DEF CON Quals' },
      { ip: '10.0.2.30', host: 'kern-box02.ctf', os: 'Linux 6.12 (LKM Lab)', ports: '22/ssh, 9001/diag-svc', level: 'Kernel Ring-0' },
      { ip: '10.0.2.40', host: 'heap-srv03.ctf', os: 'Ubuntu 24.04 glibc 2.40', ports: '22/ssh, 4444/heap-svc', level: 'Heap / Tcache' },
    ];
    labTbody.replaceChildren(
      ...labNodes.map(node => {
        const tr = document.createElement('tr');
        for (const [val, cls] of [
          [node.ip, 'tabular'],
          [node.host, 'mono'],
          [node.os, ''],
          [node.ports, 'mono'],
          [node.level, ''],
        ]) {
          const td = document.createElement('td');
          if (cls) td.className = cls;
          td.textContent = val;
          tr.append(td);
        }
        return tr;
      })
    );
  }
}

function renderDmesg() {
  if (!state.session) return;
  const lsmodEl = el('lsmod-output');
  if (lsmodEl) lsmodEl.textContent = state.session.execute('lsmod');
  el('ebpf-output').textContent = state.session.execute('ebpf stat');
  el('sysctl-output').textContent = state.session.execute('sysctl -a');
  el('dmesg-output').textContent = state.session.dmesg_text();
}

function renderChecksecBar(elf, aslrEnabled) {
  const bar = el('rev-checksec-bar');
  if (!bar) return;
  if (!elf) {
    bar.replaceChildren();
    return;
  }
  const cells = [
    { key: 'Arquitectura', val: `${elf.arch || 'x86-64'}${elf.isReal ? ' (ELF real)' : ''}`, safe: true },
    { key: 'PIE', val: elf.pie ? 'Enabled' : 'No PIE', safe: elf.pie },
    { key: 'Stack Canary', val: elf.canary ? 'Found' : 'No canary', safe: elf.canary },
    { key: 'NX', val: elf.nx ? 'Enabled' : 'Disabled (RWX)', safe: elf.nx },
    { key: 'RELRO', val: elf.relro || 'Partial', safe: elf.relro === 'Full' },
    { key: 'IBT / CET', val: elf.cet ? 'Enabled' : 'Disabled', safe: Boolean(elf.cet) },
    { key: 'Stripped', val: elf.stripped ? 'Yes' : 'No', safe: !elf.stripped },
    { key: 'ASLR (Kernel)', val: aslrEnabled ? 'ON (2)' : 'OFF (0)', safe: aslrEnabled },
  ];
  bar.replaceChildren(
    ...cells.map(c => {
      const box = document.createElement('div');
      box.className = 'checksec-cell';
      const k = document.createElement('span');
      k.className = 'checksec-key';
      k.textContent = c.key;
      const v = document.createElement('span');
      v.className = `checksec-val ${c.safe ? 'is-safe' : 'is-vuln'}`;
      v.textContent = c.val;
      box.append(k, v);
      return box;
    })
  );
}

function renderReversing() {
  if (!state.session) return;
  const select = el('rev-binary');
  if (!select) return;

  let elfs = [];
  try {
    elfs = JSON.parse(state.session.list_elf_binaries_json());
  } catch {
    elfs = [];
  }

  if (elfs.length === 0) {
    select.replaceChildren();
    renderChecksecBar(null, true);
    el('rev-analysis-pre').textContent = 'No hay binarios ELF disponibles en el VFS.';
    return;
  }

  if (!elfs.some(item => item.path === state.revBinary)) {
    state.revBinary = elfs[0].path;
  }

  select.replaceChildren(
    ...elfs.map(item => {
      const opt = document.createElement('option');
      opt.value = item.path;
      opt.textContent = item.isReal ? `${item.path} [real]` : item.path;
      opt.selected = item.path === state.revBinary;
      return opt;
    })
  );

  const sysVal = state.session.execute('sysctl kernel.randomize_va_space');
  const aslrEnabled = !sysVal.endsWith('= 0');
  const aslrBtn = el('rev-aslr-toggle');
  if (aslrBtn) aslrBtn.textContent = aslrEnabled ? 'ASLR: ON (2)' : 'ASLR: OFF (0)';

  const selectedElf = elfs.find(item => item.path === state.revBinary) ?? elfs[0];
  renderChecksecBar(selectedElf, aslrEnabled);

  const binPath = quoteArg(selectedElf.path);
  let analysisText = '';
  if (state.revMode === 'disass') analysisText = state.session.execute(`objdump -d ${binPath}`);
  else if (state.revMode === 'rop') analysisText = state.session.execute(`ropgadget ${binPath}`);
  else if (state.revMode === 'hdr') analysisText = state.session.execute(`readelf -h ${binPath}`);
  else if (state.revMode === 'phdr') analysisText = state.session.execute(`readelf -l ${binPath}`);
  else if (state.revMode === 'sec') analysisText = state.session.execute(`readelf -S ${binPath}`);
  else if (state.revMode === 'syms') analysisText = state.session.execute(`readelf -s ${binPath}`);
  else if (state.revMode === 'vmmap') analysisText = state.session.execute(`gdb ${binPath} vmmap`);
  else if (state.revMode === 'heap') analysisText = state.session.execute(`gdb ${binPath} heap`);
  else if (state.revMode === 'xxd') analysisText = state.session.execute(`xxd ${binPath}`);

  el('rev-analysis-pre').textContent = analysisText;
}

function refresh(action) {
  if (!state.session) return;
  const cwd = state.session.cwd();
  updatePromptLabel();
  el('cwd').textContent = cwd;
  el('counts').textContent = `${state.session.file_count()} archivos · ${state.session.dir_count()} directorios`;
  el('bytes').textContent = formatBytes(state.session.total_bytes());
  el('exit-code').textContent = `Salida ${state.session.last_exit_code()}`;
  el('last').textContent = action;
  el('tree').textContent = state.session.execute('tree -L 2 /');
  renderExplorer(cwd);
  renderSnapshots();
  if (state.activeTab === 'processes') renderProcessesAndServices();
  if (state.activeTab === 'dmesg') renderDmesg();
  if (state.activeTab === 'reversing') renderReversing();
}

function clearLog() {
  state.ttyLogs[currentLogBucket()] = [];
  log.replaceChildren();
  el('copy').disabled = true;
  el('last').textContent = 'clear';
  feedback('Consola limpia.');
}

function resetLine() {
  state.cursor = state.history.length;
  state.draft = '';
  input.value = '';
  hideCompletions();
}

function printBootBanner(bucket) {
  const bootLines = state.session.dmesg_text().split('\n').slice(0, 4).join('\n');
  printTo(bucket, bootLines, 'notice');
  const motd = state.session.preview_file('/etc/motd');
  if (motd) printTo(bucket, motd, 'notice');
}

function startSession() {
  const previous = state.session;
  state.session = new state.Session();
  previous?.free?.();
  state.paused = false;
  state.snapshotSeq = 1;
  state.revBinary = '/opt/ctf/vuln_stack';
  state.ttyLogs = { tty1: [], tty2: [], monitor: [] };
  el('vm-power-label').textContent = 'Encendida';
  el('vm-pause').textContent = 'Pausar VM';
  if (el('cyclic-output')) el('cyclic-output').textContent = 'Genera un patrón De Bruijn o busca el offset de un crash (ej. aaad -> 12).';
  if (el('pwn-output')) {
    el('pwn-output').className = 'dmesg-pre rev-compact';
    el('pwn-output').textContent = 'Listo para ejecutar payload contra el binario seleccionado.';
  }
  input.disabled = false;
  resetLine();
  el('preview-box').hidden = true;
  el('editor-panel').hidden = true;
  printBootBanner('tty1');
  printTo('tty2', 'WasmOS TTY2 lista. Comparte el disco virtual, procesos y servicios con TTY1.', 'notice');
  printTo('monitor', "QEMU-WASM Monitor activo. Escribe 'help' para inspeccionar hardware o gestionar instantáneas (savevm/loadvm).", 'notice');
  renderActiveLog();
  refresh(previous ? 'reboot' : 'inicio');
}

function resetSession() {
  startSession();
  feedback('Máquina virtual reiniciada.');
  if (state.activeTab === 'tty1' || state.activeTab === 'tty2' || state.activeTab === 'monitor') {
    input.focus();
  }
}

function switchTab(tabName) {
  state.activeTab = tabName;
  for (const btn of document.querySelectorAll('.tab-btn')) {
    const active = btn.dataset.tab === tabName;
    btn.classList.toggle('is-active', active);
    btn.setAttribute('aria-selected', String(active));
  }
  const isConsole = tabName === 'tty1' || tabName === 'tty2' || tabName === 'monitor';
  el('view-console').hidden = !isConsole;
  el('view-processes').hidden = tabName !== 'processes';
  el('view-dmesg').hidden = tabName !== 'dmesg';
  el('view-reversing').hidden = tabName !== 'reversing';

  if (isConsole) {
    renderActiveLog();
    updatePromptLabel();
    if (!state.paused) input.focus();
  } else if (tabName === 'processes') {
    renderProcessesAndServices();
  } else if (tabName === 'dmesg') {
    renderDmesg();
  } else if (tabName === 'reversing') {
    renderReversing();
  }
}

for (const btn of document.querySelectorAll('.tab-btn')) {
  btn.onclick = () => switchTab(btn.dataset.tab);
}

el('vm-pause').onclick = () => {
  if (!state.session) return;
  state.paused = !state.paused;
  input.disabled = state.paused;
  el('vm-pause').textContent = state.paused ? 'Reanudar VM' : 'Pausar VM';
  el('vm-power-label').textContent = state.paused ? 'Pausada' : 'Encendida';
  feedback(state.paused ? 'Máquina virtual pausada.' : 'Máquina virtual reanudada.');
  if (!state.paused) input.focus();
};

el('vm-snapshot').onclick = () => {
  if (!state.session) return;
  const name = `snap-${state.snapshotSeq}`;
  state.snapshotSeq += 1;
  state.session.save_snapshot(name);
  renderSnapshots();
  if (state.activeTab === 'dmesg') renderDmesg();
  feedback(`Instantánea '${name}' guardada.`);
};

el('refresh-ps').onclick = renderProcessesAndServices;
el('refresh-dmesg').onclick = renderDmesg;

const scanLabBtn = el('scan-lab');
if (scanLabBtn) {
  scanLabBtn.onclick = () => {
    if (!state.session) return;
    const outBox = el('lab-nmap-output');
    if (outBox) {
      outBox.textContent = state.session.execute('nmap 10.0.2.0/24');
      outBox.hidden = false;
    }
  };
}

el('rev-binary').onchange = event => {
  state.revBinary = event.target.value;
  renderReversing();
};

const revUploadBtn = el('rev-upload-btn');
const revUploadInput = el('rev-upload-input');
if (revUploadBtn && revUploadInput) {
  revUploadBtn.onclick = () => revUploadInput.click();
  revUploadInput.onchange = async event => {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file || !state.session) return;
    const res = await uploadFileIntoVfs(file, '/tmp');
    if (res.ok && res.isElf) {
      state.revBinary = res.path;
      feedback(`Binario ELF cargado en ${res.path}.`);
      refresh('upload');
    } else if (res.ok) {
      feedback(`Archivo cargado en ${res.path} (no contiene cabecera ELF).`);
      refresh('upload');
    } else {
      feedback('Error al cargar el archivo en /tmp.');
    }
  };
}

el('rev-refresh').onclick = renderReversing;

el('rev-aslr-toggle').onclick = () => {
  if (!state.session) return;
  const cur = state.session.execute('sysctl kernel.randomize_va_space');
  const nextVal = cur.endsWith('= 0') ? '2' : '0';
  state.session.execute(`sysctl kernel.randomize_va_space=${nextVal}`);
  renderReversing();
  feedback(`ASLR del kernel ajustado a ${nextVal === '2' ? 'ON (2)' : 'OFF (0)'}.`);
};

for (const btn of document.querySelectorAll('.rev-mode-btn')) {
  btn.onclick = () => {
    state.revMode = btn.dataset.revMode;
    for (const other of document.querySelectorAll('.rev-mode-btn')) {
      other.classList.toggle('is-active', other === btn);
    }
    renderReversing();
  };
}

el('cyclic-gen').onclick = () => {
  if (!state.session) return;
  const n = Number(el('cyclic-len').value) || 80;
  const out = state.session.execute(`cyclic ${n}`);
  el('cyclic-output').textContent = out;
};

function runCyclicFind() {
  if (!state.session) return;
  const needle = el('cyclic-needle').value.trim();
  if (!needle) return;
  const out = state.session.execute(`cyclic -l ${quoteArg(needle)}`);
  el('cyclic-output').textContent = out;
}

el('cyclic-find').onclick = runCyclicFind;
el('cyclic-needle').onkeydown = event => {
  if (event.key === 'Enter') {
    event.preventDefault();
    runCyclicFind();
  }
};

el('pwn-preset').onclick = () => {
  const presets = {
    '/opt/ctf/vuln_stack': 'A*72+0x00401196',
    '/opt/ctf/rop_gate': 'A*40+0x40123b+0x402040+0x401090',
    '/opt/ctf/fmt_vault': '%72c%11$n',
    '/opt/ctf/heap_notes': 'tcache_uaf',
    '/opt/kernel/kvuln.ko': 'ioctl=0x1337',
  };
  const bin = state.revBinary || '/opt/ctf/vuln_stack';
  const preset = presets[bin] ?? 'A*72+0x00401196';
  el('pwn-payload').value = preset;
  feedback(`Entrada sugerida cargada para ${bin}.`);
};

function runPwnExploit() {
  if (!state.session) return;
  const binPath = quoteArg(state.revBinary || '/opt/ctf/vuln_stack');
  const payload = el('pwn-payload').value.trim();
  if (!payload) return;
  const out = state.session.execute(`pwn ${binPath} ${payload}`);
  const failed = state.session.failed();
  const regs = state.session.execute(`gdb ${binPath} regs`);
  const box = el('pwn-output');
  box.className = `dmesg-pre rev-compact ${failed ? 'is-error' : out.includes('FLAG{') ? 'is-win' : ''}`;
  box.textContent = `${out}\n\n${regs}`;
  el('exit-code').textContent = `Salida ${state.session.last_exit_code()}`;
}

el('pwn-run').onclick = runPwnExploit;
el('pwn-payload').onkeydown = event => {
  if (event.key === 'Enter') {
    event.preventDefault();
    runPwnExploit();
  }
};

function renderCommands(filter = '') {
  const q = filter.trim().toLowerCase();
  const items = state.catalog.filter(
    item => !q || item.name.toLowerCase().includes(q) || item.description.toLowerCase().includes(q)
  );
  const buttons = items.map(item => {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'cmd-btn';
    button.textContent = item.name;
    button.title = `${item.usage} — ${item.description}`;
    button.onclick = () => {
      if (state.activeTab !== 'tty1' && state.activeTab !== 'tty2') switchTab('tty1');
      const needsArg = item.usage.includes(' ');
      input.value = item.name + (needsArg ? ' ' : '');
      input.focus();
    };
    return button;
  });
  el('commands').replaceChildren(...buttons);
}

function prepareCommands() {
  try {
    state.catalog = JSON.parse(state.session.command_catalog_json());
  } catch {
    state.catalog = [];
  }
  renderCommands();
}

el('cmd-filter').oninput = event => {
  renderCommands(event.target.value);
};

function runCommandLine(rawCommand) {
  const command = rawCommand.trim();
  if (!command || !state.session || state.paused) return;

  state.history.push(command);
  if (state.history.length > 200) state.history.shift();
  if (el('remember').checked) preference('history', state.history);
  resetLine();
  feedback('');

  if (command === 'clear') return clearLog();
  if (command === 'reset') return resetSession();

  try {
    print(`${el('prompt').textContent} ${command}`, 'command');

    if (state.activeTab === 'monitor') {
      const out = state.session.execute_monitor(command);
      const failed = state.session.failed();
      if (out) print(failed ? `Error: ${out}` : out, failed ? 'error' : 'output');
      if (state.session.take_pending_reboot()) {
        resetSession();
        return;
      }
      refresh('qemu');
      return;
    }

    const output = state.session.execute(command);
    const failed = state.session.failed();
    const code = state.session.last_exit_code();
    if (output) {
      print(failed ? `Error [${code}]: ${output}` : output, failed ? 'error' : 'output');
    } else if (failed) {
      print(`Error [${code}]`, 'error');
    }

    if (command === 'help') {
      print('Atajos: Tab (autocompletar), Ctrl+L (limpiar), Ctrl+U (borrar línea), ↑/↓ (historial) | Usa nano <archivo> para editar', 'notice');
    }

    const editorTarget = state.session.take_pending_editor?.();
    if (editorTarget) {
      openEditor(editorTarget);
    }

    if (state.session.take_pending_reboot?.()) {
      startSession();
      feedback('Máquina virtual reiniciada.');
      return;
    }

    refresh(command.split(/\s+/)[0]);
  } catch (error) {
    print('Error interno al ejecutar el comando. Reinicia la VM para continuar.', 'error');
    console.error(error);
  }
}

el('clear').onclick = () => {
  clearLog();
  input.focus();
};

el('reset').onclick = resetSession;

el('copy').onclick = async () => {
  try {
    const visibleLines = Array.from(log.children)
      .filter(line => !line.classList.contains('filtered-out'))
      .map(line => line.textContent)
      .join('\n');
    await navigator.clipboard.writeText(visibleLines);
    feedback('Salida copiada al portapapeles.');
  } catch {
    feedback('No se pudo copiar automáticamente.');
  }
};

el('export-fs').onclick = () => {
  if (!state.session) return;
  const json = state.session.export_snapshot_json();
  const blob = new Blob([json], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'wasm-vm-fs.json';
  a.click();
  URL.revokeObjectURL(url);
  feedback('Sistema de archivos exportado en JSON.');
};

el('import-fs').onclick = () => el('import-file').click();
el('import-file').onchange = async event => {
  const file = event.target.files?.[0];
  event.target.value = '';
  if (!file || !state.session) return;
  try {
    const text = await file.text();
    state.session.import_snapshot_json(text);
    print(`Sistema de archivos importado desde ${file.name}.`, 'notice');
    refresh('import');
    feedback('Sistema de archivos importado.');
  } catch {
    feedback('Archivo JSON inválido.');
  }
};

log.addEventListener('click', () => {
  if (!window.getSelection()?.toString() && !state.paused) {
    input.focus();
  }
});

input.form.onsubmit = event => {
  event.preventDefault();
  runCommandLine(input.value);
};

input.oninput = () => hideCompletions();

input.onkeydown = event => {
  if (event.isComposing) return;
  const key = event.key.toLowerCase();

  if (event.ctrlKey && key === 'l') {
    event.preventDefault();
    clearLog();
  } else if (event.ctrlKey && key === 'u') {
    event.preventDefault();
    resetLine();
  } else if (
    event.ctrlKey &&
    key === 'c' &&
    input.selectionStart === input.selectionEnd &&
    !window.getSelection()?.toString()
  ) {
    event.preventDefault();
    print(`${el('prompt').textContent} ${input.value} ^C`, 'notice');
    resetLine();
  } else if (key === 'tab' && !event.shiftKey && state.session && state.activeTab !== 'monitor') {
    event.preventDefault();
    const beforeCursor = input.value.slice(0, input.selectionStart);
    const rawMatches = state.session.complete(beforeCursor);
    const matches = rawMatches ? rawMatches.split('\n').filter(Boolean) : [];
    if (matches.length === 1) {
      const replacement = matches[0];
      const match = beforeCursor.match(/(\S*)$/);
      const tokenStart = match ? beforeCursor.length - match[1].length : beforeCursor.length;
      const suffix = replacement.endsWith('/') ? '' : ' ';
      const after = input.value.slice(input.selectionEnd);
      input.value = `${beforeCursor.slice(0, tokenStart)}${replacement}${suffix}${after}`;
      const nextPos = tokenStart + replacement.length + suffix.length;
      input.setSelectionRange(nextPos, nextPos);
      hideCompletions();
    } else if (matches.length > 1) {
      showCompletions(matches);
    }
  } else if (key === 'arrowup' || key === 'arrowdown') {
    event.preventDefault();
    if (state.cursor === state.history.length) state.draft = input.value;
    state.cursor = Math.max(
      0,
      Math.min(state.history.length, state.cursor + (key === 'arrowup' ? -1 : 1))
    );
    input.value = state.history[state.cursor] ?? state.draft;
    input.setSelectionRange(input.value.length, input.value.length);
  }
};

async function loadEngine() {
  try {
    const res = await fetch('../pkg/terminal.js', { method: 'HEAD' });
    if (res.ok) {
      const wasmMod = await import('../pkg/terminal.js');
      await wasmMod.default();
      state.engineLabel = 'WASM activo';
      return wasmMod;
    }
  } catch {
    // Fall back to local JS mirror when pkg/ has not been built with wasm-pack
  }
  const jsMod = await import('./terminal.js');
  await jsMod.default();
  state.engineLabel = 'Motor local JS/WASM';
  return jsMod;
}

try {
  const { Session } = await loadEngine();
  state.Session = Session;
  el('runtime-mode').textContent = state.engineLabel;
  startSession();
  prepareCommands();
  for (const id of ['clear', 'reset', 'export-fs', 'import-fs', 'vm-pause', 'vm-snapshot', 'new-file-btn', 'upload-file-btn']) {
    if (el(id)) el(id).disabled = false;
  }
  if (document.activeElement === document.body) {
    input.focus({ preventScroll: true });
  }
} catch (error) {
  el('runtime-mode').textContent = 'Error de carga';
  print('Error: No se pudo iniciar el motor de máquina virtual.', 'error');
  console.error(error);
}

window.addEventListener('pagehide', event => {
  if (!event.persisted) {
    state.session?.free?.();
    state.session = null;
  }
});
