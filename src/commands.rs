use crate::parser::{parse_pipeline, split_chain, Pipeline, RawChainItem, Separator, SimpleCommand};
use crate::vfs::{file_name, glob_match, parent_of, NodeKind, Vfs};
use std::collections::{BTreeMap, BTreeSet};

pub const COMMAND_LIST: &[(&str, &str, &str)] = &[
    ("help", "help", "Muestra la lista de comandos disponibles"),
    ("man", "man <comando>", "Muestra el manual detallado de un comando"),
    ("pwd", "pwd", "Imprime la ruta del directorio actual"),
    ("cd", "cd [directorio]", "Cambia el directorio actual (soporta ~ y -)"),
    ("ls", "ls [-a] [-l] [ruta...]", "Lista el contenido de un directorio"),
    ("tree", "tree [-L nivel] [ruta]", "Muestra la jerarquía de archivos en árbol"),
    ("find", "find [ruta] [-name patron] [-type f|d]", "Busca archivos y directorios"),
    ("stat", "stat <ruta>", "Muestra metadatos, propietario y permisos"),
    ("du", "du [ruta...]", "Calcula el tamaño en bytes de archivos o directorios"),
    ("df", "df [-h]", "Muestra el uso de los sistemas de archivos virtuales"),
    ("mkdir", "mkdir [-p] <dir...>", "Crea uno o varios directorios"),
    ("rmdir", "rmdir <dir...>", "Elimina directorios vacíos"),
    ("touch", "touch <archivo...>", "Crea archivos vacíos o actualiza su marca"),
    ("cat", "cat [-n] [archivo...]", "Muestra contenido de archivos o entrada estándar"),
    ("nano", "nano <archivo>", "Abre el editor integrado para editar un archivo"),
    ("cp", "cp [-r] <origen> <destino>", "Copia archivos o directorios"),
    ("mv", "mv <origen> <destino>", "Mueve o renombra archivos o directorios"),
    ("rm", "rm [-r] [-f] <ruta...>", "Elimina archivos o directorios"),
    ("chmod", "chmod <modo> <ruta>", "Modifica los permisos octales (ej. 755, 644)"),
    ("echo", "echo [-n] [texto...]", "Imprime texto en pantalla o hacia redirección"),
    ("tee", "tee [-a] <archivo>", "Escribe la entrada a un archivo y también a la salida"),
    ("grep", "grep [-i] [-n] [-v] <patron> [archivo]", "Filtra líneas que coinciden con un patrón"),
    ("head", "head [-n N] [archivo]", "Muestra las primeras N líneas"),
    ("tail", "tail [-n N] [archivo]", "Muestra las últimas N líneas"),
    ("wc", "wc [-l] [-w] [-c] [archivo]", "Cuenta líneas, palabras y bytes"),
    ("sort", "sort [-r] [-u] [archivo]", "Ordena líneas alfabéticamente"),
    ("uniq", "uniq [archivo]", "Elimina líneas duplicadas consecutivas"),
    ("nl", "nl [archivo]", "Numera líneas de la entrada o archivo"),
    ("cut", "cut -d <sep> -f <N> [archivo]", "Extrae columnas delimitadas de texto"),
    ("tr", "tr <origen> <destino>", "Sustituye caracteres de la entrada estándar"),
    ("base64", "base64 [-d] [archivo]", "Codifica o decodifica en Base64"),
    ("cksum", "cksum [archivo]", "Calcula suma de verificación CRC/FNV del contenido"),
    ("sh", "sh <script.sh>", "Ejecuta un script de shell guardado en el VFS"),
    ("ps", "ps [aux]", "Lista los procesos en ejecución dentro de la VM"),
    ("kill", "kill [-9] <pid>", "Envía señal de terminación a un proceso"),
    ("service", "service <nombre> <start|stop|restart|status>", "Controla demonios del sistema"),
    ("systemctl", "systemctl <status|start|stop|restart> [unidad]", "Administra unidades systemd virtuales"),
    ("dmesg", "dmesg", "Muestra el búfer de mensajes del kernel"),
    ("free", "free [-h]", "Muestra la memoria RAM virtual usada y disponible"),
    ("ss", "ss", "Muestra puertos TCP escuchando en la VM"),
    ("ping", "ping [-c N] <host>", "Envía paquetes ICMP simulados a un host"),
    ("curl", "curl [-I] <url>", "Realiza peticiones HTTP contra servicios de la VM"),
    ("pkg", "pkg <list|install|remove> [paquete]", "Gestor de paquetes virtuales de WasmOS"),
    ("id", "id", "Muestra UID, GID y grupos del usuario activo"),
    ("su", "su [usuario]", "Cambia entre usuario guest y root"),
    ("sudo", "sudo <comando>", "Ejecuta un comando con privilegios root"),
    ("env", "env", "Muestra todas las variables de entorno"),
    ("export", "export CLAVE=VALOR", "Define o actualiza una variable de entorno"),
    ("unset", "unset CLAVE", "Elimina una variable de entorno"),
    ("alias", "alias [nombre=comando]", "Lista o define alias de comandos"),
    ("unalias", "unalias <nombre>", "Elimina un alias definido"),
    ("history", "history", "Muestra el historial de comandos de la sesión"),
    ("which", "which <comando>", "Indica la resolución de un comando o alias"),
    ("whoami", "whoami", "Muestra el usuario actual de la sesión"),
    ("hostname", "hostname", "Muestra el nombre del host virtual"),
    ("uname", "uname [-a]", "Muestra información del kernel y arquitectura"),
    ("date", "date", "Muestra el tiempo lógico y reloj del kernel"),
    ("reboot", "reboot", "Reinicia la máquina virtual y registra el arranque"),
];

#[derive(Debug, Clone)]
pub struct Process {
    pub pid: u32,
    pub user: String,
    pub stat: String,
    pub cpu: String,
    pub mem_kb: usize,
    pub command: String,
    pub protected: bool,
}

#[derive(Debug, Clone)]
pub struct Service {
    pub name: String,
    pub description: String,
    pub active: bool,
    pub port: Option<u16>,
    pub pid: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub name: String,
    pub cwd: String,
    pub vfs: Vfs,
    pub env: BTreeMap<String, String>,
    pub aliases: BTreeMap<String, String>,
    pub services: Vec<Service>,
    pub processes: Vec<Process>,
    pub next_pid: u32,
}

pub struct ShellState {
    pub cwd: String,
    pub old_pwd: String,
    pub vfs: Vfs,
    pub env: BTreeMap<String, String>,
    pub aliases: BTreeMap<String, String>,
    pub history: Vec<String>,
    pub last_exit_code: i32,
    pub processes: Vec<Process>,
    pub services: Vec<Service>,
    pub dmesg: Vec<String>,
    pub packages: BTreeSet<String>,
    pub snapshots: BTreeMap<String, Snapshot>,
    pub next_pid: u32,
    pub pending_editor_path: Option<String>,
    pub pending_reboot: bool,
    pub total_ram_kb: usize,
}

