const el = id => document.getElementById(id);
const input = el('comando');
const log = el('historial');
const state = { Session: null, session: null, history: [], cursor: 0, draft: '', names: [] };
const uiCommands = ['clear', 'reset'];

// Storage is optional, including when private browsing denies access.
function preference(key, value) {
  const name = `terminal-l0l:${key}`;
  try {
    if (value === undefined) return JSON.parse(localStorage.getItem(name));
    if (value === null) localStorage.removeItem(name);
    else localStorage.setItem(name, JSON.stringify(value));
  } catch { return null; }
}

function feedback(text) { el('feedback').textContent = text; }
function setTheme(theme) {
  document.documentElement.dataset.theme = theme;
  el('theme').setAttribute('aria-pressed', String(theme === 'light'));
}
setTheme(preference('theme') === 'light' ? 'light' : 'dark');
el('theme').onclick = () => {
  const theme = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
  setTheme(theme);
  preference('theme', theme);
  feedback(theme === 'light' ? 'Tema claro.' : 'Tema oscuro.');
};
el('remember').checked = preference('remember') === true;
if (el('remember').checked) {
  const saved = preference('history');
  if (Array.isArray(saved)) state.history = saved.filter(item => typeof item === 'string').slice(-100);
}
el('remember').onchange = () => {
  const remember = el('remember').checked;
  preference('remember', remember);
  preference('history', remember ? state.history : null);
};

function print(text, kind) {
  const follow = log.scrollHeight - log.clientHeight - log.scrollTop < 32;
  const line = document.createElement('div');
  line.className = `line ${kind}`;
  line.textContent = text;
  log.append(line);
  if (follow) log.scrollTop = log.scrollHeight;
  el('copy').disabled = false;
}
function refresh(action) {
  const cwd = state.session.cwd();
  el('prompt').textContent = `${cwd} $`;
  el('cwd').textContent = cwd;
  el('count').textContent = state.session.entry_count();
  el('last').textContent = action;
  el('tree').textContent = state.session.execute('tree /');
}
function clearLog() {
  log.replaceChildren();
  el('copy').disabled = true;
  el('last').textContent = 'clear';
  feedback('Consola limpia.');
}
function resetLine() {
  state.cursor = state.history.length;
  state.draft = input.value = '';
}
function startSession() {
  const previous = state.session;
  state.session = new state.Session();
  previous?.free();
  resetLine();
  log.replaceChildren();
  print('Sesión local iniciada.', 'notice');
  refresh(previous ? 'reset' : 'Inicio');
}
function reset() {
  if (window.confirm('¿Reiniciar la sesión? Se perderán los cambios en los archivos virtuales.')) {
    startSession();
    feedback('Entorno reiniciado.');
  }
  input.focus();
}
el('clear').onclick = () => { clearLog(); input.focus(); };
el('reset').onclick = reset;
el('copy').onclick = async () => {
  try {
    await navigator.clipboard.writeText(Array.from(log.children, line => line.textContent).join('\n'));
    feedback('Salida copiada.');
  } catch { feedback('No se pudo copiar. Selecciona la salida y cópiala manualmente.'); }
};

function prepareCommands() {
  const usages = state.session.execute('help').split('\n').slice(1).concat(uiCommands);
  state.names = usages.map(usage => usage.split(' ')[0]);
  const buttons = usages.map((usage, i) => {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = state.names[i];
    button.title = `Insertar: ${usage}`;
    button.onclick = () => {
      input.value = state.names[i] + (usage.includes(' ') ? ' ' : '');
      input.focus();
    };
    return button;
  });
  el('commands').replaceChildren(...buttons);
}
input.form.onsubmit = event => {
  event.preventDefault();
  const command = input.value.trim();
  if (!command || !state.session) return;
  state.history.push(command);
  if (state.history.length > 100) state.history.shift();
  if (el('remember').checked) preference('history', state.history);
  resetLine();
  feedback('');
  if (command === 'clear') return clearLog();
  if (command === 'reset') return reset();
  try {
    print(`${el('prompt').textContent} ${command}`, 'command');
    const output = state.session.execute(command);
    const failed = state.session.failed();
    if (output) print((failed ? 'Error: ' : '') + output, failed ? 'error' : 'output');
    if (command === 'help') print('Interfaz local:\nclear · limpiar consola\nreset · reiniciar archivos', 'notice');
    refresh(command.split(/\s+/)[0]);
  } catch (error) {
    print('No se pudo ejecutar el comando. Reinicia el entorno para continuar.', 'error');
    console.error(error);
  }
};
input.onkeydown = event => {
  if (event.isComposing) return;
  const key = event.key.toLowerCase();
  if (event.ctrlKey && key === 'l') {
    event.preventDefault(); clearLog();
  } else if (event.ctrlKey && key === 'c' && input.selectionStart === input.selectionEnd && !window.getSelection()?.toString()) {
    event.preventDefault();
    print(`${el('prompt').textContent} ${input.value} ^C`, 'notice');
    resetLine();
  } else if (key === 'tab' && !event.shiftKey && /^\S+$/.test(input.value)) {
    const matches = state.names.filter(name => name.startsWith(input.value));
    if (matches.length === 1) {
      event.preventDefault(); input.value = `${matches[0]} `;
    } else if (matches.length > 1) feedback(matches.join(' · '));
  } else if (key === 'arrowup' || key === 'arrowdown') {
    event.preventDefault();
    if (state.cursor === state.history.length) state.draft = input.value;
    state.cursor = Math.max(0, Math.min(state.history.length, state.cursor + (key === 'arrowup' ? -1 : 1)));
    input.value = state.history[state.cursor] ?? state.draft;
    input.setSelectionRange(input.value.length, input.value.length);
  }
};

el('retry').onclick = () => location.reload();
try {
  const { default: init, Session } = await import('../pkg/terminal.js');
  await init();
  state.Session = Session;
  startSession();
  prepareCommands();
  el('status').textContent = 'WASM listo';
  input.disabled = el('clear').disabled = el('reset').disabled = false;
  if (document.activeElement === document.body) input.focus({ preventScroll: true });
} catch (error) {
  el('status').textContent = 'WASM no disponible';
  el('retry').hidden = false;
  print('No se pudo iniciar WebAssembly. Comprueba que la página se sirve por HTTP y vuelve a intentarlo.', 'error');
  console.error(error);
}
window.addEventListener('pagehide', event => {
  if (!event.persisted) { state.session?.free(); state.session = null; }
});
