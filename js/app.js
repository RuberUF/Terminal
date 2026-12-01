const el = id => document.getElementById(id);
const input = el('comando');
const log = el('historial');

const state = {
  Session: null,
  session: null,
  history: [],
  cursor: 0,
  draft: '',
  names: [],
  catalog: [],
  engineLabel: 'JS',
};

const uiCommands = ['clear', 'reset'];

function preference(key, value) {
  const name = `terminal-l0l:${key}`;
  try {
    if (value === undefined) return JSON.parse(localStorage.getItem(name));
    if (value === null) localStorage.removeItem(name);
    else localStorage.setItem(name, JSON.stringify(value));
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

function print(text, kind) {
  const follow = log.scrollHeight - log.clientHeight - log.scrollTop < 40;
  const line = document.createElement('div');
  line.className = `line ${kind}`;
  line.textContent = text;
  log.append(line);
  applyLogFilter();
  if (follow) log.scrollTop = log.scrollHeight;
  el('copy').disabled = false;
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
    btn.title = `${entry.mode} · ${entry.path}`;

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
  const content = state.session.preview_file(path);
  el('preview-title').textContent = path;
  el('preview-content').textContent = content || '(archivo vacío)';
  el('preview-box').hidden = false;
}

el('preview-close').onclick = () => {
  el('preview-box').hidden = true;
};

el('up-dir').onclick = () => {
  runCommandLine('cd ..');
  input.focus();
};

function refresh(action) {
  const cwd = state.session.cwd();
  const user = state.session.execute('whoami') || 'guest';
  el('prompt').textContent = `${user}@terminal:${cwd} $`;
  el('cwd').textContent = cwd;
  el('counts').textContent = `${state.session.file_count()} archivos · ${state.session.dir_count()} directorios`;
  el('bytes').textContent = formatBytes(state.session.total_bytes());
  el('exit-code').textContent = `Salida ${state.session.last_exit_code()}`;
  el('last').textContent = action;
  el('tree').textContent = state.session.execute('tree /');
  renderExplorer(cwd);
}

function clearLog() {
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

function startSession() {
  const previous = state.session;
  state.session = new state.Session();
  previous?.free?.();
  resetLine();
  el('preview-box').hidden = true;
  log.replaceChildren();
  const motd = state.session.preview_file('/etc/motd');
  if (motd) print(motd, 'notice');
  refresh(previous ? 'reset' : 'inicio');
}

function resetSession() {
  startSession();
  feedback('Sesión reiniciada.');
  input.focus();
}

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
    button.title = `${item.usage} — ${item.description} (clic para insertar)`;
    button.onclick = () => {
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
  state.names = state.catalog.map(c => c.name).concat(uiCommands);
  renderCommands();
}

el('cmd-filter').oninput = event => {
  renderCommands(event.target.value);
};

function runCommandLine(rawCommand) {
  const command = rawCommand.trim();
  if (!command || !state.session) return;

  state.history.push(command);
  if (state.history.length > 200) state.history.shift();
  if (el('remember').checked) preference('history', state.history);
  resetLine();
  feedback('');

  if (command === 'clear') return clearLog();
  if (command === 'reset') return resetSession();

  try {
    print(`${el('prompt').textContent} ${command}`, 'command');
    const output = state.session.execute(command);
    const failed = state.session.failed();
    const code = state.session.last_exit_code();
    if (output) {
      print(failed ? `Error [${code}]: ${output}` : output, failed ? 'error' : 'output');
    } else if (failed) {
      print(`Error [${code}]`, 'error');
    }
    if (command === 'help') {
      print('Comandos de interfaz: clear · reset | Atajos: Tab (autocompletar), Ctrl+L (limpiar), ↑/↓ (historial)', 'notice');
    }
    refresh(command.split(/\s+/)[0]);
  } catch (error) {
    print('Error interno al ejecutar el comando. Reinicia la sesión para continuar.', 'error');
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
  a.download = 'terminal-l0l-fs.json';
  a.click();
  URL.revokeObjectURL(url);
  feedback('Sistema de archivos exportado en JSON.');
};

log.addEventListener('click', () => {
  if (!window.getSelection()?.toString()) {
    input.focus();
  }
});

input.form.onsubmit = event => {
  event.preventDefault();
  runCommandLine(input.value);
};

input.oninput = () => {
  hideCompletions();
};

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
  } else if (key === 'tab' && !event.shiftKey && state.session) {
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
  input.disabled = false;
  el('clear').disabled = false;
  el('reset').disabled = false;
  el('export-fs').disabled = false;
  if (document.activeElement === document.body) {
    input.focus({ preventScroll: true });
  }
} catch (error) {
  el('runtime-mode').textContent = 'Error de carga';
  print('Error: No se pudo iniciar el motor de terminal.', 'error');
  console.error(error);
}

window.addEventListener('pagehide', event => {
  if (!event.persisted) {
    state.session?.free?.();
    state.session = null;
  }
});