impl ShellState {
    pub fn new() -> Self {
        let mut env = BTreeMap::new();
        env.insert("USER".into(), "guest".into());
        env.insert("HOME".into(), "/home/guest".into());
        env.insert("PWD".into(), "/".into());
        env.insert("OLDPWD".into(), "/".into());
        env.insert("PATH".into(), "/usr/local/bin:/usr/bin:/bin".into());
        env.insert("SHELL".into(), "/bin/wasm-sh".into());
        env.insert("TERM".into(), "xterm-256color".into());
        env.insert("LANG".into(), "es_ES.UTF-8".into());
        env.insert("HOSTNAME".into(), "wasm-vm".into());

        let processes = vec![
            Process {
                pid: 1,
                user: "root".into(),
                stat: "Ss".into(),
                cpu: "0.1".into(),
                mem_kb: 4120,
                command: "/sbin/systemd --init".into(),
                protected: true,
            },
            Process {
                pid: 42,
                user: "root".into(),
                stat: "S<".into(),
                cpu: "0.0".into(),
                mem_kb: 1840,
                command: "/lib/systemd/systemd-udevd".into(),
                protected: true,
            },
            Process {
                pid: 108,
                user: "root".into(),
                stat: "Ss".into(),
                cpu: "0.2".into(),
                mem_kb: 3250,
                command: "sshd: /usr/sbin/sshd -D".into(),
                protected: false,
            },
            Process {
                pid: 214,
                user: "guest".into(),
                stat: "R+".into(),
                cpu: "0.4".into(),
                mem_kb: 2680,
                command: "/bin/wasm-sh --login".into(),
                protected: true,
            },
        ];

        let services = vec![
            Service {
                name: "sshd".into(),
                description: "OpenSSH Daemon".into(),
                active: true,
                port: Some(22),
                pid: Some(108),
            },
            Service {
                name: "nginx".into(),
                description: "HTTP Web Server".into(),
                active: false,
                port: Some(80),
                pid: None,
            },
            Service {
                name: "postgresql".into(),
                description: "PostgreSQL Database".into(),
                active: false,
                port: Some(5432),
                pid: None,
            },
            Service {
                name: "dockerd".into(),
                description: "Container Engine".into(),
                active: false,
                port: None,
                pid: None,
            },
            Service {
                name: "cron".into(),
                description: "Periodic Scheduler".into(),
                active: true,
                port: None,
                pid: Some(140),
            },
        ];

        let dmesg = Self::initial_boot_log();
        let packages = ["coreutils", "wasm-sh", "openssh", "nano", "curl"]
            .into_iter()
            .map(String::from)
            .collect();

        Self {
            cwd: "/".into(),
            old_pwd: "/".into(),
            vfs: Vfs::new(),
            env,
            aliases: BTreeMap::new(),
            history: Vec::new(),
            last_exit_code: 0,
            processes,
            services,
            dmesg,
            packages,
            snapshots: BTreeMap::new(),
            next_pid: 300,
            pending_editor_path: None,
            pending_reboot: false,
            total_ram_kb: 262_144,
        }
    }

    pub fn initial_boot_log() -> Vec<String> {
        vec![
            "[    0.000000] Linux version 6.8.0-wasm32 (rustc@wasm-vm) (wasm-bindgen 0.2)".into(),
            "[    0.004120] QEMU: Virtual Machine Q35-WASM (1 vCPU, 256MB RAM)".into(),
            "[    0.011890] Memory: 249856K/262144K available (virtual heap)".into(),
            "[    0.025400] VFS: Mounted root (tmpfs-wasm) read-write on /".into(),
            "[    0.041010] net: eth0 virtual loopback 10.0.2.15/24 up".into(),
            "[    0.058320] systemd[1]: Started OpenSSH Daemon (port 22) & Periodic Scheduler.".into(),
            "[    0.064900] systemd[1]: Reached target Multi-User System.".into(),
        ]
    }

    pub fn log_kernel(&mut self, msg: &str) {
        let secs = self.vfs.tick as f64 * 0.125;
        let line = format!("[{:>10.6}] {msg}", secs);
        self.dmesg.push(line);
        if self.dmesg.len() > 200 {
            self.dmesg.remove(0);
        }
        let _ = self
            .vfs
            .write_file("/var/log/syslog".into(), format!("{msg}\n"), true, "root");
    }

    pub fn current_user(&self) -> &str {
        self.env.get("USER").map(String::as_str).unwrap_or("guest")
    }

    pub fn home(&self) -> &str {
        self.env
            .get("HOME")
            .map(String::as_str)
            .unwrap_or("/home/guest")
    }

    pub fn save_snapshot(&mut self, name: &str) -> Result<(), String> {
        if name.trim().is_empty() {
            return Err("Nombre de instantánea vacío".into());
        }
        let snap = Snapshot {
            name: name.to_string(),
            cwd: self.cwd.clone(),
            vfs: self.vfs.clone(),
            env: self.env.clone(),
            aliases: self.aliases.clone(),
            services: self.services.clone(),
            processes: self.processes.clone(),
            next_pid: self.next_pid,
        };
        self.snapshots.insert(name.to_string(), snap);
        self.log_kernel(&format!("qemu-vm: snapshot '{name}' guardada"));
        Ok(())
    }

    pub fn load_snapshot(&mut self, name: &str) -> Result<(), String> {
        let snap = self
            .snapshots
            .get(name)
            .cloned()
            .ok_or_else(|| format!("No existe la instantánea: '{name}'"))?;
        self.cwd = snap.cwd;
        self.vfs = snap.vfs;
        self.env = snap.env;
        self.aliases = snap.aliases;
        self.services = snap.services;
        self.processes = snap.processes;
        self.next_pid = snap.next_pid;
        self.log_kernel(&format!("qemu-vm: snapshot '{name}' restaurada"));
        Ok(())
    }

    pub fn execute_chain(&mut self, chain: &[RawChainItem]) -> Result<String, (i32, String)> {
        let mut outputs = Vec::new();
        let mut last_ok = true;
        let mut last_err: Option<(i32, String)> = None;

        for (idx, item) in chain.iter().enumerate() {
            let should_run = if idx == 0 {
                true
            } else {
                match chain[idx - 1].next_op {
                    Some(Separator::And) => last_ok,
                    Some(Separator::Or) => !last_ok,
                    Some(Separator::Seq) | None => true,
                }
            };

            if !should_run {
                continue;
            }

            let pipeline =
                parse_pipeline(&item.raw_pipeline, &self.env, &self.aliases).map_err(|m| (2, m))?;

            match self.execute_pipeline(&pipeline) {
                Ok(out) => {
                    last_ok = true;
                    last_err = None;
                    self.last_exit_code = 0;
                    if !out.is_empty() {
                        outputs.push(out);
                    }
                }
                Err((code, msg)) => {
                    last_ok = false;
                    self.last_exit_code = code;
                    last_err = Some((code, msg));
                }
            }
        }

        if let Some(err) = last_err {
            if outputs.is_empty() {
                Err(err)
            } else {
                Err((err.0, format!("{}\n{}", outputs.join("\n"), err.1)))
            }
        } else {
            Ok(outputs.join("\n"))
        }
    }

    fn execute_pipeline(&mut self, pipeline: &Pipeline) -> Result<String, (i32, String)> {
        let mut stdin = String::new();
        let total = pipeline.commands.len();
        for (idx, cmd) in pipeline.commands.iter().enumerate() {
            let out = self.execute_simple(cmd, if idx == 0 { None } else { Some(&stdin) })?;
            if let Some(redir) = &cmd.redirect {
                let target = self
                    .vfs
                    .resolve(&self.cwd, self.home(), &redir.target)
                    .map_err(|e| (1, e))?;
                let content = if out.is_empty() || out.ends_with('\n') || cmd.args[0] == "echo" {
                    out
                } else {
                    format!("{out}\n")
                };
                let owner = self.current_user().to_string();
                self.vfs
                    .write_file(target, content, redir.append, &owner)
                    .map_err(|e| (1, e))?;
                stdin.clear();
            } else if idx + 1 == total {
                return Ok(out);
            } else {
                stdin = out;
            }
        }
        Ok(String::new())
    }

    fn read_virtual_proc(&self, path: &str) -> Option<String> {
        let (_, _, bytes) = self.vfs.counts();
        match path {
            "/proc/version" => Some(
                "Linux version 6.8.0-wasm32 (rustc@wasm-vm) (wasm-bindgen 0.2.100) #1 SMP".into(),
            ),
            "/proc/cpuinfo" => Some(
                "processor\t: 0\nvendor_id\t: QEMU-WASM\nmodel name\t: WebAssembly Virtual CPU @ 3.20GHz\ncpu cores\t: 1\nflags\t\t: wasm32 simd128 bulk-memory\n".into(),
            ),
            "/proc/meminfo" => {
                let used_kb = self.processes.iter().map(|p| p.mem_kb).sum::<usize>() + (bytes / 1024);
                let free_kb = self.total_ram_kb.saturating_sub(used_kb);
                Some(format!(
                    "MemTotal:       {:>8} kB\nMemFree:        {:>8} kB\nMemAvailable:   {:>8} kB\nCached:         {:>8} kB\n",
                    self.total_ram_kb, free_kb, free_kb + 4096, bytes / 1024
                ))
            }
            "/proc/uptime" => Some(format!("{:.2} {:.2}\n", self.vfs.tick as f64 * 1.4, self.vfs.tick as f64 * 1.1)),
            _ => None,
        }
    }

    fn read_input_or_files(
        &self,
        paths: &[String],
        stdin: Option<&str>,
    ) -> Result<String, (i32, String)> {
        if paths.is_empty() {
            return Ok(stdin.unwrap_or("").to_string());
        }
        let mut chunks = Vec::new();
        for raw in paths {
            let path = self
                .vfs
                .resolve(&self.cwd, self.home(), raw)
                .map_err(|e| (1, e))?;
            if let Some(proc_content) = self.read_virtual_proc(&path) {
                chunks.push(proc_content);
                continue;
            }
            match self.vfs.nodes.get(&path).map(|n| &n.kind) {
                Some(NodeKind::File(text)) => chunks.push(text.clone()),
                Some(NodeKind::Dir) => return Err((1, format!("Es un directorio: {path}"))),
                None => return Err((1, format!("No existe el archivo: {path}"))),
            }
        }
        Ok(chunks.join("\n"))
    }

    fn execute_simple(
        &mut self,
        cmd: &SimpleCommand,
        stdin: Option<&str>,
    ) -> Result<String, (i32, String)> {
        let Some((name, args)) = cmd.args.split_first() else {
            return Ok(String::new());
        };

        // Support executing ./script.sh or /path/script.sh directly if mode has +x
        if name.starts_with("./") || name.starts_with('/') {
            let script_path = self
                .vfs
                .resolve(&self.cwd, self.home(), name)
                .map_err(|e| (1, e))?;
            if let Some(node) = self.vfs.nodes.get(&script_path) {
                if !node.is_dir() && (node.mode & 0o111 != 0) {
                    return self.run_script(&script_path);
                }
                if !node.is_dir() {
                    return Err((126, format!("Permiso denegado: {script_path} (usa chmod +x / 755)")));
                }
            }
        }

        match name.as_str() {
            "help" => {
                if !args.is_empty() {
                    return Err((2, "Uso: help".into()));
                }
                let mut lines = vec!["Comandos disponibles:".to_string()];
                for (_, usage, desc) in COMMAND_LIST {
                    lines.push(format!("{usage:<46} {desc}"));
                }
                Ok(lines.join("\n"))
            }
            "man" => {
                if args.len() != 1 {
                    return Err((2, "Uso: man <comando>".into()));
                }
                man_page(&args[0]).ok_or_else(|| (1, format!("No hay manual para '{}'", args[0])))
            }
            "pwd" => {
                if !args.is_empty() {
                    return Err((2, "Uso: pwd".into()));
                }
                Ok(self.cwd.clone())
            }
            "cd" => {
                if args.len() > 1 {
                    return Err((2, "Uso: cd [directorio]".into()));
                }
                let target_raw = match args.first().map(String::as_str) {
                    None => self.home().to_string(),
                    Some("-") => self.old_pwd.clone(),
                    Some(p) => p.to_string(),
                };
                let target = self
                    .vfs
                    .resolve(&self.cwd, self.home(), &target_raw)
                    .map_err(|e| (1, e))?;
                self.vfs.require_dir(&target).map_err(|e| (1, e))?;
                self.old_pwd = self.cwd.clone();
                self.cwd = target.clone();
                self.env.insert("OLDPWD".into(), self.old_pwd.clone());
                self.env.insert("PWD".into(), target);
                Ok(String::new())
            }
            "ls" => self.cmd_ls(args),
            "tree" => self.cmd_tree(args),
            "find" => self.cmd_find(args),
            "stat" => self.cmd_stat(args),
            "du" => self.cmd_du(args),
            "df" => self.cmd_df(args),
            "mkdir" => self.cmd_mkdir(args),
            "rmdir" => self.cmd_rmdir(args),
            "touch" => {
                if args.is_empty() {
                    return Err((2, "Uso: touch <archivo...>".into()));
                }
                let owner = self.current_user().to_string();
                for raw in args {
                    let path = self
                        .vfs
                        .resolve(&self.cwd, self.home(), raw)
                        .map_err(|e| (1, e))?;
                    let parent = parent_of(&path);
                    self.vfs.require_dir(parent).map_err(|e| (1, e))?;
                    if let Some(existing) = self.vfs.nodes.get(&path) {
                        if existing.is_dir() {
                            return Err((1, format!("Es un directorio: {path}")));
                        }
                    }
                    self.vfs.touch_file(path, &owner).map_err(|e| (1, e))?;
                }
                Ok(String::new())
            }
            "cat" => self.cmd_cat(args, stdin),
            "nano" | "edit" => {
                if args.len() != 1 {
                    return Err((2, format!("Uso: {name} <archivo>")));
                }
                let path = self
                    .vfs
                    .resolve(&self.cwd, self.home(), &args[0])
                    .map_err(|e| (1, e))?;
                if self.vfs.nodes.get(&path).is_some_and(crate::vfs::Node::is_dir) {
                    return Err((1, format!("Es un directorio: {path}")));
                }
                self.vfs.require_dir(parent_of(&path)).map_err(|e| (1, e))?;
                self.pending_editor_path = Some(path.clone());
                Ok(format!("Abriendo editor para {path}"))
            }
            "cp" => self.cmd_cp(args),
            "mv" => self.cmd_mv(args),
            "rm" => self.cmd_rm(args),
            "chmod" => self.cmd_chmod(args),
            "echo" => {
                let rest = if args.first().map(String::as_str) == Some("-n") {
                    &args[1..]
                } else {
                    args
                };
                Ok(rest.join(" "))
            }
            "tee" => self.cmd_tee(args, stdin),
            "grep" => self.cmd_grep(args, stdin),
            "head" => self.cmd_head_tail(args, stdin, true),
            "tail" => self.cmd_head_tail(args, stdin, false),
            "wc" => self.cmd_wc(args, stdin),
            "sort" => self.cmd_sort(args, stdin),
            "uniq" => self.cmd_uniq(args, stdin),
            "nl" => {
                let text = self.read_input_or_files(args, stdin)?;
                if text.is_empty() {
                    return Ok(String::new());
                }
                Ok(text
                    .lines()
                    .enumerate()
                    .map(|(i, l)| format!("{:>4}  {l}", i + 1))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            "cut" => self.cmd_cut(args, stdin),
            "tr" => self.cmd_tr(args, stdin),
            "base64" => self.cmd_base64(args, stdin),
            "cksum" => self.cmd_cksum(args, stdin),
            "sh" => {
                if args.len() != 1 {
                    return Err((2, "Uso: sh <archivo.sh>".into()));
                }
                let path = self
                    .vfs
                    .resolve(&self.cwd, self.home(), &args[0])
                    .map_err(|e| (1, e))?;
                self.run_script(&path)
            }
            "ps" => self.cmd_ps(),
            "kill" => self.cmd_kill(args),
            "service" => self.cmd_service(args),
            "systemctl" => self.cmd_systemctl(args),
            "dmesg" => Ok(self.dmesg.join("\n")),
            "free" => self.cmd_free(args),
            "ss" | "netstat" => self.cmd_ss(),
            "ping" => self.cmd_ping(args),
            "curl" => self.cmd_curl(args),
            "pkg" => self.cmd_pkg(args),
            "id" => {
                if self.current_user() == "root" {
                    Ok("uid=0(root) gid=0(root) groups=0(root)".into())
                } else {
                    Ok("uid=1000(guest) gid=1000(guest) groups=1000(guest),27(sudo)".into())
                }
            }
            "su" => {
                let target = args.first().map(String::as_str).unwrap_or("root");
                match target {
                    "root" => {
                        self.env.insert("USER".into(), "root".into());
                        self.env.insert("HOME".into(), "/".into());
                        Ok("Sesión cambiada a root.".into())
                    }
                    "guest" => {
                        self.env.insert("USER".into(), "guest".into());
                        self.env.insert("HOME".into(), "/home/guest".into());
                        Ok("Sesión cambiada a guest.".into())
                    }
                    _ => Err((1, format!("Usuario desconocido: {target}"))),
                }
            }
            "sudo" => {
                if args.is_empty() {
                    return Err((2, "Uso: sudo <comando>".into()));
                }
                let prev_user = self.current_user().to_string();
                self.env.insert("USER".into(), "root".into());
                let res = self.execute_simple(
                    &SimpleCommand {
                        args: args.to_vec(),
                        redirect: None,
                    },
                    stdin,
                );
                self.env.insert("USER".into(), prev_user);
                res
            }
            "env" => {
                if !args.is_empty() {
                    return Err((2, "Uso: env".into()));
                }
                Ok(self
                    .env
                    .iter()
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            "export" => {
                if args.is_empty() {
                    return Ok(self
                        .env
                        .iter()
                        .map(|(k, v)| format!("export {k}=\"{v}\""))
                        .collect::<Vec<_>>()
                        .join("\n"));
                }
                for arg in args {
                    let Some((k, v)) = arg.split_once('=') else {
                        return Err((2, "Uso: export CLAVE=VALOR".into()));
                    };
                    if k.is_empty() || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                        return Err((1, format!("Nombre de variable inválido: '{k}'")));
                    }
                    self.env.insert(k.to_string(), v.to_string());
                }
                Ok(String::new())
            }
            "unset" => {
                if args.is_empty() {
                    return Err((2, "Uso: unset <CLAVE...>".into()));
                }
                for k in args {
                    self.env.remove(k);
                }
                Ok(String::new())
            }
            "alias" => {
                if args.is_empty() {
                    if self.aliases.is_empty() {
                        return Ok("Sin alias definidos.".into());
                    }
                    return Ok(self
                        .aliases
                        .iter()
                        .map(|(k, v)| format!("alias {k}='{v}'"))
                        .collect::<Vec<_>>()
                        .join("\n"));
                }
                for arg in args {
                    if let Some((k, v)) = arg.split_once('=') {
                        if k.is_empty() {
                            return Err((2, "Uso: alias nombre=comando".into()));
                        }
                        self.aliases.insert(k.to_string(), v.to_string());
                    } else if let Some(v) = self.aliases.get(arg) {
                        return Ok(format!("alias {arg}='{v}'"));
                    } else {
                        return Err((1, format!("Alias no encontrado: {arg}")));
                    }
                }
                Ok(String::new())
            }
            "unalias" => {
                if args.len() != 1 {
                    return Err((2, "Uso: unalias <nombre>".into()));
                }
                if self.aliases.remove(&args[0]).is_none() {
                    return Err((1, format!("Alias no encontrado: {}", args[0])));
                }
                Ok(String::new())
            }
            "history" => {
                if !args.is_empty() {
                    return Err((2, "Uso: history".into()));
                }
                Ok(self
                    .history
                    .iter()
                    .enumerate()
                    .map(|(i, c)| format!("{:>4}  {c}", i + 1))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            "which" => {
                if args.len() != 1 {
                    return Err((2, "Uso: which <comando>".into()));
                }
                let q = &args[0];
                if let Some(a) = self.aliases.get(q) {
                    Ok(format!("{q}: alias de '{a}'"))
                } else if matches!(q.as_str(), "clear" | "reset") {
                    Ok(format!("{q}: comando integrado de interfaz"))
                } else if COMMAND_LIST.iter().any(|(c, _, _)| *c == q) || self.packages.contains(q)
                {
                    Ok(format!("/bin/{q}"))
                } else {
                    Err((1, format!("{q} no encontrado")))
                }
            }
            "whoami" => Ok(self.current_user().to_string()),
            "hostname" => Ok(self
                .env
                .get("HOSTNAME")
                .cloned()
                .unwrap_or_else(|| "wasm-vm".into())),
            "uname" => {
                if args.first().map(String::as_str) == Some("-a") {
                    Ok("WasmOS wasm-vm 6.8.0-wasm32 #1 SMP QEMU-WASM wasm32 Rust/WebAssembly".into())
                } else {
                    Ok("WasmOS".into())
                }
            }
            "date" => Ok(format!("Tick lógico #{} (UTC simulado)", self.vfs.tick)),
            "true" => Ok(String::new()),
            "false" => Err((1, String::new())),
            "reboot" => {
                self.pending_reboot = true;
                self.dmesg = Self::initial_boot_log();
                self.log_kernel("systemd[1]: System reboot triggered by user");
                Ok("Reiniciando máquina virtual WasmOS...".into())
            }
            _ => Err((127, format!("Comando desconocido: {name}"))),
        }
    }

    fn run_script(&mut self, path: &str) -> Result<String, (i32, String)> {
        let content = match self.vfs.nodes.get(path).map(|n| &n.kind) {
            Some(NodeKind::File(text)) => text.clone(),
            Some(NodeKind::Dir) => return Err((1, format!("Es un directorio: {path}"))),
            None => return Err((1, format!("No existe el script: {path}"))),
        };
        let mut out = Vec::new();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let chain = split_chain(line).map_err(|e| (2, e))?;
            let line_out = self.execute_chain(&chain)?;
            if !line_out.is_empty() {
                out.push(line_out);
            }
        }
        Ok(out.join("\n"))
    }

    fn cmd_ls(&self, args: &[String]) -> Result<String, (i32, String)> {
        let mut long_fmt = false;
        let mut show_all = false;
        let mut targets = Vec::new();
        for arg in args {
            if arg.starts_with('-') && arg.len() > 1 {
                for ch in arg[1..].chars() {
                    match ch {
                        'l' => long_fmt = true,
                        'a' => show_all = true,
                        _ => return Err((2, format!("Opción inválida en ls: -{ch}"))),
                    }
                }
            } else {
                targets.push(arg.as_str());
            }
        }
        if targets.is_empty() {
            targets.push(".");
        }

        let multi = targets.len() > 1;
        let mut sections = Vec::new();

        for raw in targets {
            let path = self
                .vfs
                .resolve(&self.cwd, self.home(), raw)
                .map_err(|e| (1, e))?;
            let node = self
                .vfs
                .nodes
                .get(&path)
                .ok_or_else(|| (1, format!("No existe: {path}")))?;

            if !node.is_dir() {
                if long_fmt {
                    sections.push(format!(
                        "{}  {:<6}  {:>6}  {}",
                        node.format_mode(),
                        node.owner,
                        node.byte_len(),
                        file_name(&path)
                    ));
                } else {
                    sections.push(file_name(&path).to_string());
                }
                continue;
            }

            let mut entries: Vec<(String, &crate::vfs::Node)> = Vec::new();
            if show_all {
                if let Some(curr) = self.vfs.nodes.get(&path) {
                    entries.push((".".into(), curr));
                }
                if let Some(par) = self.vfs.nodes.get(parent_of(&path)) {
                    entries.push(("..".into(), par));
                }
            }
            for child_name in self.vfs.children(&path) {
                let child_path = if path == "/" {
                    format!("/{child_name}")
                } else {
                    format!("{path}/{child_name}")
                };
                if let Some(child_node) = self.vfs.nodes.get(&child_path) {
                    entries.push((child_name.to_string(), child_node));
                }
            }

            let body = if long_fmt {
                entries
                    .iter()
                    .map(|(n, node)| {
                        let display = if node.is_dir() && n != "." && n != ".." {
                            format!("{n}/")
                        } else {
                            n.clone()
                        };
                        format!(
                            "{}  {:<6}  {:>6}  {}",
                            node.format_mode(),
                            node.owner,
                            node.byte_len(),
                            display
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                entries
                    .iter()
                    .map(|(n, node)| {
                        if node.is_dir() && n != "." && n != ".." {
                            format!("{n}/")
                        } else {
                            n.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("  ")
            };

            if multi {
                sections.push(format!("{path}:\n{body}"));
            } else {
                sections.push(body);
            }
        }
        Ok(sections.join("\n\n"))
    }

    fn cmd_tree(&self, args: &[String]) -> Result<String, (i32, String)> {
        let mut max_depth: Option<usize> = None;
        let mut target: Option<&str> = None;
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-L" {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| (2, "Uso: tree [-L nivel] [ruta]".into()))?;
                let depth = val
                    .parse::<usize>()
                    .map_err(|_| (2, format!("Nivel inválido: {val}")))?;
                max_depth = Some(depth);
                i += 2;
            } else if target.is_none() {
                target = Some(&args[i]);
                i += 1;
            } else {
                return Err((2, "Uso: tree [-L nivel] [ruta]".into()));
            }
        }

        let path = self
            .vfs
            .resolve(&self.cwd, self.home(), target.unwrap_or("."))
            .map_err(|e| (1, e))?;
        self.vfs.require_dir(&path).map_err(|e| (1, e))?;

        let mut lines = vec![path.clone()];
        let (mut dirs, mut files) = (0usize, 0usize);
        self.append_tree(&path, "", 0, max_depth, &mut lines, &mut dirs, &mut files);
        lines.push(String::new());
        lines.push(format!("{dirs} directorios, {files} archivos"));
        Ok(lines.join("\n"))
    }

    #[allow(clippy::too_many_arguments)]
    fn append_tree(
        &self,
        path: &str,
        prefix: &str,
        depth: usize,
        max_depth: Option<usize>,
        lines: &mut Vec<String>,
        dirs: &mut usize,
        files: &mut usize,
    ) {
        if max_depth.is_some_and(|m| depth >= m) {
            return;
        }
        let children = self.vfs.children(path);
        let base = path.trim_end_matches('/');
        for (i, name) in children.iter().enumerate() {
            let last = i + 1 == children.len();
            let branch = if last { "└── " } else { "├── " };
            let child = format!("{base}/{name}");
            if self.vfs.nodes.get(&child).is_some_and(crate::vfs::Node::is_dir) {
                *dirs += 1;
                lines.push(format!("{prefix}{branch}{name}/"));
                let indent = if last { "    " } else { "│   " };
                self.append_tree(
                    &child,
                    &format!("{prefix}{indent}"),
                    depth + 1,
                    max_depth,
                    lines,
                    dirs,
                    files,
                );
            } else {
                *files += 1;
                lines.push(format!("{prefix}{branch}{name}"));
            }
        }
    }

    fn cmd_find(&self, args: &[String]) -> Result<String, (i32, String)> {
        let mut root = ".";
        let mut name_pat: Option<&str> = None;
        let mut type_filter: Option<char> = None;
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "-name" => {
                    name_pat = Some(
                        args.get(i + 1)
                            .map(String::as_str)
                            .ok_or_else(|| (2, "Falta el patrón después de -name".into()))?,
                    );
                    i += 2;
                }
                "-type" => {
                    let t = args
                        .get(i + 1)
                        .map(String::as_str)
                        .ok_or_else(|| (2, "Falta f o d después de -type".into()))?;
                    match t {
                        "f" => type_filter = Some('f'),
                        "d" => type_filter = Some('d'),
                        _ => return Err((2, format!("Tipo desconocido en -type: {t} (usa f o d)"))),
                    }
                    i += 2;
                }
                s if s.starts_with('-') => {
                    return Err((2, format!("Opción desconocida en find: {s}")));
                }
                s => {
                    root = s;
                    i += 1;
                }
            }
        }

        let start = self
            .vfs
            .resolve(&self.cwd, self.home(), root)
            .map_err(|e| (1, e))?;
        if !self.vfs.nodes.contains_key(&start) {
            return Err((1, format!("No existe la ruta: {start}")));
        }
        let prefix = if start == "/" {
            "/".to_string()
        } else {
            format!("{start}/")
        };

        let mut matches = Vec::new();
        for (path, node) in &self.vfs.nodes {
            if path != &start && !path.starts_with(&prefix) {
                continue;
            }
            if let Some(tf) = type_filter {
                if (tf == 'd' && !node.is_dir()) || (tf == 'f' && node.is_dir()) {
                    continue;
                }
            }
            if let Some(pat) = name_pat {
                if !glob_match(pat, file_name(path)) {
                    continue;
                }
            }
            matches.push(path.clone());
        }
        Ok(matches.join("\n"))
    }

    fn cmd_stat(&self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() != 1 {
            return Err((2, "Uso: stat <ruta>".into()));
        }
        let path = self
            .vfs
            .resolve(&self.cwd, self.home(), &args[0])
            .map_err(|e| (1, e))?;
        let node = self
            .vfs
            .nodes
            .get(&path)
            .ok_or_else(|| (1, format!("No existe la ruta: {path}")))?;
        let kind_label = if node.is_dir() {
            "directorio"
        } else {
            "archivo regular"
        };
        let extra = if node.is_dir() {
            format!("Entradas:   {}", self.vfs.children(&path).len())
        } else {
            let lines = match &node.kind {
                NodeKind::File(s) => s.lines().count(),
                NodeKind::Dir => 0,
            };
            format!("Líneas:     {lines}")
        };
        Ok(format!(
            "Ruta:       {path}\nTipo:       {kind_label}\nPropiet.:   {}\nPermisos:   {} ({:04o})\nTamaño:     {} bytes\n{extra}\nMarca:      tick #{}",
            node.owner,
            node.format_mode(),
            node.mode,
            node.byte_len(),
            node.modified_tick
        ))
    }

    fn cmd_du(&self, args: &[String]) -> Result<String, (i32, String)> {
        let targets: Vec<&str> = if args.is_empty() {
            vec!["."]
        } else {
            args.iter().map(String::as_str).collect()
        };
        let mut lines = Vec::new();
        for raw in targets {
            let path = self
                .vfs
                .resolve(&self.cwd, self.home(), raw)
                .map_err(|e| (1, e))?;
            let bytes = self.vfs.subtree_bytes(&path).map_err(|e| (1, e))?;
            lines.push(format!("{bytes:>8} B  {path}"));
        }
        Ok(lines.join("\n"))
    }

    fn cmd_df(&self, args: &[String]) -> Result<String, (i32, String)> {
        let _ = args;
        let (_, _, used_bytes) = self.vfs.counts();
        let total_kb = 65_536usize;
        let used_kb = (used_bytes / 1024).max(1);
        let avail_kb = total_kb.saturating_sub(used_kb);
        let pct = ((used_kb * 100) / total_kb).max(1);
        Ok(format!(
            "S.ficheros     Tamaño  Usado   Disp Uso% Montado en\ntmpfs-wasm        64M   {:>3}K    {:>2}M  {:>2}% /\nproc               0B     0B     0B   0% /proc\nudev             128M     0B   128M   0% /dev",
            used_kb, avail_kb / 1024, pct
        ))
    }

    fn cmd_mkdir(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let mut parents = false;
        let mut dirs = Vec::new();
        for arg in args {
            if arg == "-p" {
                parents = true;
            } else if arg.starts_with('-') {
                return Err((2, format!("Opción inválida en mkdir: {arg}")));
            } else {
                dirs.push(arg.as_str());
            }
        }
        if dirs.is_empty() {
            return Err((2, "Uso: mkdir [-p] <directorio...>".into()));
        }
        let owner = self.current_user().to_string();
        for raw in dirs {
            if parents {
                self.vfs
                    .mkdir_p(&self.cwd, self.home(), raw, &owner)
                    .map_err(|e| (1, e))?;
            } else {
                let trimmed = raw.trim_end_matches('/');
                let candidate = if trimmed.is_empty() { raw } else { trimmed };
                let path = self
                    .vfs
                    .resolve(&self.cwd, self.home(), candidate)
                    .map_err(|e| (1, e))?;
                self.vfs.mkdir_single(path, &owner).map_err(|e| (1, e))?;
            }
        }
        Ok(String::new())
    }

    fn cmd_rmdir(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.is_empty() {
            return Err((2, "Uso: rmdir <directorio...>".into()));
        }
        for raw in args {
            let path = self
                .vfs
                .resolve(&self.cwd, self.home(), raw)
                .map_err(|e| (1, e))?;
            if path == "/" {
                return Err((1, "No se puede eliminar la raíz '/'".into()));
            }
            self.vfs.require_dir(&path).map_err(|e| (1, e))?;
            if !self.vfs.children(&path).is_empty() {
                return Err((1, format!("El directorio no está vacío: {path}")));
            }
            self.vfs.nodes.remove(&path);
        }
        Ok(String::new())
    }

    fn cmd_cat(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut number_lines = false;
        let mut files = Vec::new();
        for arg in args {
            if arg == "-n" {
                number_lines = true;
            } else if arg.starts_with('-') {
                return Err((2, format!("Opción inválida en cat: {arg}")));
            } else {
                files.push(arg.clone());
            }
        }
        let text = self.read_input_or_files(&files, stdin)?;
        if !number_lines || text.is_empty() {
            return Ok(text);
        }
        Ok(text
            .lines()
            .enumerate()
            .map(|(i, l)| format!("{:>4}  {l}", i + 1))
            .collect::<Vec<_>>()
            .join("\n"))
    }

    fn cmd_cp(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let mut recursive = false;
        let mut paths = Vec::new();
        for arg in args {
            if arg == "-r" || arg == "-R" {
                recursive = true;
            } else if arg.starts_with('-') {
                return Err((2, format!("Opción inválida en cp: {arg}")));
            } else {
                paths.push(arg.as_str());
            }
        }
        if paths.len() != 2 {
            return Err((2, "Uso: cp [-r] <origen> <destino>".into()));
        }
        let src = self
            .vfs
            .resolve(&self.cwd, self.home(), paths[0])
            .map_err(|e| (1, e))?;
        let dst = self
            .vfs
            .resolve(&self.cwd, self.home(), paths[1])
            .map_err(|e| (1, e))?;
        self.vfs
            .copy_node(&src, &dst, recursive)
            .map_err(|e| (1, e))?;
        Ok(String::new())
    }

    fn cmd_mv(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() != 2 {
            return Err((2, "Uso: mv <origen> <destino>".into()));
        }
        let src = self
            .vfs
            .resolve(&self.cwd, self.home(), &args[0])
            .map_err(|e| (1, e))?;
        if src == "/" {
            return Err((1, "No se puede mover la raíz '/'".into()));
        }
        if self.cwd == src || self.cwd.starts_with(&format!("{src}/")) {
            return Err((1, "No se puede mover el directorio de trabajo actual".into()));
        }
        let dst = self
            .vfs
            .resolve(&self.cwd, self.home(), &args[1])
            .map_err(|e| (1, e))?;
        self.vfs.copy_node(&src, &dst, true).map_err(|e| (1, e))?;
        self.vfs
            .remove_subtree(&src, true)
            .map_err(|e| (1, e))?;
        Ok(String::new())
    }

    fn cmd_rm(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let mut recursive = false;
        let mut force = false;
        let mut targets = Vec::new();
        for arg in args {
            if arg.starts_with('-') && arg.len() > 1 {
                for ch in arg[1..].chars() {
                    match ch {
                        'r' | 'R' => recursive = true,
                        'f' => force = true,
                        _ => return Err((2, format!("Opción inválida en rm: -{ch}"))),
                    }
                }
            } else {
                targets.push(arg.as_str());
            }
        }
        if targets.is_empty() {
            return Err((2, "Uso: rm [-r] [-f] <ruta...>".into()));
        }
        for raw in targets {
            let path = match self.vfs.resolve(&self.cwd, self.home(), raw) {
                Ok(p) => p,
                Err(_) if force => continue,
                Err(e) => return Err((1, e)),
            };
            if self.cwd == path || self.cwd.starts_with(&format!("{path}/")) {
                return Err((1, "No se puede eliminar el directorio actual".into()));
            }
            match self.vfs.remove_subtree(&path, recursive) {
                Ok(()) => (),
                Err(_) if force && !self.vfs.nodes.contains_key(&path) => (),
                Err(e) => return Err((1, e)),
            }
        }
        Ok(String::new())
    }

    fn cmd_chmod(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() != 2 {
            return Err((2, "Uso: chmod <modo-octal|+x> <ruta>".into()));
        }
        let path = self
            .vfs
            .resolve(&self.cwd, self.home(), &args[1])
            .map_err(|e| (1, e))?;
        let current_mode = self
            .vfs
            .nodes
            .get(&path)
            .map(|n| n.mode)
            .ok_or_else(|| (1, format!("No existe la ruta: {path}")))?;

        let new_mode = if args[0] == "+x" {
            current_mode | 0o111
        } else if args[0] == "-x" {
            current_mode & !0o111
        } else {
            u16::from_str_radix(&args[0], 8)
                .ok()
                .filter(|m| *m <= 0o777)
                .ok_or_else(|| (2, format!("Modo inválido: '{}' (usa octal 000..777 o +x)", args[0])))?
        };
        let node = self.vfs.nodes.get_mut(&path).unwrap();
        node.mode = new_mode;
        node.modified_tick = self.vfs.tick;
        self.vfs.tick += 1;
        Ok(String::new())
    }

    fn cmd_tee(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut append = false;
        let mut target = None;
        for arg in args {
            if arg == "-a" {
                append = true;
            } else if target.is_none() {
                target = Some(arg.as_str());
            } else {
                return Err((2, "Uso: tee [-a] <archivo>".into()));
            }
        }
        let raw = target.ok_or_else(|| (2, "Uso: tee [-a] <archivo>".into()))?;
        let path = self
            .vfs
            .resolve(&self.cwd, self.home(), raw)
            .map_err(|e| (1, e))?;
        let text = stdin.unwrap_or("").to_string();
        let owner = self.current_user().to_string();
        self.vfs
            .write_file(path, text.clone(), append, &owner)
            .map_err(|e| (1, e))?;
        Ok(text)
    }

    fn cmd_grep(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut ignore_case = false;
        let mut line_numbers = false;
        let mut invert = false;
        let mut positional = Vec::new();
        for arg in args {
            if arg.starts_with('-') && arg.len() > 1 {
                for ch in arg[1..].chars() {
                    match ch {
                        'i' => ignore_case = true,
                        'n' => line_numbers = true,
                        'v' => invert = true,
                        _ => return Err((2, format!("Opción inválida en grep: -{ch}"))),
                    }
                }
            } else {
                positional.push(arg.clone());
            }
        }
        if positional.is_empty() {
            return Err((2, "Uso: grep [-i] [-n] [-v] <patron> [archivo...]".into()));
        }
        let pattern = &positional[0];
        let pat_cmp = if ignore_case {
            pattern.to_lowercase()
        } else {
            pattern.clone()
        };
        let files = &positional[1..];
        let text = self.read_input_or_files(files, stdin)?;

        let mut matched = Vec::new();
        for (idx, line) in text.lines().enumerate() {
            let hay = if ignore_case {
                line.to_lowercase()
            } else {
                line.to_string()
            };
            let is_match = hay.contains(&pat_cmp);
            if is_match ^ invert {
                if line_numbers {
                    matched.push(format!("{}:{line}", idx + 1));
                } else {
                    matched.push(line.to_string());
                }
            }
        }
        Ok(matched.join("\n"))
    }

    fn cmd_head_tail(
        &self,
        args: &[String],
        stdin: Option<&str>,
        is_head: bool,
    ) -> Result<String, (i32, String)> {
        let mut count: usize = 10;
        let mut files = Vec::new();
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-n" {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| (2, "Falta el número de líneas después de -n".into()))?;
                count = val
                    .parse::<usize>()
                    .map_err(|_| (2, format!("Número inválido: {val}")))?;
                i += 2;
            } else if args[i].starts_with('-') {
                return Err((2, format!("Opción inválida: {}", args[i])));
            } else {
                files.push(args[i].clone());
                i += 1;
            }
        }
        let text = self.read_input_or_files(&files, stdin)?;
        let lines: Vec<&str> = text.lines().collect();
        let slice = if is_head {
            &lines[..count.min(lines.len())]
        } else {
            let start = lines.len().saturating_sub(count);
            &lines[start..]
        };
        Ok(slice.join("\n"))
    }

    fn cmd_wc(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut show_l = false;
        let mut show_w = false;
        let mut show_c = false;
        let mut files = Vec::new();
        for arg in args {
            if arg.starts_with('-') && arg.len() > 1 {
                for ch in arg[1..].chars() {
                    match ch {
                        'l' => show_l = true,
                        'w' => show_w = true,
                        'c' => show_c = true,
                        _ => return Err((2, format!("Opción inválida en wc: -{ch}"))),
                    }
                }
            } else {
                files.push(arg.clone());
            }
        }
        if !show_l && !show_w && !show_c {
            show_l = true;
            show_w = true;
            show_c = true;
        }
        let text = self.read_input_or_files(&files, stdin)?;
        let lines = text.lines().count();
        let words = text.split_whitespace().count();
        let bytes = text.len();
        let mut parts = Vec::new();
        if show_l {
            parts.push(format!("{lines}"));
        }
        if show_w {
            parts.push(format!("{words}"));
        }
        if show_c {
            parts.push(format!("{bytes}"));
        }
        Ok(parts.join("  "))
    }

    fn cmd_sort(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut reverse = false;
        let mut unique = false;
        let mut files = Vec::new();
        for arg in args {
            if arg.starts_with('-') && arg.len() > 1 {
                for ch in arg[1..].chars() {
                    match ch {
                        'r' => reverse = true,
                        'u' => unique = true,
                        _ => return Err((2, format!("Opción inválida en sort: -{ch}"))),
                    }
                }
            } else {
                files.push(arg.clone());
            }
        }
        let text = self.read_input_or_files(&files, stdin)?;
        let mut lines: Vec<&str> = text.lines().collect();
        lines.sort();
        if reverse {
            lines.reverse();
        }
        if unique {
            let mut seen = BTreeSet::new();
            lines.retain(|l| seen.insert(*l));
        }
        Ok(lines.join("\n"))
    }

    fn cmd_uniq(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let text = self.read_input_or_files(args, stdin)?;
        let mut out: Vec<&str> = Vec::new();
        for line in text.lines() {
            if out.last().copied() != Some(line) {
                out.push(line);
            }
        }
        Ok(out.join("\n"))
    }

    fn cmd_cut(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut delim = '\t';
        let mut field: Option<usize> = None;
        let mut files = Vec::new();
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "-d" => {
                    let v = args
                        .get(i + 1)
                        .ok_or_else(|| (2, "Falta delimitador después de -d".into()))?;
                    delim = v.chars().next().unwrap_or('\t');
                    i += 2;
                }
                "-f" => {
                    let v = args
                        .get(i + 1)
                        .ok_or_else(|| (2, "Falta columna después de -f".into()))?;
                    let idx = v
                        .parse::<usize>()
                        .ok()
                        .filter(|n| *n >= 1)
                        .ok_or_else(|| (2, format!("Columna inválida: {v}")))?;
                    field = Some(idx - 1);
                    i += 2;
                }
                s if s.starts_with('-') => return Err((2, format!("Opción inválida en cut: {s}"))),
                s => {
                    files.push(s.to_string());
                    i += 1;
                }
            }
        }
        let col = field.ok_or_else(|| (2, "Uso: cut -d <sep> -f <N> [archivo]".into()))?;
        let text = self.read_input_or_files(&files, stdin)?;
        let out: Vec<&str> = text
            .lines()
            .map(|l| l.split(delim).nth(col).unwrap_or(""))
            .collect();
        Ok(out.join("\n"))
    }

    fn cmd_tr(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        if args.len() != 2 {
            return Err((2, "Uso: tr <origen> <destino>".into()));
        }
        let text = stdin.unwrap_or("");
        let from = expand_tr_set(&args[0]);
        let to = expand_tr_set(&args[1]);
        if to.is_empty() {
            return Err((2, "El conjunto destino no puede estar vacío".into()));
        }
        let out: String = text
            .chars()
            .map(|c| match from.iter().position(|&f| f == c) {
                Some(idx) => *to.get(idx).unwrap_or(to.last().unwrap()),
                None => c,
            })
            .collect();
        Ok(out)
    }

    fn cmd_base64(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut decode = false;
        let mut files = Vec::new();
        for arg in args {
            if arg == "-d" {
                decode = true;
            } else if arg.starts_with('-') {
                return Err((2, format!("Opción inválida en base64: {arg}")));
            } else {
                files.push(arg.clone());
            }
        }
        let text = self.read_input_or_files(&files, stdin)?;
        if decode {
            let bytes = base64_decode(text.trim()).map_err(|e| (1, e))?;
            String::from_utf8(bytes).map_err(|_| (1, "Contenido decodificado no es UTF-8".into()))
        } else {
            Ok(base64_encode(text.as_bytes()))
        }
    }

    fn cmd_cksum(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let text = self.read_input_or_files(args, stdin)?;
        let mut hash: u64 = 0xcbf29ce484222325;
        for b in text.as_bytes() {
            hash ^= *b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        Ok(format!("{:016x}  {} bytes", hash, text.len()))
    }

    fn cmd_ps(&self) -> Result<String, (i32, String)> {
        let mut lines = vec!["  PID USER     STAT  %CPU   MEM(KB) COMMAND".to_string()];
        for p in &self.processes {
            lines.push(format!(
                "{:>5} {:<8} {:<4} {:>5}  {:>7}  {}",
                p.pid, p.user, p.stat, p.cpu, p.mem_kb, p.command
            ));
        }
        Ok(lines.join("\n"))
    }

    fn cmd_kill(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let pid_str = args
            .iter()
            .find(|a| !a.starts_with('-'))
            .ok_or_else(|| (2, "Uso: kill [-9] <pid>".into()))?;
        let pid = pid_str
            .parse::<u32>()
            .map_err(|_| (2, format!("PID inválido: {pid_str}")))?;
        let idx = self
            .processes
            .iter()
            .position(|p| p.pid == pid)
            .ok_or_else(|| (1, format!("No existe el proceso ({pid})")))?;
        if self.processes[idx].protected {
            return Err((1, format!("No se puede terminar el proceso crítico del sistema ({pid})")));
        }
        let proc_cmd = self.processes[idx].command.clone();
        self.processes.remove(idx);
        for svc in &mut self.services {
            if svc.pid == Some(pid) {
                svc.active = false;
                svc.pid = None;
            }
        }
        self.log_kernel(&format!("kernel: proceso {pid} ({proc_cmd}) terminado"));
        Ok(String::new())
    }

    fn cmd_service(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() != 2 {
            return Err((2, "Uso: service <nombre> <start|stop|restart|status>".into()));
        }
        self.control_service(&args[0], &args[1])
    }

    fn cmd_systemctl(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.is_empty() || (args.len() == 1 && args[0] == "status") {
            let mut lines = vec!["UNIT            LOAD    ACTIVE   SUB      DESCRIPTION".to_string()];
            for s in &self.services {
                let active = if s.active { "active  " } else { "inactive" };
                let sub = if s.active { "running" } else { "dead   " };
                lines.push(format!("{:<15} loaded  {active} {sub}  {}", s.name, s.description));
            }
            return Ok(lines.join("\n"));
        }
        if args.len() != 2 {
            return Err((2, "Uso: systemctl <status|start|stop|restart> <unidad>".into()));
        }
        self.control_service(&args[1], &args[0])
    }

    pub fn control_service(&mut self, name: &str, action: &str) -> Result<String, (i32, String)> {
        let svc_idx = self
            .services
            .iter()
            .position(|s| s.name == name)
            .ok_or_else(|| (1, format!("Unidad de servicio no encontrada: {name}")))?;

        match action {
            "status" => {
                let s = &self.services[svc_idx];
                let state = if s.active { "active (running)" } else { "inactive (dead)" };
                let port = s
                    .port
                    .map(|p| format!(" · puerto TCP :{p}"))
                    .unwrap_or_default();
                Ok(format!("● {name}.service - {}\n   Active: {state}{port}", s.description))
            }
            "start" => {
                if self.services[svc_idx].active {
                    return Ok(format!("{name} ya está en ejecución."));
                }
                let pid = self.next_pid;
                self.next_pid += 1;
                let desc = self.services[svc_idx].description.clone();
                self.services[svc_idx].active = true;
                self.services[svc_idx].pid = Some(pid);
                self.processes.push(Process {
                    pid,
                    user: "root".into(),
                    stat: "Ss".into(),
                    cpu: "0.2".into(),
                    mem_kb: 4800,
                    command: format!("/usr/sbin/{name} --daemon"),
                    protected: false,
                });
                self.log_kernel(&format!("systemd[1]: Started {desc} (pid {pid})."));
                Ok(format!("Servicio {name} iniciado (PID {pid})."))
            }
            "stop" => {
                if !self.services[svc_idx].active {
                    return Ok(format!("{name} ya está detenido."));
                }
                if let Some(pid) = self.services[svc_idx].pid {
                    self.processes.retain(|p| p.pid != pid);
                }
                self.services[svc_idx].active = false;
                self.services[svc_idx].pid = None;
                self.log_kernel(&format!("systemd[1]: Stopped {name}.service."));
                Ok(format!("Servicio {name} detenido."))
            }
            "restart" => {
                let _ = self.control_service(name, "stop")?;
                self.control_service(name, "start")
            }
            _ => Err((2, format!("Acción inválida: {action} (usa start, stop, restart, status)"))),
        }
    }

    fn cmd_free(&self, args: &[String]) -> Result<String, (i32, String)> {
        let human = args.iter().any(|a| a == "-h");
        let (_, _, bytes) = self.vfs.counts();
        let used_kb = self.processes.iter().map(|p| p.mem_kb).sum::<usize>() + (bytes / 1024);
        let free_kb = self.total_ram_kb.saturating_sub(used_kb);
        if human {
            Ok(format!(
                "               total        used        free      shared  buff/cache   available\nMem:           256Mi       {:>4}Mi       {:>4}Mi        1.2Mi       {:>4}Mi       {:>4}Mi",
                used_kb / 1024,
                free_kb / 1024,
                (bytes / 1024).max(1),
                free_kb / 1024
            ))
        } else {
            Ok(format!(
                "               total        used        free\nMem:       {:>9}   {:>9}   {:>9}",
                self.total_ram_kb, used_kb, free_kb
            ))
        }
    }

    fn cmd_ss(&self) -> Result<String, (i32, String)> {
        let mut lines = vec!["Netid  State   Local Address:Port   Process".to_string()];
        for s in &self.services {
            if s.active {
                if let Some(port) = s.port {
                    let pid = s.pid.unwrap_or(1);
                    lines.push(format!(
                        "tcp    LISTEN  0.0.0.0:{:<11}  users:((\"{}\",pid={}))",
                        port, s.name, pid
                    ));
                }
            }
        }
        Ok(lines.join("\n"))
    }

    fn cmd_ping(&self, args: &[String]) -> Result<String, (i32, String)> {
        let mut count = 3usize;
        let mut host = None;
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-c" {
                let v = args
                    .get(i + 1)
                    .ok_or_else(|| (2, "Falta el conteo después de -c".into()))?;
                count = v
                    .parse::<usize>()
                    .ok()
                    .filter(|c| *c >= 1 && *c <= 10)
                    .ok_or_else(|| (2, format!("Conteo inválido (1..10): {v}")))?;
                i += 2;
            } else {
                host = Some(args[i].as_str());
                i += 1;
            }
        }
        let target = host.ok_or_else(|| (2, "Uso: ping [-c N] <host>".into()))?;
        let ip = match target {
            "localhost" | "127.0.0.1" | "wasm-vm" => "127.0.0.1",
            "gateway" | "gateway.qemu" | "10.0.2.2" => "10.0.2.2",
            "eth0" | "eth0.local" | "10.0.2.15" => "10.0.2.15",
            _ => return Err((1, format!("ping: {target}: Host inalcanzable desde red virtual QEMU aislada"))),
        };
        let mut lines = vec![format!("PING {target} ({ip}) 56(84) bytes of data.")];
        for seq in 1..=count {
            let rtt = 0.14 + (seq as f64) * 0.03;
            lines.push(format!("64 bytes from {ip}: icmp_seq={seq} ttl=64 time={rtt:.2} ms"));
        }
        lines.push(format!("--- {target} ping statistics ---\n{count} packets transmitted, {count} received, 0% packet loss"));
        Ok(lines.join("\n"))
    }

    fn cmd_curl(&self, args: &[String]) -> Result<String, (i32, String)> {
        let headers_only = args.iter().any(|a| a == "-I");
        let url = args
            .iter()
            .find(|a| !a.starts_with('-'))
            .ok_or_else(|| (2, "Uso: curl [-I] <url>".into()))?;
        let is_local = url.starts_with("http://localhost")
            || url.starts_with("http://127.0.0.1")
            || url.starts_with("http://wasm-vm");
        if !is_local {
            return Err((1, format!("curl: (6) Sin salida externa desde sandbox QEMU: {url}")));
        }
        let nginx_up = self.services.iter().any(|s| s.name == "nginx" && s.active);
        if !nginx_up {
            return Err((7, "curl: (7) Failed to connect to localhost port 80: Connection refused (prueba 'service nginx start')".into()));
        }
        if headers_only {
            Ok("HTTP/1.1 200 OK\r\nServer: nginx/wasm-vm\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close".into())
        } else {
            Ok("<!doctype html>\n<html><body><h1>WasmOS nginx activo</h1><p>Servicio HTTP local funcionando en puerto 80.</p></body></html>".into())
        }
    }

    fn cmd_pkg(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        match args.first().map(String::as_str) {
            Some("list") | None => {
                let list: Vec<String> = self.packages.iter().map(|p| format!("{p}  [instalado]")).collect();
                Ok(list.join("\n"))
            }
            Some("install") => {
                let pkg = args
                    .get(1)
                    .ok_or_else(|| (2, "Uso: pkg install <paquete>".into()))?;
                if self.packages.contains(pkg) {
                    return Ok(format!("El paquete '{pkg}' ya está instalado."));
                }
                self.packages.insert(pkg.clone());
                let bin_path = format!("/bin/{pkg}");
                let _ = self.vfs.write_file(
                    bin_path.clone(),
                    format!("#!/bin/wasm-sh\necho \"{pkg} (paquete virtual WasmOS)\"\n"),
                    false,
                    "root",
                );
                if let Some(n) = self.vfs.nodes.get_mut(&bin_path) {
                    n.mode = 0o755;
                }
                self.log_kernel(&format!("pkg: paquete '{pkg}' instalado en {bin_path}"));
                Ok(format!("Paquete '{pkg}' instalado correctamente en {bin_path}."))
            }
            Some("remove") => {
                let pkg = args
                    .get(1)
                    .ok_or_else(|| (2, "Uso: pkg remove <paquete>".into()))?;
                if !self.packages.remove(pkg) {
                    return Err((1, format!("Paquete no instalado: {pkg}")));
                }
                let _ = self.vfs.nodes.remove(&format!("/bin/{pkg}"));
                Ok(format!("Paquete '{pkg}' eliminado."))
            }
            _ => Err((2, "Uso: pkg <list|install|remove> [paquete]".into())),
        }
    }
}

fn expand_tr_set(spec: &str) -> Vec<char> {
    let chars: Vec<char> = spec.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if i + 2 < chars.len() && chars[i + 1] == '-' && chars[i] <= chars[i + 2] {
            for cp in (chars[i] as u32)..=(chars[i + 2] as u32) {
                if let Some(c) = char::from_u32(cp) {
                    out.push(c);
                }
            }
            i += 3;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return Err("Base64 inválido: longitud incorrecta".into());
    }
    let val = |b: u8| -> Result<u32, String> {
        match b {
            b'A'..=b'Z' => Ok((b - b'A') as u32),
            b'a'..=b'z' => Ok((b - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((b - b'0' + 52) as u32),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err("Base64 inválido: carácter no permitido".into()),
        }
    };
    let mut out = Vec::new();
    for chunk in clean.chunks(4) {
        let pad = chunk.iter().filter(|&&b| b == b'=').count();
        let v0 = val(chunk[0])?;
        let v1 = val(chunk[1])?;
        let v2 = if chunk[2] == b'=' { 0 } else { val(chunk[2])? };
        let v3 = if chunk[3] == b'=' { 0 } else { val(chunk[3])? };
        let triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((triple >> 16) & 0xFF) as u8);
        if pad < 2 {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if pad < 1 {
            out.push((triple & 0xFF) as u8);
        }
    }
    Ok(out)
}

fn man_page(cmd: &str) -> Option<String> {
    let page = match cmd {
        "ls" => "NOMBRE\n  ls - lista el contenido de directorios\n\nSINOPSIS\n  ls [-a] [-l] [ruta...]\n\nOPCIONES\n  -a  Incluye entradas ocultas (. y ..)\n  -l  Formato largo con permisos, propietario y tamaño",
        "cd" => "NOMBRE\n  cd - cambia el directorio de trabajo\n\nSINOPSIS\n  cd [directorio]\n\nDETALLES\n  Sin argumentos vuelve a $HOME (~). Con '-' regresa al directorio anterior ($OLDPWD).",
        "nano" => "NOMBRE\n  nano - editor de texto integrado en la consola\n\nSINOPSIS\n  nano <archivo>\n\nDETALLES\n  Abre el archivo en el editor de texto para modificarlo y guardarlo directamente en el VFS.",
        "service" | "systemctl" => "NOMBRE\n  service / systemctl - administra demonios de WasmOS\n\nSINOPSIS\n  service <sshd|nginx|postgresql|dockerd|cron> <start|stop|restart|status>\n  systemctl status",
        "curl" => "NOMBRE\n  curl - cliente HTTP local contra servicios de la VM\n\nSINOPSIS\n  curl [-I] http://localhost",
        "pkg" => "NOMBRE\n  pkg - gestor de paquetes virtuales\n\nSINOPSIS\n  pkg <list|install|remove> [paquete]",
        _ => {
            if let Some((_, usage, desc)) = COMMAND_LIST.iter().find(|(c, _, _)| *c == cmd) {
                return Some(format!("NOMBRE\n  {cmd} - {desc}\n\nSINOPSIS\n  {usage}"));
            }
            return None;
        }
    };
    Some(page.to_string())
}
