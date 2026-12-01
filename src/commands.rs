use crate::parser::{parse_pipeline, split_chain, Pipeline, RawChainItem, Separator, SimpleCommand};
use crate::reversing::{
    find_cyclic_offset, format_checksec, format_file_info, format_objdump, format_readelf,
    format_rop_gadgets, format_strings, format_xxd, generate_cyclic, parse_elf_profile,
};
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
    ("chmod", "chmod <modo|+x> <ruta>", "Modifica permisos octales o ejecutables"),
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
    ("cksum", "cksum [archivo]", "Calcula suma de verificación del contenido"),
    ("file", "file <ruta...>", "Identifica el tipo de archivo y cabecera ELF"),
    ("checksec", "checksec <binario>", "Analiza mitigaciones ELF (RELRO, Canary, NX, PIE, CET)"),
    ("readelf", "readelf [-h|-l|-S|-s|-a] <binario>", "Inspecciona cabeceras, segmentos, secciones y símbolos ELF"),
    ("objdump", "objdump [-d] <binario>", "Desensambla la sección .text del binario"),
    ("strings", "strings [-n N] <archivo>", "Extrae cadenas ASCII imprimibles del archivo"),
    ("xxd", "xxd [archivo]", "Volcado hexadecimal y ASCII byte a byte"),
    ("ropgadget", "ropgadget <binario>", "Busca gadgets ROP ejecutables en .text"),
    ("cyclic", "cyclic <N> | cyclic -l <patron>", "Genera patrón De Bruijn o calcula offset"),
    ("gdb", "gdb <binario> [vmmap|regs|stack|heap|disass]", "Depurador binario estilo pwndbg"),
    ("pwn", "pwn <binario> <entrada>", "Ejecuta binario de laboratorio con entrada controlada"),
    ("strace", "strace <comando...>", "Traza llamadas al sistema emitidas por un comando"),
    ("ebpf", "ebpf <list|stat|attach|detach>", "Inspecciona sondas eBPF del kernel en vivo"),
    ("lsmod", "lsmod", "Lista los módulos cargados en el kernel"),
    ("modinfo", "modinfo <modulo|ruta.ko>", "Muestra metadatos de un módulo del kernel"),
    ("insmod", "insmod <ruta.ko>", "Carga un módulo .ko en el kernel virtual"),
    ("rmmod", "rmmod <modulo>", "Descarga un módulo cargado del kernel"),
    ("capsh", "capsh", "Muestra capacidades POSIX del proceso actual"),
    ("sysctl", "sysctl [-a | clave | clave=valor]", "Lee o ajusta parámetros del kernel (ASLR, etc.)"),
    ("seccomp", "seccomp", "Muestra perfil de filtrado de syscalls Seccomp-BPF"),
    ("lsm", "lsm", "Muestra módulos de seguridad del kernel (Landlock/BPF)"),
    ("cc", "cc <archivo.c> [-fno-stack-protector] [-no-pie] [-o out]", "Compila código C en binario ELF virtual"),
    ("rustc", "rustc <archivo.rs> [-o out]", "Compila código Rust en binario ejecutable"),
    ("python3", "python3 [-c codigo | script.py]", "Evalúa expresiones Python / Pwntools (p64, * )"),
    ("git", "git <init|status|add|commit|log>", "Control de versiones Git dentro del VFS"),
    ("sh", "sh <script.sh>", "Ejecuta un script de shell guardado en el VFS"),
    ("ps", "ps [aux]", "Lista los procesos en ejecución dentro de la VM"),
    ("kill", "kill [-9] <pid>", "Envía señal de terminación a un proceso"),
    ("service", "service <nombre> <start|stop|restart|status>", "Controla demonios del sistema"),
    ("systemctl", "systemctl <status|start|stop|restart> [unidad]", "Administra unidades systemd virtuales"),
    ("dmesg", "dmesg", "Muestra el búfer de mensajes del kernel"),
    ("free", "free [-h]", "Muestra la memoria RAM virtual usada y disponible"),
    ("ss", "ss", "Muestra puertos TCP escuchando en la VM"),
    ("machines", "machines", "Lista los nodos virtuales del laboratorio (10.0.2.0/24)"),
    ("nmap", "nmap <host|subred>", "Escanea puertos y servicios en la red de laboratorio"),
    ("nc", "nc <host> <puerto> [entrada]", "Conecta a un servicio TCP del laboratorio virtual"),
    ("ssh", "ssh <usuario@host>", "Inicia sesión remota sobre un nodo del laboratorio"),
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
pub struct EbpfProbe {
    pub id: u32,
    pub hook: String,
    pub name: String,
    pub attached: bool,
    pub hits: u64,
}

#[derive(Debug, Clone)]
pub struct KernelModule {
    pub name: String,
    pub size: usize,
    pub used_by: usize,
    pub path: String,
    pub description: String,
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
    pub modules: Vec<KernelModule>,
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
    pub modules: Vec<KernelModule>,
    pub dmesg: Vec<String>,
    pub packages: BTreeSet<String>,
    pub snapshots: BTreeMap<String, Snapshot>,
    pub sysctl: BTreeMap<String, String>,
    pub ebpf_probes: Vec<EbpfProbe>,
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

        let mut sysctl = BTreeMap::new();
        sysctl.insert("kernel.randomize_va_space".into(), "2".into());
        sysctl.insert("kernel.kptr_restrict".into(), "1".into());
        sysctl.insert("kernel.unprivileged_bpf_disabled".into(), "0".into());
        sysctl.insert("kernel.io_uring_disabled".into(), "0".into());
        sysctl.insert("vm.swappiness".into(), "10".into());
        sysctl.insert("net.ipv4.ip_forward".into(), "0".into());

        let ebpf_probes = vec![
            EbpfProbe {
                id: 1,
                hook: "kprobe/sys_execve".into(),
                name: "trace_exec".into(),
                attached: true,
                hits: 14,
            },
            EbpfProbe {
                id: 2,
                hook: "tp/syscalls/sys_enter_openat".into(),
                name: "audit_open".into(),
                attached: true,
                hits: 32,
            },
            EbpfProbe {
                id: 3,
                hook: "xdp/eth0".into(),
                name: "xdp_drop_bogons".into(),
                attached: true,
                hits: 8,
            },
        ];

        let modules = vec![
            KernelModule {
                name: "kvm_wasm".into(),
                size: 98_304,
                used_by: 1,
                path: "(built-in)".into(),
                description: "Hipervisor virtual QEMU-WASM Q35".into(),
            },
            KernelModule {
                name: "ebpf_trace".into(),
                size: 49_152,
                used_by: 3,
                path: "(built-in)".into(),
                description: "Subsistema de trazado eBPF kprobe/xdp".into(),
            },
            KernelModule {
                name: "landlock_lsm".into(),
                size: 32_768,
                used_by: 1,
                path: "(built-in)".into(),
                description: "Módulo de aislamiento Landlock LSM v5".into(),
            },
        ];

        let dmesg = Self::initial_boot_log();
        let packages = ["coreutils", "wasm-sh", "openssh", "nano", "curl", "gdb", "rustc"]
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
            modules,
            dmesg,
            packages,
            snapshots: BTreeMap::new(),
            sysctl,
            ebpf_probes,
            next_pid: 300,
            pending_editor_path: None,
            pending_reboot: false,
            total_ram_kb: 262_144,
        }
    }

    pub fn initial_boot_log() -> Vec<String> {
        vec![
            "[    0.000000] Linux version 6.12.0-wasm64-ebpf (rustc@wasm-vm) (wasm-bindgen 0.2)".into(),
            "[    0.004120] QEMU: Virtual Machine Q35-WASM (1 vCPU, 256MB RAM, CET/ASLR)".into(),
            "[    0.011890] Memory: 249856K/262144K available (virtual heap)".into(),
            "[    0.025400] VFS: Mounted root (tmpfs-wasm) read-write on /".into(),
            "[    0.036500] LSM: Landlock & Seccomp-BPF initialized".into(),
            "[    0.041010] bpf: Loaded 3 eBPF probes (sys_execve, openat, xdp/eth0)".into(),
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

    pub fn aslr_enabled(&self) -> bool {
        self.sysctl
            .get("kernel.randomize_va_space")
            .map(String::as_str)
            != Some("0")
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
            modules: self.modules.clone(),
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
        self.modules = snap.modules;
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
            for probe in &mut self.ebpf_probes {
                if probe.attached && probe.name == "trace_exec" {
                    probe.hits += 1;
                }
            }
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
                "Linux version 6.12.0-wasm64-ebpf (rustc@wasm-vm) (wasm-bindgen 0.2.100) #1 SMP".into(),
            ),
            "/proc/cpuinfo" => Some(
                "processor\t: 0\nvendor_id\t: QEMU-WASM\nmodel name\t: WebAssembly Virtual CPU @ 3.20GHz\ncpu cores\t: 1\nflags\t\t: wasm32 simd128 bulk-memory cet ibt\n".into(),
            ),
            "/proc/meminfo" => {
                let used_kb =
                    self.processes.iter().map(|p| p.mem_kb).sum::<usize>() + (bytes / 1024);
                let free_kb = self.total_ram_kb.saturating_sub(used_kb);
                Some(format!(
                    "MemTotal:       {:>8} kB\nMemFree:        {:>8} kB\nMemAvailable:   {:>8} kB\nCached:         {:>8} kB\n",
                    self.total_ram_kb, free_kb, free_kb + 4096, bytes / 1024
                ))
            }
            "/proc/uptime" => Some(format!(
                "{:.2} {:.2}\n",
                self.vfs.tick as f64 * 1.4,
                self.vfs.tick as f64 * 1.1
            )),
            "/proc/modules" => {
                let out = self
                    .modules
                    .iter()
                    .map(|m| format!("{} {} {} - Live 0xffffffffc0000000", m.name, m.size, m.used_by))
                    .collect::<Vec<_>>()
                    .join("\n");
                Some(out)
            }
            "/proc/kallsyms" => {
                let exposed = self.current_user() == "root"
                    || self.sysctl.get("kernel.kptr_restrict").map(String::as_str) == Some("0");
                let addr = |real: &str| if exposed { real } else { "0000000000000000" };
                let mut lines = vec![
                    format!("{} T _text", addr("ffffffff81000000")),
                    format!("{} T sys_call_table", addr("ffffffff81800280")),
                    format!("{} T commit_creds", addr("ffffffff81094510")),
                    format!("{} T prepare_kernel_cred", addr("ffffffff81094200")),
                    format!("{} T bpf_prog_run", addr("ffffffff811b2040")),
                ];
                if self.modules.iter().any(|m| m.name == "kvuln") {
                    lines.push(format!("{} t kvuln_ioctl\t[kvuln]", addr("ffffffffc0001080")));
                }
                if self.modules.iter().any(|m| m.name == "ebpf_guard") {
                    lines.push(format!("{} t ebpf_lsm_hook\t[ebpf_guard]", addr("ffffffffc0004000")));
                }
                Some(lines.join("\n"))
            }
            "/proc/slabinfo" => Some(
                "slabinfo - version: 2.1\n# name            <active_objs> <num_objs> <objsize>\nkmalloc-64            320    384     64\nkmalloc-128           192    256    128\ncred_jar              144    192    192\ntask_struct            24     32   4096\n".into(),
            ),
            "/proc/cmdline" => Some(
                "BOOT_IMAGE=/vmlinuz-6.12.0-wasm64 root=/dev/virtio0 rw quiet kaslr pti=on\n".into(),
            ),
            _ => None,
        }
    }

    fn read_raw_input_or_files(
        &mut self,
        paths: &[String],
        stdin: Option<&str>,
    ) -> Result<Vec<u8>, (i32, String)> {
        if paths.is_empty() {
            return Ok(stdin.unwrap_or("").as_bytes().to_vec());
        }
        let mut out = Vec::new();
        for (idx, raw) in paths.iter().enumerate() {
            for probe in &mut self.ebpf_probes {
                if probe.attached && probe.name == "audit_open" {
                    probe.hits += 1;
                }
            }
            let path = self
                .vfs
                .resolve(&self.cwd, self.home(), raw)
                .map_err(|e| (1, e))?;
            if let Some(proc_content) = self.read_virtual_proc(&path) {
                if idx > 0 {
                    out.push(b'\n');
                }
                out.extend_from_slice(proc_content.as_bytes());
                continue;
            }
            match self.vfs.nodes.get(&path) {
                Some(node) if node.is_dir() => return Err((1, format!("Es un directorio: {path}"))),
                Some(node) => {
                    if idx > 0 {
                        out.push(b'\n');
                    }
                    out.extend_from_slice(node.as_bytes());
                }
                None => return Err((1, format!("No existe el archivo: {path}"))),
            }
        }
        Ok(out)
    }

    fn read_input_or_files(
        &mut self,
        paths: &[String],
        stdin: Option<&str>,
    ) -> Result<String, (i32, String)> {
        let bytes = self.read_raw_input_or_files(paths, stdin)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn execute_simple(
        &mut self,
        cmd: &SimpleCommand,
        stdin: Option<&str>,
    ) -> Result<String, (i32, String)> {
        let Some((name, args)) = cmd.args.split_first() else {
            return Ok(String::new());
        };

        if name.starts_with("./") || name.starts_with('/') {
            let script_path = self
                .vfs
                .resolve(&self.cwd, self.home(), name)
                .map_err(|e| (1, e))?;
            if let Some(node) = self.vfs.nodes.get(&script_path) {
                if !node.is_dir() && (node.mode & 0o111 != 0) {
                    if node.as_bytes().starts_with(b"\x7fELF") {
                        return Ok(format!(
                            "[WasmOS ELF Loader] Binario ELF: {script_path} (usa 'checksec {script_path}', 'readelf -h {script_path}', 'gdb {script_path}' o 'pwn {script_path} <entrada>')"
                        ));
                    }
                    return self.run_script(&script_path);
                }
                if !node.is_dir() {
                    return Err((
                        126,
                        format!("Permiso denegado: {script_path} (usa chmod +x / 755)"),
                    ));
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
                    lines.push(format!("{usage:<52} {desc}"));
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
            "df" => self.cmd_df(),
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
                    self.vfs.require_dir(parent_of(&path)).map_err(|e| (1, e))?;
                    if self.vfs.nodes.get(&path).is_some_and(crate::vfs::Node::is_dir) {
                        return Err((1, format!("Es un directorio: {path}")));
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
            "file" => self.cmd_file(args),
            "checksec" => self.cmd_checksec(args),
            "readelf" => self.cmd_readelf(args),
            "objdump" => self.cmd_objdump(args),
            "strings" => self.cmd_strings(args, stdin),
            "xxd" | "hexdump" => self.cmd_xxd(args, stdin),
            "ropgadget" => self.cmd_ropgadget(args),
            "cyclic" => self.cmd_cyclic(args),
            "gdb" | "pwndbg" => self.cmd_gdb(args),
            "pwn" => self.cmd_pwn(args),
            "strace" => self.cmd_strace(args),
            "ebpf" => self.cmd_ebpf(args),
            "lsmod" => self.cmd_lsmod(),
            "modinfo" => self.cmd_modinfo(args),
            "insmod" => self.cmd_insmod(args),
            "rmmod" => self.cmd_rmmod(args),
            "capsh" => self.cmd_capsh(),
            "sysctl" => self.cmd_sysctl(args),
            "seccomp" => Ok("Seccomp-BPF: SECCOMP_MODE_FILTER (activo)\nSyscalls permitidas: read, write, openat, close, mmap, execve, exit_group\nSyscalls bloqueadas: ptrace_raw, kexec_load, init_module".into()),
            "lsm" => Ok("LSM activos: capability, landlock (v5), bpf, yama (ptrace_scope=1)".into()),
            "cc" | "gcc" => self.cmd_cc(args),
            "rustc" => self.cmd_rustc(args),
            "python3" => self.cmd_python3(args),
            "git" => self.cmd_git(args),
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
            "service" => {
                if args.len() != 2 {
                    return Err((2, "Uso: service <nombre> <start|stop|restart|status>".into()));
                }
                self.control_service(&args[0], &args[1])
            }
            "systemctl" => self.cmd_systemctl(args),
            "dmesg" => Ok(self.dmesg.join("\n")),
            "free" => self.cmd_free(args),
            "ss" | "netstat" => self.cmd_ss(),
            "machines" | "lab" => self.cmd_machines(),
            "nmap" => self.cmd_nmap(args),
            "nc" => self.cmd_nc(args),
            "ssh" => self.cmd_ssh(args),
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
            "env" => Ok(self
                .env
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("\n")),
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
                if args.len() != 1 || self.aliases.remove(&args[0]).is_none() {
                    return Err((1, "Uso: unalias <nombre>".into()));
                }
                Ok(String::new())
            }
            "history" => Ok(self
                .history
                .iter()
                .enumerate()
                .map(|(i, c)| format!("{:>4}  {c}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")),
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
                    Ok("WasmOS wasm-vm 6.12.0-wasm64-ebpf #1 SMP QEMU-WASM wasm32/x86_64 Rust".into())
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

    fn load_elf(&self, raw: &str) -> Result<(String, crate::reversing::ElfProfile), (i32, String)> {
        let path = self
            .vfs
            .resolve(&self.cwd, self.home(), raw)
            .map_err(|e| (1, e))?;
        let node = self
            .vfs
            .nodes
            .get(&path)
            .ok_or_else(|| (1, format!("No existe el binario: {path}")))?;
        if node.is_dir() {
            return Err((1, format!("Es un directorio: {path}")));
        }
        let profile = parse_elf_profile(&path, node.as_bytes())
            .ok_or_else(|| (1, format!("No es un binario ELF válido: {path}")))?;
        Ok((path, profile))
    }

    fn cmd_file(&self, args: &[String]) -> Result<String, (i32, String)> {
        if args.is_empty() {
            return Err((2, "Uso: file <ruta...>".into()));
        }
        let mut lines = Vec::new();
        for raw in args {
            let path = self.vfs.resolve(&self.cwd, self.home(), raw).map_err(|e| (1, e))?;
            if let Some(proc_content) = self.read_virtual_proc(&path) {
                lines.push(format!("{path}: virtual /proc data ({} bytes)", proc_content.len()));
                continue;
            }
            let node = self.vfs.nodes.get(&path).ok_or_else(|| (1, format!("No existe: {path}")))?;
            if node.is_dir() {
                lines.push(format!("{path}: directory"));
            } else {
                lines.push(format_file_info(&path, node.as_bytes()));
            }
        }
        Ok(lines.join("\n"))
    }

    fn cmd_checksec(&self, args: &[String]) -> Result<String, (i32, String)> {
        let raw = args.first().ok_or_else(|| (2, "Uso: checksec <binario>".into()))?;
        let (path, profile) = self.load_elf(raw)?;
        Ok(format_checksec(&path, &profile))
    }

    fn cmd_readelf(&self, args: &[String]) -> Result<String, (i32, String)> {
        let mut mode = "s";
        let mut target = None;
        for arg in args {
            match arg.as_str() {
                "-h" => mode = "h",
                "-l" => mode = "l",
                "-S" => mode = "S",
                "-s" => mode = "s",
                "-a" => mode = "a",
                s if s.starts_with('-') => return Err((2, format!("Opción inválida en readelf: {s}"))),
                s => target = Some(s),
            }
        }
        let raw = target.ok_or_else(|| (2, "Uso: readelf [-h|-l|-S|-s|-a] <binario>".into()))?;
        let (_, profile) = self.load_elf(raw)?;
        if mode == "a" {
            Ok([
                format_readelf(&profile, "h"),
                format_readelf(&profile, "l"),
                format_readelf(&profile, "S"),
                format_readelf(&profile, "s"),
            ]
            .join("\n\n"))
        } else {
            Ok(format_readelf(&profile, mode))
        }
    }

    fn cmd_objdump(&self, args: &[String]) -> Result<String, (i32, String)> {
        let raw = args
            .iter()
            .find(|a| !a.starts_with('-'))
            .ok_or_else(|| (2, "Uso: objdump [-d] <binario>".into()))?;
        let (_, profile) = self.load_elf(raw)?;
        Ok(format_objdump(&profile))
    }

    fn cmd_strings(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut min_len = 4usize;
        let mut files = Vec::new();
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-n" {
                let v = args.get(i + 1).ok_or_else(|| (2, "Falta N después de -n".into()))?;
                min_len = v.parse::<usize>().map_err(|_| (2, "Número inválido".into()))?;
                i += 2;
            } else {
                files.push(args[i].clone());
                i += 1;
            }
        }
        let bytes = self.read_raw_input_or_files(&files, stdin)?;
        Ok(format_strings(&bytes, min_len))
    }

    fn cmd_xxd(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let files: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
        let bytes = self.read_raw_input_or_files(&files, stdin)?;
        Ok(format_xxd(&bytes))
    }

    fn cmd_ropgadget(&self, args: &[String]) -> Result<String, (i32, String)> {
        let raw = args
            .iter()
            .find(|a| !a.starts_with('-'))
            .ok_or_else(|| (2, "Uso: ropgadget <binario>".into()))?;
        let (_, profile) = self.load_elf(raw)?;
        Ok(format_rop_gadgets(&profile))
    }

    fn cmd_cyclic(&self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() == 2 && args[0] == "-l" {
            return match find_cyclic_offset(&args[1]) {
                Some(off) => Ok(format!("Patrón '{}' encontrado en el offset: {off}", args[1])),
                None => Err((1, format!("Patrón '{}' no encontrado en el ciclo", args[1]))),
            };
        }
        let len = args
            .first()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&n| n > 0 && n <= 2048)
            .ok_or_else(|| (2, "Uso: cyclic <N (1..2048)> | cyclic -l <patron>".into()))?;
        Ok(generate_cyclic(len))
    }

    fn cmd_gdb(&self, args: &[String]) -> Result<String, (i32, String)> {
        let raw = args
            .iter()
            .find(|a| !a.starts_with('-') && !matches!(a.as_str(), "vmmap" | "regs" | "stack" | "heap" | "disass"))
            .ok_or_else(|| (2, "Uso: gdb <binario> [vmmap|regs|stack|heap|disass]".into()))?;
        let (path, profile) = self.load_elf(raw)?;
        let sub = args.iter().find(|a| matches!(a.as_str(), "vmmap" | "regs" | "stack" | "heap" | "disass")).map(String::as_str).unwrap_or("regs");
        let aslr = self.aslr_enabled();
        match sub {
            "vmmap" => {
                let text_base = if profile.pie { if aslr { "0x555555554000" } else { "0x555555554000 (ASLR OFF)" } } else { "0x000000400000" };
                let libc_base = if aslr { "0x7ffff7d90000" } else { "0x7ffff7d80000 (ASLR OFF)" };
                let stack_perm = if profile.nx { "rw-p" } else { "rwxp (NX OFF)" };
                Ok(format!(
                    "LEGEND: STACK | HEAP | CODE | DATA\nStart              End                Perm  File\n{text_base}     0x000000403000     r-xp  {path}\n0x000000604000     0x000000625000     rw-p  [heap]\n{libc_base}     0x7ffff7f40000     r-xp  /lib/x86_64-linux-gnu/libc.so.6\n0x7ffffffde000     0x7ffffffff000     {stack_perm}  [stack]"
                ))
            }
            "stack" => Ok(
                "00:0000│ rsp  0x7fffffffe100 ◂— 'aaaaaaaabaaaaaaacaaaaaaadaaaaaaa'\n01:0008│      0x7fffffffe108 ◂— 0x00007fffffffe210\n08:0040│ rbp  0x7fffffffe140 ◂— 0x00007fffffffe160\n09:0048│      0x7fffffffe148 —▸ 0x000000000040117f (main+9) ◂— mov eax, 0"
                    .into(),
            ),
            "heap" => Ok(
                "Arena: main_arena @ 0x7ffff7f1ac80 (glibc 2.40 safe-linking)\nTop chunk: 0x000000605290 [size: 0x1fd70]\ntcachebins [0x50]: 0x605010 -> 0x605060 (count=2)\nfastbins   [0x20]: vacío\nunsorted   [all]:  vacío"
                    .into(),
            ),
            "disass" => Ok(format_objdump(&profile)),
            _ => Ok(format!(
                "pwndbg> target: {path} (ASLR: {})\n RAX  0x0\n RBX  0x401050\n RCX  0x7ffff7e1a200\n RDX  0x0\n RDI  0x7fffffffe100\n RSI  0x7fffffffe228\n RBP  0x7fffffffe140\n RSP  0x7fffffffe100\n RIP  {}\n EFLAGS 0x246 [ PF ZF IF ]",
                if aslr { "ON" } else { "OFF" },
                profile.entry
            )),
        }
    }

    fn cmd_pwn(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() < 2 {
            return Err((2, "Uso: pwn <binario> <entrada> (ej. pwn /opt/ctf/vuln_stack A*72+0x00401196)".into()));
        }
        let (path, profile) = self.load_elf(&args[0])?;
        let input_spec = args[1..].join("");

        if profile.is_real {
            return Ok(format!(
                "[*] Inspección de ejecución simulada sobre ELF real '{path}':\n    Arquitectura: {} ({}, {})\n    Punto de entrada: {}\n    Mitigaciones: RELRO={} | Canary={} | NX={} | PIE={}\n    Nota: los binarios ELF subidos se evalúan estáticamente mediante checksec, readelf, objdump y ropgadget.",
                profile.arch, profile.class_label, profile.endian_label, profile.entry,
                profile.relro, profile.canary, profile.nx, profile.pie
            ));
        }

        let kind = profile.challenge_kind.as_deref().unwrap_or("");
        if kind == "rop" {
            let (total_len, _) = parse_pwn_payload(&input_spec);
            let has_chain = input_spec.contains("0x40123b")
                && input_spec.contains("0x402040")
                && input_spec.contains("0x401090");
            if total_len >= 40 && has_chain {
                self.log_kernel(&format!("ctf-lab: {path} ROP chain verified"));
                let flag = profile.flag.unwrap_or_else(|| "FLAG{rop_chain_nx_bypass_defcon}".into());
                return Ok(format!(
                    "[*] Ejecutando {path} (NX habilitado)...\n[+] Offset de pila alcanzado en 40 bytes.\n[+] Cadena ROP verificada: pop rdi (0x40123b) -> \"/bin/sh\" (0x402040) -> system@plt (0x401090).\n{flag}"
                ));
            }
            return Err((
                139,
                format!("SIGSEGV en {path}: con NX activo debes construir la cadena ROP completa (offset 40 -> 0x40123b -> 0x402040 -> 0x401090)."),
            ));
        }

        if kind == "fmt" {
            if input_spec.contains("%n") || input_spec.contains("$n") || input_spec.to_ascii_lowercase().contains("overwrite") {
                self.log_kernel(&format!("ctf-lab: {path} format string verification passed"));
                let flag = profile.flag.unwrap_or_else(|| "FLAG{fmt_string_arbitrary_write}".into());
                return Ok(format!(
                    "[*] Auditando entrada en {path}...\n[+] Escritura de formato detectada sobre variable de control.\n{flag}"
                ));
            }
            if input_spec.contains("%p") || input_spec.contains("%x") || input_spec.contains("$p") || input_spec.contains("$x") {
                return Ok(format!(
                    "[*] Salida de printf controlado en {path}:\n0x7fffffffe120 0x401150 0x5555555551a0 0x7ffff7d904b0 0xdeadbeefcafebabe"
                ));
            }
        }

        if kind == "heap" {
            if input_spec.to_ascii_lowercase().contains("tcache") || input_spec.to_ascii_lowercase().contains("uaf") {
                self.log_kernel(&format!("ctf-lab: {path} tcache UAF lab verified"));
                let flag = profile.flag.unwrap_or_else(|| "FLAG{glibc_tcache_uaf_mastered}".into());
                return Ok(format!(
                    "[*] Analizando asignador glibc 2.40 tcache en {path}...\n[+] Referencia colgante (UAF) en chunk 0x50 verificada.\n{flag}"
                ));
            }
        }

        if kind == "kernel" {
            if !self.modules.iter().any(|m| m.name == "kvuln") {
                return Err((1, "El módulo kvuln no está cargado. Ejecuta primero: sudo insmod /opt/kernel/kvuln.ko".into()));
            }
            if input_spec.contains("0x1337") || input_spec.to_ascii_lowercase().contains("ioctl") {
                self.log_kernel("kvuln: ioctl 0x1337 diagnostic challenge completed");
                let flag = profile.flag.unwrap_or_else(|| "FLAG{ring0_kernel_lpe_defcon}".into());
                return Ok(format!(
                    "[*] Comunicando con /dev/kvuln (cmd=0x1337)...\n[+] Flujo de diagnóstico Ring-0 completado.\n{flag}"
                ));
            }
            return Ok("[*] /dev/kvuln listo. Envía parámetro ioctl=0x1337 tras revisar /proc/kallsyms y objdump -d /opt/kernel/kvuln.ko.".into());
        }

        let (total_len, target_addr) = parse_pwn_payload(&input_spec);
        let Some(offset) = profile.overflow_offset else {
            return Ok(format!(
                "[*] Ejecutando {path} con entrada de {total_len} bytes...\n[+] El binario procesó la entrada de forma segura (sin desbordamiento de pila)."
            ));
        };

        if total_len <= offset {
            return Ok(format!(
                "[*] Ejecutando {path} con {total_len} bytes (offset crítico: {offset}).\n[+] Salida normal (exit 0). Prueba incrementar la longitud de entrada."
            ));
        }

        if profile.canary {
            self.log_kernel(&format!("kernel: {path}[998]: stack smashing detected (canary corrupted)"));
            return Err((
                134,
                format!(
                    "*** stack smashing detected ***: {path} terminated (SIGABRT)\n[!] Stack Canary intacto requerido antes del offset {offset}. Recompila con -fno-stack-protector."
                ),
            ));
        }

        if let (Some(addr), Some(win)) = (&target_addr, &profile.win_addr) {
            let norm_addr = addr.trim_start_matches("0x").trim_start_matches('0');
            let norm_win = win.trim_start_matches("0x").trim_start_matches('0');
            if norm_addr.eq_ignore_ascii_case(norm_win) && total_len >= offset + 4 {
                self.log_kernel(&format!("ctf-lab: control flow verified in {path} -> {win}"));
                let flag = profile.flag.unwrap_or_else(|| "FLAG{custom_elf_verified}".into());
                return Ok(format!(
                    "[*] Ejecutando {path}...\n[+] Desbordamiento controlado en offset {offset}.\n[+] Flujo redirigido -> {win} <win>\n{flag}"
                ));
            }
        }

        self.log_kernel(&format!("kernel: {path}[999]: segfault at 0x4141414141414141 ip 0x4141414141414141"));
        Err((
            139,
            format!(
                "SIGSEGV (Segmentation fault) en {path}!\nRSP = 0x7fffffffe148 | RBP = 0x4141414141414141 | RIP = {}\nPista: offset al saved RIP es {offset} bytes.",
                target_addr.unwrap_or_else(|| "0x4141414141414141".into())
            ),
        ))
    }

    fn cmd_strace(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.is_empty() {
            return Err((2, "Uso: strace <comando...>".into()));
        }
        let target_cmd = args.join(" ");
        let bin = &args[0];
        let mut trace = vec![
            format!("execve(\"/bin/{bin}\", [\"{bin}\"], 0x7ffd8a10 /* 9 vars */) = 0"),
            "brk(NULL)                               = 0x555555559000".to_string(),
            "mmap(NULL, 8192, PROT_READ|PROT_WRITE, MAP_PRIVATE|MAP_ANONYMOUS, -1, 0) = 0x7ffff7ff8000".to_string(),
        ];
        if let Some(arg1) = args.get(1) {
            if !arg1.starts_with('-') {
                trace.push(format!("openat(AT_FDCWD, \"{arg1}\", O_RDONLY) = 3"));
            }
        }
        let res = self.execute_simple(
            &SimpleCommand {
                args: args.to_vec(),
                redirect: None,
            },
            None,
        );
        match res {
            Ok(out) => {
                trace.push(format!(
                    "write(1, \"{}\"..., {}) = {}",
                    out.chars().take(24).collect::<String>().replace('\n', "\\n"),
                    out.len(),
                    out.len()
                ));
                trace.push("exit_group(0)                           = ?".into());
                trace.push(format!("+++ exited with 0 ({target_cmd}) +++"));
                Ok(if out.is_empty() {
                    trace.join("\n")
                } else {
                    format!("{out}\n\n{}", trace.join("\n"))
                })
            }
            Err((code, msg)) => {
                trace.push(format!("exit_group({code})                           = ?"));
                Err((code, format!("{msg}\n\n{}", trace.join("\n"))))
            }
        }
    }

    fn cmd_ebpf(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        match args.first().map(String::as_str) {
            Some("list") | Some("stat") | None => {
                let mut lines = vec!["ID  HOOK                           PROGRAM           STATE     HITS".to_string()];
                for p in &self.ebpf_probes {
                    lines.push(format!(
                        "{:<3} {:<30} {:<17} {:<9} {}",
                        p.id,
                        p.hook,
                        p.name,
                        if p.attached { "attached" } else { "detached" },
                        p.hits
                    ));
                }
                Ok(lines.join("\n"))
            }
            Some("attach") | Some("detach") => {
                let action = args[0].as_str();
                let name = args.get(1).ok_or_else(|| (2, format!("Uso: ebpf {action} <programa>")))?;
                let probe = self
                    .ebpf_probes
                    .iter_mut()
                    .find(|p| p.name == *name)
                    .ok_or_else(|| (1, format!("Programa eBPF no encontrado: {name}")))?;
                probe.attached = action == "attach";
                Ok(format!("Sonda eBPF '{name}' {}.", if probe.attached { "adjuntada" } else { "desadjuntada" }))
            }
            _ => Err((2, "Uso: ebpf <list|stat|attach|detach> [programa]".into())),
        }
    }

    fn cmd_sysctl(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.is_empty() || (args.len() == 1 && args[0] == "-a") {
            return Ok(self
                .sysctl
                .iter()
                .map(|(k, v)| format!("{k} = {v}"))
                .collect::<Vec<_>>()
                .join("\n"));
        }
        let arg = &args[0];
        if let Some((k, v)) = arg.split_once('=') {
            if !self.sysctl.contains_key(k) {
                return Err((1, format!("sysctl: clave desconocida '{k}'")));
            }
            self.sysctl.insert(k.to_string(), v.to_string());
            self.log_kernel(&format!("sysctl: {k} ajustado a {v}"));
            Ok(format!("{k} = {v}"))
        } else if let Some(v) = self.sysctl.get(arg) {
            Ok(format!("{arg} = {v}"))
        } else {
            Err((1, format!("sysctl: clave desconocida '{arg}'")))
        }
    }

    fn cmd_cc(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let mut src_file = None;
        let mut out_file = "a.out".to_string();
        let mut pie = true;
        let mut nx = true;
        let mut canary = true;
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "-fno-stack-protector" => canary = false,
                "-no-pie" => pie = false,
                "-z" if args.get(i + 1).map(String::as_str) == Some("execstack") => {
                    nx = false;
                    i += 1;
                }
                "-o" => {
                    out_file = args.get(i + 1).cloned().ok_or_else(|| (2, "Falta nombre después de -o".into()))?;
                    i += 1;
                }
                s if !s.starts_with('-') => src_file = Some(s.to_string()),
                _ => {}
            }
            i += 1;
        }
        let src = src_file.ok_or_else(|| (2, "Uso: cc <archivo.c> [-fno-stack-protector] [-z execstack] [-no-pie] [-o salida]".into()))?;
        let src_path = self.vfs.resolve(&self.cwd, self.home(), &src).map_err(|e| (1, e))?;
        let code = match self.vfs.nodes.get(&src_path).map(|n| &n.kind) {
            Some(NodeKind::File(c)) => c.clone(),
            _ => return Err((1, format!("No existe el fuente: {src_path}"))),
        };
        let out_path = self.vfs.resolve(&self.cwd, self.home(), &out_file).map_err(|e| (1, e))?;
        let has_win = code.contains("win(");
        let elf = format!(
            "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|PIE={}|NX={}|CANARY={}|RELRO={}|ENTRY=0x401050{}|BUF=72]compiled_from_{}\0FLAG{{compiled_custom_elf}}\0",
            u8::from(pie),
            u8::from(nx),
            u8::from(canary),
            if pie { "Full" } else { "Partial" },
            if has_win { "|WIN=0x00401196" } else { "" },
            file_name(&src_path)
        );
        let owner = self.current_user().to_string();
        self.vfs.write_file(out_path.clone(), elf, false, &owner).map_err(|e| (1, e))?;
        if let Some(n) = self.vfs.nodes.get_mut(&out_path) {
            n.mode = 0o755;
        }
        Ok(format!("cc: compilado {src_path} -> {out_path} (ELF64 x86_64)"))
    }

    fn cmd_rustc(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let mut src_file = None;
        let mut out_file = None;
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-o" {
                out_file = Some(args.get(i + 1).cloned().ok_or_else(|| (2, "Falta nombre después de -o".into()))?);
                i += 1;
            } else if !args[i].starts_with('-') {
                src_file = Some(args[i].clone());
            }
            i += 1;
        }
        let src = src_file.ok_or_else(|| (2, "Uso: rustc <archivo.rs> [-o salida]".into()))?;
        let src_path = self.vfs.resolve(&self.cwd, self.home(), &src).map_err(|e| (1, e))?;
        if !self.vfs.nodes.get(&src_path).is_some_and(|n| !n.is_dir()) {
            return Err((1, format!("No existe el fuente Rust: {src_path}")));
        }
        let out_name = out_file.unwrap_or_else(|| file_name(&src_path).trim_end_matches(".rs").to_string());
        let out_path = self.vfs.resolve(&self.cwd, self.home(), &out_name).map_err(|e| (1, e))?;
        let elf = format!(
            "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|PIE=1|NX=1|CANARY=1|RELRO=Full|CET=1|ENTRY=0x1140]rustc_binary_{}\0",
            file_name(&src_path)
        );
        let owner = self.current_user().to_string();
        self.vfs.write_file(out_path.clone(), elf, false, &owner).map_err(|e| (1, e))?;
        if let Some(n) = self.vfs.nodes.get_mut(&out_path) {
            n.mode = 0o755;
        }
        Ok(format!("rustc: compilado {src_path} -> {out_path} (release, CET+PIE)"))
    }

    fn cmd_python3(&self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() >= 2 && args[0] == "-c" {
            return Ok(eval_mini_python(&args[1..].join(" ")));
        }
        let file = args.first().ok_or_else(|| (2, "Uso: python3 -c \"<expr>\" | python3 <script.py>".into()))?;
        let path = self.vfs.resolve(&self.cwd, self.home(), file).map_err(|e| (1, e))?;
        let NodeKind::File(code) = &self.vfs.nodes.get(&path).ok_or_else(|| (1, format!("No existe: {path}")))?.kind else {
            return Err((1, format!("Es un directorio: {path}")));
        };
        let mut out = Vec::new();
        for line in code.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            out.push(eval_mini_python(trimmed));
        }
        Ok(out.join("\n"))
    }

    fn cmd_git(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let sub = args.first().map(String::as_str).unwrap_or("status");
        let git_dir = self.vfs.resolve(&self.cwd, self.home(), ".git").map_err(|e| (1, e))?;
        let owner = self.current_user().to_string();
        match sub {
            "init" => {
                self.vfs.mkdir_p(&self.cwd, self.home(), ".git", &owner).map_err(|e| (1, e))?;
                let _ = self.vfs.write_file(format!("{git_dir}/HEAD"), "ref: refs/heads/main\n".into(), false, &owner);
                let _ = self.vfs.write_file(format!("{git_dir}/log"), String::new(), false, &owner);
                Ok(format!("Repositorio Git vacío inicializado en {git_dir}/"))
            }
            "status" => {
                self.vfs.require_dir(&git_dir).map_err(|_| (128, "fatal: no es un repositorio git".into()))?;
                let entries = self.vfs.children(&self.cwd).len();
                Ok(format!("En la rama main\nDirectorio actual con {entries} entradas bajo control."))
            }
            "add" => {
                self.vfs.require_dir(&git_dir).map_err(|_| (128, "fatal: no es un repositorio git".into()))?;
                Ok("Cambios preparados en el índice (stage).".into())
            }
            "commit" => {
                self.vfs.require_dir(&git_dir).map_err(|_| (128, "fatal: no es un repositorio git".into()))?;
                let msg = args
                    .windows(2)
                    .find(|w| w[0] == "-m")
                    .map(|w| w[1].clone())
                    .unwrap_or_else(|| "commit".into());
                let hash = format!("{:07x}", (self.vfs.tick * 2654435761) & 0xfffffff);
                let _ = self.vfs.write_file(format!("{git_dir}/log"), format!("{hash} {msg}\n"), true, &owner);
                Ok(format!("[main {hash}] {msg}"))
            }
            "log" => {
                self.vfs.require_dir(&git_dir).map_err(|_| (128, "fatal: no es un repositorio git".into()))?;
                match self.vfs.nodes.get(&format!("{git_dir}/log")).map(|n| &n.kind) {
                    Some(NodeKind::File(txt)) if !txt.is_empty() => Ok(txt.clone()),
                    _ => Ok("Sin commits todavía.".into()),
                }
            }
            _ => Err((2, "Uso: git <init|status|add|commit -m msg|log>".into())),
        }
    }

    fn run_script(&mut self, path: &str) -> Result<String, (i32, String)> {
        let content = match self.vfs.nodes.get(path).map(|n| &n.kind) {
            Some(NodeKind::File(text)) => text.clone(),
            Some(NodeKind::Binary(_)) => return Err((1, format!("Archivo binario no ejecutable como script: {path}"))),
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
            let path = self.vfs.resolve(&self.cwd, self.home(), raw).map_err(|e| (1, e))?;
            let node = self.vfs.nodes.get(&path).ok_or_else(|| (1, format!("No existe: {path}")))?;
            if !node.is_dir() {
                sections.push(if long_fmt {
                    format!("{}  {:<6}  {:>6}  {}", node.format_mode(), node.owner, node.byte_len(), file_name(&path))
                } else {
                    file_name(&path).to_string()
                });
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
                let child_path = if path == "/" { format!("/{child_name}") } else { format!("{path}/{child_name}") };
                if let Some(child_node) = self.vfs.nodes.get(&child_path) {
                    entries.push((child_name.to_string(), child_node));
                }
            }
            let body = if long_fmt {
                entries
                    .iter()
                    .map(|(n, node)| {
                        let display = if node.is_dir() && n != "." && n != ".." { format!("{n}/") } else { n.clone() };
                        format!("{}  {:<6}  {:>6}  {}", node.format_mode(), node.owner, node.byte_len(), display)
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                entries
                    .iter()
                    .map(|(n, node)| if node.is_dir() && n != "." && n != ".." { format!("{n}/") } else { n.clone() })
                    .collect::<Vec<_>>()
                    .join("  ")
            };
            sections.push(if multi { format!("{path}:\n{body}") } else { body });
        }
        Ok(sections.join("\n\n"))
    }

    fn cmd_tree(&self, args: &[String]) -> Result<String, (i32, String)> {
        let mut max_depth: Option<usize> = None;
        let mut target: Option<&str> = None;
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-L" {
                let val = args.get(i + 1).ok_or_else(|| (2, "Uso: tree [-L nivel] [ruta]".into()))?;
                max_depth = Some(val.parse::<usize>().map_err(|_| (2, "Nivel inválido".into()))?);
                i += 2;
            } else if target.is_none() {
                target = Some(&args[i]);
                i += 1;
            } else {
                return Err((2, "Uso: tree [-L nivel] [ruta]".into()));
            }
        }
        let path = self.vfs.resolve(&self.cwd, self.home(), target.unwrap_or(".")).map_err(|e| (1, e))?;
        self.vfs.require_dir(&path).map_err(|e| (1, e))?;
        let mut lines = vec![path.clone()];
        let (mut dirs, mut files) = (0usize, 0usize);
        self.append_tree(&path, "", 0, max_depth, &mut lines, &mut dirs, &mut files);
        lines.push(String::new());
        lines.push(format!("{dirs} directorios, {files} archivos"));
        Ok(lines.join("\n"))
    }

    #[allow(clippy::too_many_arguments)]
    fn append_tree(&self, path: &str, prefix: &str, depth: usize, max_depth: Option<usize>, lines: &mut Vec<String>, dirs: &mut usize, files: &mut usize) {
        if max_depth.is_some_and(|m| depth >= m) { return; }
        let children = self.vfs.children(path);
        let base = path.trim_end_matches('/');
        for (i, name) in children.iter().enumerate() {
            let last = i + 1 == children.len();
            let branch = if last { "└── " } else { "├── " };
            let child = format!("{base}/{name}");
            if self.vfs.nodes.get(&child).is_some_and(crate::vfs::Node::is_dir) {
                *dirs += 1;
                lines.push(format!("{prefix}{branch}{name}/"));
                self.append_tree(&child, &format!("{prefix}{}", if last { "    " } else { "│   " }), depth + 1, max_depth, lines, dirs, files);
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
                "-name" => { name_pat = args.get(i + 1).map(String::as_str); i += 2; }
                "-type" => {
                    let t = args.get(i + 1).map(String::as_str).unwrap_or("");
                    type_filter = match t { "f" => Some('f'), "d" => Some('d'), _ => return Err((2, "Usa -type f o d".into())) };
                    i += 2;
                }
                s if s.starts_with('-') => return Err((2, format!("Opción desconocida: {s}"))),
                s => { root = s; i += 1; }
            }
        }
        let start = self.vfs.resolve(&self.cwd, self.home(), root).map_err(|e| (1, e))?;
        let prefix = if start == "/" { "/".into() } else { format!("{start}/") };
        let matches: Vec<String> = self
            .vfs
            .nodes
            .iter()
            .filter(|(p, n)| {
                (*p == &start || p.starts_with(&prefix))
                    && type_filter.is_none_or(|tf| (tf == 'd') == n.is_dir())
                    && name_pat.is_none_or(|pat| glob_match(pat, file_name(p)))
            })
            .map(|(p, _)| p.clone())
            .collect();
        Ok(matches.join("\n"))
    }

    fn cmd_stat(&self, args: &[String]) -> Result<String, (i32, String)> {
        let raw = args.first().ok_or_else(|| (2, "Uso: stat <ruta>".into()))?;
        let path = self.vfs.resolve(&self.cwd, self.home(), raw).map_err(|e| (1, e))?;
        let node = self.vfs.nodes.get(&path).ok_or_else(|| (1, format!("No existe: {path}")))?;
        Ok(format!(
            "Ruta:       {path}\nTipo:       {}\nPropiet.:   {}\nPermisos:   {} ({:04o})\nTamaño:     {} bytes\nMarca:      tick #{}",
            if node.is_dir() { "directorio" } else { "archivo regular" },
            node.owner,
            node.format_mode(),
            node.mode,
            node.byte_len(),
            node.modified_tick
        ))
    }

    fn cmd_du(&self, args: &[String]) -> Result<String, (i32, String)> {
        let targets: Vec<&str> = if args.is_empty() { vec!["."] } else { args.iter().map(String::as_str).collect() };
        let mut lines = Vec::new();
        for raw in targets {
            let path = self.vfs.resolve(&self.cwd, self.home(), raw).map_err(|e| (1, e))?;
            let bytes = self.vfs.subtree_bytes(&path).map_err(|e| (1, e))?;
            lines.push(format!("{bytes:>8} B  {path}"));
        }
        Ok(lines.join("\n"))
    }

    fn cmd_df(&self) -> Result<String, (i32, String)> {
        let (_, _, used_bytes) = self.vfs.counts();
        let used_kb = (used_bytes / 1024).max(1);
        Ok(format!(
            "S.ficheros     Tamaño  Usado   Disp Uso% Montado en\ntmpfs-wasm        64M   {:>3}K    63M   1% /\nproc               0B     0B     0B   0% /proc\nudev             128M     0B   128M   0% /dev",
            used_kb
        ))
    }

    fn cmd_mkdir(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let parents = args.iter().any(|a| a == "-p");
        let dirs: Vec<&str> = args.iter().filter(|a| !a.starts_with('-')).map(String::as_str).collect();
        if dirs.is_empty() { return Err((2, "Uso: mkdir [-p] <dir...>".into())); }
        let owner = self.current_user().to_string();
        for raw in dirs {
            if parents {
                self.vfs.mkdir_p(&self.cwd, self.home(), raw, &owner).map_err(|e| (1, e))?;
            } else {
                let candidate = raw.trim_end_matches('/');
                let path = self.vfs.resolve(&self.cwd, self.home(), if candidate.is_empty() { raw } else { candidate }).map_err(|e| (1, e))?;
                self.vfs.mkdir_single(path, &owner).map_err(|e| (1, e))?;
            }
        }
        Ok(String::new())
    }

    fn cmd_rmdir(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.is_empty() { return Err((2, "Uso: rmdir <dir...>".into())); }
        for raw in args {
            let path = self.vfs.resolve(&self.cwd, self.home(), raw).map_err(|e| (1, e))?;
            if path == "/" { return Err((1, "No se puede eliminar la raíz '/'".into())); }
            self.vfs.require_dir(&path).map_err(|e| (1, e))?;
            if !self.vfs.children(&path).is_empty() { return Err((1, format!("No está vacío: {path}"))); }
            self.vfs.nodes.remove(&path);
        }
        Ok(String::new())
    }

    fn cmd_cat(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let number_lines = args.iter().any(|a| a == "-n");
        let files: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
        let text = self.read_input_or_files(&files, stdin)?;
        if !number_lines || text.is_empty() { return Ok(text); }
        Ok(text.lines().enumerate().map(|(i, l)| format!("{:>4}  {l}", i + 1)).collect::<Vec<_>>().join("\n"))
    }

    fn cmd_cp(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let recursive = args.iter().any(|a| a == "-r" || a == "-R");
        let paths: Vec<&str> = args.iter().filter(|a| !a.starts_with('-')).map(String::as_str).collect();
        if paths.len() != 2 { return Err((2, "Uso: cp [-r] <origen> <destino>".into())); }
        let src = self.vfs.resolve(&self.cwd, self.home(), paths[0]).map_err(|e| (1, e))?;
        let dst = self.vfs.resolve(&self.cwd, self.home(), paths[1]).map_err(|e| (1, e))?;
        self.vfs.copy_node(&src, &dst, recursive).map_err(|e| (1, e))?;
        Ok(String::new())
    }

    fn cmd_mv(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() != 2 { return Err((2, "Uso: mv <origen> <destino>".into())); }
        let src = self.vfs.resolve(&self.cwd, self.home(), &args[0]).map_err(|e| (1, e))?;
        if src == "/" || self.cwd == src || self.cwd.starts_with(&format!("{src}/")) {
            return Err((1, "No se puede mover esa ruta".into()));
        }
        let dst = self.vfs.resolve(&self.cwd, self.home(), &args[1]).map_err(|e| (1, e))?;
        self.vfs.copy_node(&src, &dst, true).map_err(|e| (1, e))?;
        self.vfs.remove_subtree(&src, true).map_err(|e| (1, e))?;
        Ok(String::new())
    }

    fn cmd_rm(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let recursive = args.iter().any(|a| a.starts_with('-') && (a.contains('r') || a.contains('R')));
        let force = args.iter().any(|a| a.starts_with('-') && a.contains('f'));
        let targets: Vec<&str> = args.iter().filter(|a| !a.starts_with('-')).map(String::as_str).collect();
        if targets.is_empty() { return Err((2, "Uso: rm [-r] [-f] <ruta...>".into())); }
        for raw in targets {
            let Ok(path) = self.vfs.resolve(&self.cwd, self.home(), raw) else {
                if force { continue; }
                return Err((1, format!("No existe: {raw}")));
            };
            if self.cwd == path || self.cwd.starts_with(&format!("{path}/")) {
                return Err((1, "No se puede eliminar el directorio actual".into()));
            }
            if let Err(e) = self.vfs.remove_subtree(&path, recursive) {
                if force && !self.vfs.nodes.contains_key(&path) { continue; }
                return Err((1, e));
            }
        }
        Ok(String::new())
    }

    fn cmd_chmod(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() != 2 { return Err((2, "Uso: chmod <modo|+x> <ruta>".into())); }
        let path = self.vfs.resolve(&self.cwd, self.home(), &args[1]).map_err(|e| (1, e))?;
        let cur = self.vfs.nodes.get(&path).map(|n| n.mode).ok_or_else(|| (1, format!("No existe: {path}")))?;
        let new_mode = match args[0].as_str() {
            "+x" => cur | 0o111,
            "-x" => cur & !0o111,
            m => u16::from_str_radix(m, 8).ok().filter(|v| *v <= 0o777).ok_or_else(|| (2, "Modo inválido".into()))?,
        };
        let n = self.vfs.nodes.get_mut(&path).unwrap();
        n.mode = new_mode;
        n.modified_tick = self.vfs.next_tick();
        Ok(String::new())
    }

    fn cmd_tee(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let append = args.iter().any(|a| a == "-a");
        let raw = args.iter().find(|a| !a.starts_with('-')).ok_or_else(|| (2, "Uso: tee [-a] <archivo>".into()))?;
        let path = self.vfs.resolve(&self.cwd, self.home(), raw).map_err(|e| (1, e))?;
        let text = stdin.unwrap_or("").to_string();
        let owner = self.current_user().to_string();
        self.vfs.write_file(path, text.clone(), append, &owner).map_err(|e| (1, e))?;
        Ok(text)
    }

    fn cmd_grep(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let ignore_case = args.iter().any(|a| a.starts_with('-') && a.contains('i'));
        let line_numbers = args.iter().any(|a| a.starts_with('-') && a.contains('n'));
        let invert = args.iter().any(|a| a.starts_with('-') && a.contains('v'));
        let pos: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
        if pos.is_empty() { return Err((2, "Uso: grep [-i] [-n] [-v] <patron> [archivo...]".into())); }
        let pat = if ignore_case { pos[0].to_lowercase() } else { pos[0].clone() };
        let text = self.read_input_or_files(&pos[1..], stdin)?;
        let out: Vec<String> = text
            .lines()
            .enumerate()
            .filter(|(_, l)| (if ignore_case { l.to_lowercase() } else { (*l).to_string() }).contains(&pat) ^ invert)
            .map(|(i, l)| if line_numbers { format!("{}:{l}", i + 1) } else { l.to_string() })
            .collect();
        Ok(out.join("\n"))
    }

    fn cmd_head_tail(&mut self, args: &[String], stdin: Option<&str>, is_head: bool) -> Result<String, (i32, String)> {
        let mut count = 10usize;
        let mut files = Vec::new();
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-n" {
                count = args.get(i + 1).and_then(|v| v.parse().ok()).ok_or_else(|| (2, "Uso: -n <N>".into()))?;
                i += 2;
            } else {
                files.push(args[i].clone());
                i += 1;
            }
        }
        let text = self.read_input_or_files(&files, stdin)?;
        let lines: Vec<&str> = text.lines().collect();
        Ok(if is_head { &lines[..count.min(lines.len())] } else { &lines[lines.len().saturating_sub(count)..] }.join("\n"))
    }

    fn cmd_wc(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut show_l = args.iter().any(|a| a.starts_with('-') && a.contains('l'));
        let mut show_w = args.iter().any(|a| a.starts_with('-') && a.contains('w'));
        let mut show_c = args.iter().any(|a| a.starts_with('-') && a.contains('c'));
        if !show_l && !show_w && !show_c { show_l = true; show_w = true; show_c = true; }
        let files: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
        let text = self.read_input_or_files(&files, stdin)?;
        let mut parts = Vec::new();
        if show_l { parts.push(text.lines().count().to_string()); }
        if show_w { parts.push(text.split_whitespace().count().to_string()); }
        if show_c { parts.push(text.len().to_string()); }
        Ok(parts.join("  "))
    }

    fn cmd_sort(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let rev = args.iter().any(|a| a.starts_with('-') && a.contains('r'));
        let uniq = args.iter().any(|a| a.starts_with('-') && a.contains('u'));
        let files: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
        let text = self.read_input_or_files(&files, stdin)?;
        let mut lines: Vec<&str> = text.lines().collect();
        lines.sort();
        if rev { lines.reverse(); }
        if uniq {
            let mut seen = BTreeSet::new();
            lines.retain(|l| seen.insert(*l));
        }
        Ok(lines.join("\n"))
    }

    fn cmd_uniq(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let text = self.read_input_or_files(args, stdin)?;
        let mut out: Vec<&str> = Vec::new();
        for l in text.lines() { if out.last().copied() != Some(l) { out.push(l); } }
        Ok(out.join("\n"))
    }

    fn cmd_cut(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let mut delim = '\t';
        let mut field = None;
        let mut files = Vec::new();
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "-d" => { delim = args.get(i + 1).and_then(|s| s.chars().next()).unwrap_or('\t'); i += 2; }
                "-f" => { field = args.get(i + 1).and_then(|s| s.parse::<usize>().ok()).filter(|n| *n >= 1).map(|n| n - 1); i += 2; }
                s => { files.push(s.to_string()); i += 1; }
            }
        }
        let col = field.ok_or_else(|| (2, "Uso: cut -d <sep> -f <N>".into()))?;
        let text = self.read_input_or_files(&files, stdin)?;
        Ok(text.lines().map(|l| l.split(delim).nth(col).unwrap_or("")).collect::<Vec<_>>().join("\n"))
    }

    fn cmd_tr(&self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        if args.len() != 2 { return Err((2, "Uso: tr <origen> <destino>".into())); }
        let from = expand_tr_set(&args[0]);
        let to = expand_tr_set(&args[1]);
        if to.is_empty() { return Err((2, "Destino vacío".into())); }
        Ok(stdin.unwrap_or("").chars().map(|c| from.iter().position(|&f| f == c).map(|idx| *to.get(idx).unwrap_or(to.last().unwrap())).unwrap_or(c)).collect())
    }

    fn cmd_base64(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let decode = args.iter().any(|a| a == "-d");
        let files: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
        let text = self.read_input_or_files(&files, stdin)?;
        if decode {
            let bytes = base64_decode(text.trim()).map_err(|e| (1, e))?;
            String::from_utf8(bytes).map_err(|_| (1, "No es UTF-8".into()))
        } else {
            Ok(base64_encode(text.as_bytes()))
        }
    }

    fn cmd_cksum(&mut self, args: &[String], stdin: Option<&str>) -> Result<String, (i32, String)> {
        let bytes = self.read_raw_input_or_files(args, stdin)?;
        let mut hash: u64 = 0xcbf29ce484222325;
        for b in &bytes { hash ^= *b as u64; hash = hash.wrapping_mul(0x100000001b3); }
        Ok(format!("{:016x}  {} bytes", hash, bytes.len()))
    }

    fn cmd_ps(&self) -> Result<String, (i32, String)> {
        let mut lines = vec!["  PID USER     STAT  %CPU   MEM(KB) COMMAND".to_string()];
        for p in &self.processes {
            lines.push(format!("{:>5} {:<8} {:<4} {:>5}  {:>7}  {}", p.pid, p.user, p.stat, p.cpu, p.mem_kb, p.command));
        }
        Ok(lines.join("\n"))
    }

    fn cmd_kill(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        let pid = args.iter().find(|a| !a.starts_with('-')).and_then(|s| s.parse::<u32>().ok()).ok_or_else(|| (2, "Uso: kill [-9] <pid>".into()))?;
        let idx = self.processes.iter().position(|p| p.pid == pid).ok_or_else(|| (1, format!("No existe PID {pid}")))?;
        if self.processes[idx].protected { return Err((1, "Proceso protegido del sistema".into())); }
        self.processes.remove(idx);
        for svc in &mut self.services { if svc.pid == Some(pid) { svc.active = false; svc.pid = None; } }
        Ok(String::new())
    }

    fn cmd_systemctl(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if args.is_empty() || (args.len() == 1 && args[0] == "status") {
            let mut lines = vec!["UNIT            LOAD    ACTIVE   SUB      DESCRIPTION".to_string()];
            for s in &self.services {
                lines.push(format!("{:<15} loaded  {:<8} {:<7}  {}", s.name, if s.active { "active" } else { "inactive" }, if s.active { "running" } else { "dead" }, s.description));
            }
            return Ok(lines.join("\n"));
        }
        if args.len() != 2 { return Err((2, "Uso: systemctl <status|start|stop|restart> <unidad>".into())); }
        self.control_service(&args[1], &args[0])
    }

    pub fn control_service(&mut self, name: &str, action: &str) -> Result<String, (i32, String)> {
        let idx = self.services.iter().position(|s| s.name == name).ok_or_else(|| (1, format!("Unidad no encontrada: {name}")))?;
        match action {
            "status" => {
                let s = &self.services[idx];
                Ok(format!("● {name}.service - {}\n   Active: {}", s.description, if s.active { "active (running)" } else { "inactive (dead)" }))
            }
            "start" => {
                if self.services[idx].active { return Ok(format!("{name} ya está en ejecución.")); }
                let pid = self.next_pid;
                self.next_pid += 1;
                let desc = self.services[idx].description.clone();
                self.services[idx].active = true;
                self.services[idx].pid = Some(pid);
                self.processes.push(Process { pid, user: "root".into(), stat: "Ss".into(), cpu: "0.2".into(), mem_kb: 4800, command: format!("/usr/sbin/{name} --daemon"), protected: false });
                self.log_kernel(&format!("systemd[1]: Started {desc} (pid {pid})."));
                Ok(format!("Servicio {name} iniciado (PID {pid})."))
            }
            "stop" => {
                if !self.services[idx].active { return Ok(format!("{name} ya está detenido.")); }
                if let Some(pid) = self.services[idx].pid { self.processes.retain(|p| p.pid != pid); }
                self.services[idx].active = false;
                self.services[idx].pid = None;
                self.log_kernel(&format!("systemd[1]: Stopped {name}.service."));
                Ok(format!("Servicio {name} detenido."))
            }
            "restart" => { let _ = self.control_service(name, "stop")?; self.control_service(name, "start") }
            _ => Err((2, "Acción inválida".into())),
        }
    }

    fn cmd_free(&self, args: &[String]) -> Result<String, (i32, String)> {
        let (_, _, bytes) = self.vfs.counts();
        let used_kb = self.processes.iter().map(|p| p.mem_kb).sum::<usize>() + (bytes / 1024);
        let free_kb = self.total_ram_kb.saturating_sub(used_kb);
        if args.iter().any(|a| a == "-h") {
            Ok(format!("               total        used        free\nMem:           256Mi       {:>4}Mi       {:>4}Mi", used_kb / 1024, free_kb / 1024))
        } else {
            Ok(format!("               total        used        free\nMem:       {:>9}   {:>9}   {:>9}", self.total_ram_kb, used_kb, free_kb))
        }
    }

    fn cmd_ss(&self) -> Result<String, (i32, String)> {
        let mut lines = vec!["Netid  State   Local Address:Port   Process".to_string()];
        for s in &self.services {
            if s.active { if let Some(port) = s.port { lines.push(format!("tcp    LISTEN  0.0.0.0:{:<11}  users:((\"{}\",pid={}))", port, s.name, s.pid.unwrap_or(1))); } }
        }
        Ok(lines.join("\n"))
    }

    fn cmd_ping(&self, args: &[String]) -> Result<String, (i32, String)> {
        let mut count = 3usize;
        let mut host = None;
        let mut i = 0;
        while i < args.len() {
            if args[i] == "-c" { count = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(3).min(10); i += 2; }
            else { host = Some(args[i].as_str()); i += 1; }
        }
        let target = host.ok_or_else(|| (2, "Uso: ping [-c N] <host>".into()))?;
        let ip = match target {
            "localhost" | "127.0.0.1" | "wasm-vm" => "127.0.0.1",
            "gateway" | "gateway.qemu" | "10.0.2.2" => "10.0.2.2",
            "eth0" | "eth0.local" | "10.0.2.15" => "10.0.2.15",
            "dc-node01.ctf" | "10.0.2.20" => "10.0.2.20",
            "kern-box02.ctf" | "10.0.2.30" => "10.0.2.30",
            "heap-srv03.ctf" | "10.0.2.40" => "10.0.2.40",
            _ => return Err((1, format!("ping: {target}: Host inalcanzable"))),
        };
        let mut lines = vec![format!("PING {target} ({ip}) 56(84) bytes of data.")];
        for seq in 1..=count { lines.push(format!("64 bytes from {ip}: icmp_seq={seq} ttl=64 time={:.2} ms", 0.14 + (seq as f64) * 0.03)); }
        lines.push(format!("--- {target} ping statistics ---\n{count} packets transmitted, {count} received, 0% packet loss"));
        Ok(lines.join("\n"))
    }

    fn cmd_lsmod(&self) -> Result<String, (i32, String)> {
        let mut lines = vec!["Module                  Size  Used by  Source".to_string()];
        for m in &self.modules {
            lines.push(format!("{:<22} {:>6}  {:<7}  {}", m.name, m.size, m.used_by, m.path));
        }
        Ok(lines.join("\n"))
    }

    fn cmd_modinfo(&self, args: &[String]) -> Result<String, (i32, String)> {
        let target = args.first().ok_or_else(|| (2, "Uso: modinfo <modulo|ruta.ko>".into()))?;
        if let Some(m) = self.modules.iter().find(|m| m.name == *target || m.path == *target) {
            return Ok(format!(
                "filename:       {}\nname:           {}\ndescription:    {}\nvermagic:       6.12.0-wasm64-ebpf SMP preempt mod_unload\nlicense:        GPL",
                m.path, m.name, m.description
            ));
        }
        let path = self.vfs.resolve(&self.cwd, self.home(), target).map_err(|e| (1, e))?;
        let prof = parse_elf_profile(&path, self.vfs.nodes.get(&path).ok_or_else(|| (1, format!("Módulo no encontrado: {target}")))?.as_bytes());
        if let Some(p) = prof {
            return Ok(format!(
                "filename:       {path}\nname:           {}\nvermagic:       6.12.0-wasm64-ebpf SMP\narch:           {}\nentry:          {}",
                p.name.trim_end_matches(".ko"), p.arch, p.entry
            ));
        }
        Err((1, format!("Módulo no válido: {target}")))
    }

    fn cmd_insmod(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if self.current_user() != "root" {
            return Err((1, "insmod: operación permitida solo para root (usa sudo insmod <ruta.ko>)".into()));
        }
        let raw = args.first().ok_or_else(|| (2, "Uso: insmod <ruta.ko>".into()))?;
        let path = self.vfs.resolve(&self.cwd, self.home(), raw).map_err(|e| (1, e))?;
        let node = self.vfs.nodes.get(&path).ok_or_else(|| (1, format!("No existe el módulo: {path}")))?;
        let prof = parse_elf_profile(&path, node.as_bytes()).ok_or_else(|| (1, format!("Formato .ko ELF inválido: {path}")))?;
        let mod_name = prof.name.trim_end_matches(".ko").to_string();
        if self.modules.iter().any(|m| m.name == mod_name) {
            return Err((1, format!("insmod: el módulo '{mod_name}' ya está cargado")));
        }
        self.modules.push(KernelModule {
            name: mod_name.clone(),
            size: node.byte_len().max(16_384),
            used_by: 0,
            path: path.clone(),
            description: format!("Módulo cargable LKM ({mod_name})"),
        });
        self.log_kernel(&format!("kernel: {mod_name}: module loaded from {path}"));
        Ok(format!("Módulo '{mod_name}' cargado en el kernel."))
    }

    fn cmd_rmmod(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        if self.current_user() != "root" {
            return Err((1, "rmmod: operación permitida solo para root (usa sudo rmmod <modulo>)".into()));
        }
        let name = args.first().ok_or_else(|| (2, "Uso: rmmod <modulo>".into()))?;
        let idx = self.modules.iter().position(|m| m.name == *name).ok_or_else(|| (1, format!("rmmod: '{name}' no está cargado")))?;
        if self.modules[idx].path == "(built-in)" {
            return Err((1, format!("rmmod: '{name}' es un módulo integrado en uso")));
        }
        self.modules.remove(idx);
        self.log_kernel(&format!("kernel: {name}: module unloaded"));
        Ok(format!("Módulo '{name}' descargado."))
    }

    fn cmd_capsh(&self) -> Result<String, (i32, String)> {
        if self.current_user() == "root" {
            Ok("Current: cap_chown,cap_dac_override,cap_sys_module,cap_sys_admin,cap_bpf,cap_net_raw=ep\nBounding set: full".into())
        } else {
            Ok("Current: = (sin capacidades privilegiadas; usuario guest)".into())
        }
    }

    fn cmd_machines(&self) -> Result<String, (i32, String)> {
        Ok("Red de laboratorio virtual (10.0.2.0/24):\nIP          HOST            SISTEMA                  PUERTOS ABIERTOS        NIVEL\n10.0.2.20   dc-node01.ctf   WasmOS / Linux 6.12      22/ssh, 31337/rop-svc   DEF CON Quals\n10.0.2.30   kern-box02.ctf  Linux 6.12 (LKM Lab)     22/ssh, 9001/diag-svc   Kernel Ring-0\n10.0.2.40   heap-srv03.ctf  Ubuntu 24.04 glibc 2.40  22/ssh, 4444/heap-svc   Heap / Tcache".into())
    }

    fn cmd_nmap(&self, args: &[String]) -> Result<String, (i32, String)> {
        let target = args.iter().find(|a| !a.starts_with('-')).map(String::as_str).unwrap_or("10.0.2.0/24");
        match target {
            "10.0.2.0/24" | "all" => Ok(
                "Nmap scan report for 10.0.2.0/24 (Red virtual del laboratorio):\nHost 10.0.2.15 (wasm-vm)       -> 22/tcp open ssh\nHost 10.0.2.20 (dc-node01.ctf) -> 22/tcp open ssh, 31337/tcp open rop-service\nHost 10.0.2.30 (kern-box02.ctf)-> 22/tcp open ssh, 9001/tcp open kernel-diag\nHost 10.0.2.40 (heap-srv03.ctf)-> 22/tcp open ssh, 4444/tcp open heap-notes".into(),
            ),
            "10.0.2.20" | "dc-node01.ctf" => Ok("Nmap scan report for dc-node01.ctf (10.0.2.20):\nPORT      STATE SERVICE     VERSION\n22/tcp    open  ssh         OpenSSH 9.6\n31337/tcp open  rop-service rop_gate ELF64 (NX enabled, No PIE)".into()),
            "10.0.2.30" | "kern-box02.ctf" => Ok("Nmap scan report for kern-box02.ctf (10.0.2.30):\nPORT      STATE SERVICE     VERSION\n22/tcp    open  ssh         OpenSSH 9.6\n9001/tcp  open  kernel-diag kvuln.ko ioctl 0x1337 verifier".into()),
            "10.0.2.40" | "heap-srv03.ctf" => Ok("Nmap scan report for heap-srv03.ctf (10.0.2.40):\nPORT      STATE SERVICE     VERSION\n22/tcp    open  ssh         OpenSSH 9.6\n4444/tcp  open  heap-notes  glibc 2.40 tcache allocator".into()),
            _ => Err((1, format!("nmap: nodo desconocido en red 10.0.2.0/24: {target}"))),
        }
    }

    fn cmd_nc(&self, args: &[String]) -> Result<String, (i32, String)> {
        if args.len() < 2 {
            return Err((2, "Uso: nc <host> <puerto> [entrada]".into()));
        }
        let host = args[0].as_str();
        let port = args[1].as_str();
        let data = if args.len() > 2 { args[2..].join(" ") } else { String::new() };
        match (host, port) {
            ("10.0.2.20" | "dc-node01.ctf", "31337") => {
                if data.contains("0x40123b") && data.contains("0x402040") && data.contains("0x401090") {
                    Ok("Connected to dc-node01.ctf:31337\n[rop-service] Verificación ROP completada.\nFLAG{defcon_dc_node01_rop_verified}".into())
                } else {
                    Ok("Connected to dc-node01.ctf:31337\n[rop-service] Esperando cadena ROP (usa 'nc 10.0.2.20 31337 A*40+0x40123b+0x402040+0x401090').".into())
                }
            }
            ("10.0.2.30" | "kern-box02.ctf", "9001") => {
                if data.contains("0x1337") {
                    Ok("Connected to kern-box02.ctf:9001\n[kernel-diag] Diagnóstico ioctl 0x1337 verificado.\nFLAG{kern_box02_ring0_verified}".into())
                } else {
                    Ok("Connected to kern-box02.ctf:9001\n[kernel-diag] Servicio LKM activo. Envía 'ioctl=0x1337'.".into())
                }
            }
            ("10.0.2.40" | "heap-srv03.ctf", "4444") => {
                if data.to_ascii_lowercase().contains("tcache") || data.to_ascii_lowercase().contains("uaf") {
                    Ok("Connected to heap-srv03.ctf:4444\n[heap-notes] Prueba tcache verificada.\nFLAG{heap_srv03_tcache_verified}".into())
                } else {
                    Ok("Connected to heap-srv03.ctf:4444\n[heap-notes] Servicio glibc 2.40 activo. Envía 'tcache'.".into())
                }
            }
            _ => Err((1, format!("nc: conexión rechazada o puerto cerrado en {host}:{port}"))),
        }
    }

    fn cmd_ssh(&self, args: &[String]) -> Result<String, (i32, String)> {
        let target = args.first().ok_or_else(|| (2, "Uso: ssh <usuario@host>".into()))?;
        let host = target.split('@').next_back().unwrap_or(target);
        match host {
            "10.0.2.20" | "dc-node01.ctf" => Ok("ssh: banner dc-node01.ctf (OpenSSH 9.6) — Autenticación por clave requerida; servicio CTF activo en puerto 31337.".into()),
            "10.0.2.30" | "kern-box02.ctf" => Ok("ssh: banner kern-box02.ctf (OpenSSH 9.6) — Autenticación por clave requerida; servicio LKM en puerto 9001.".into()),
            "10.0.2.40" | "heap-srv03.ctf" => Ok("ssh: banner heap-srv03.ctf (OpenSSH 9.6) — Autenticación por clave requerida; servicio heap en puerto 4444.".into()),
            "localhost" | "127.0.0.1" | "wasm-vm" => Ok("ssh: conectado localmente a wasm-vm (usa 'su' para cambiar de usuario).".into()),
            _ => Err((255, format!("ssh: Could not resolve hostname {host}"))),
        }
    }

    fn cmd_curl(&self, args: &[String]) -> Result<String, (i32, String)> {
        let headers_only = args.iter().any(|a| a == "-I");
        let url = args.iter().find(|a| !a.starts_with('-')).ok_or_else(|| (2, "Uso: curl [-I] <url>".into()))?;
        if !(url.starts_with("http://localhost") || url.starts_with("http://127.0.0.1") || url.starts_with("http://wasm-vm")) {
            return Err((1, format!("curl: (6) Sin salida externa desde sandbox QEMU: {url}")));
        }
        if !self.services.iter().any(|s| s.name == "nginx" && s.active) {
            return Err((7, "curl: (7) Failed to connect to localhost port 80: Connection refused".into()));
        }
        Ok(if headers_only {
            "HTTP/1.1 200 OK\r\nServer: nginx/wasm-vm\r\nContent-Type: text/html; charset=utf-8".into()
        } else {
            "<!doctype html>\n<html><body><h1>WasmOS nginx activo</h1></body></html>".into()
        })
    }

    fn cmd_pkg(&mut self, args: &[String]) -> Result<String, (i32, String)> {
        match args.first().map(String::as_str) {
            Some("list") | None => Ok(self.packages.iter().map(|p| format!("{p}  [instalado]")).collect::<Vec<_>>().join("\n")),
            Some("install") => {
                let pkg = args.get(1).ok_or_else(|| (2, "Uso: pkg install <paquete>".into()))?;
                self.packages.insert(pkg.clone());
                let bin = format!("/bin/{pkg}");
                let _ = self.vfs.write_file(bin.clone(), format!("#!/bin/wasm-sh\necho \"{pkg}\"\n"), false, "root");
                if let Some(n) = self.vfs.nodes.get_mut(&bin) { n.mode = 0o755; }
                Ok(format!("Paquete '{pkg}' instalado en {bin}."))
            }
            Some("remove") => {
                let pkg = args.get(1).ok_or_else(|| (2, "Uso: pkg remove <paquete>".into()))?;
                if !self.packages.remove(pkg) { return Err((1, format!("No instalado: {pkg}"))); }
                self.vfs.nodes.remove(&format!("/bin/{pkg}"));
                Ok(format!("Paquete '{pkg}' eliminado."))
            }
            _ => Err((2, "Uso: pkg <list|install|remove> [paquete]".into())),
        }
    }
}

fn parse_pwn_payload(spec: &str) -> (usize, Option<String>) {
    let mut total_len = 0usize;
    let mut last_addr = None;
    for part in spec.split('+') {
        let p = part.trim();
        if let Some((ch, mult)) = p.split_once('*') {
            let n = mult.trim().parse::<usize>().unwrap_or(1);
            total_len += ch.trim().trim_matches('\'').trim_matches('"').len().max(1) * n;
        } else if p.starts_with("0x") {
            total_len += 8;
            last_addr = Some(p.to_string());
        } else {
            total_len += p.len();
        }
    }
    (total_len, last_addr)
}

fn eval_mini_python(expr: &str) -> String {
    let trimmed = expr.trim();
    let inner = trimmed
        .strip_prefix("print(")
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(trimmed);
    let mut out = String::new();
    for part in inner.split('+') {
        let p = part.trim();
        if let Some(hex_raw) = p.strip_prefix("p64(").and_then(|s| s.strip_suffix(')')) {
            out.push_str(hex_raw.trim());
        } else if let Some((s_raw, mult)) = p.split_once('*') {
            let s = s_raw.trim().trim_start_matches('b').trim_matches('\'').trim_matches('"');
            let n = mult.trim().parse::<usize>().unwrap_or(1).min(512);
            out.push_str(&s.repeat(n));
        } else {
            out.push_str(p.trim_start_matches('b').trim_matches('\'').trim_matches('"'));
        }
    }
    out
}

fn expand_tr_set(spec: &str) -> Vec<char> {
    let chars: Vec<char> = spec.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if i + 2 < chars.len() && chars[i + 1] == '-' && chars[i] <= chars[i + 2] {
            for cp in (chars[i] as u32)..=(chars[i + 2] as u32) {
                if let Some(c) = char::from_u32(cp) { out.push(c); }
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
        out.push(if chunk.len() > 1 { TABLE[((triple >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(triple & 0x3F) as usize] as char } else { '=' });
    }
    out
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 { return Err("Base64 inválido".into()); }
    let val = |b: u8| -> Result<u32, String> {
        match b {
            b'A'..=b'Z' => Ok((b - b'A') as u32),
            b'a'..=b'z' => Ok((b - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((b - b'0' + 52) as u32),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err("Base64 inválido".into()),
        }
    };
    let mut out = Vec::new();
    for chunk in clean.chunks(4) {
        let pad = chunk.iter().filter(|&&b| b == b'=').count();
        let triple = (val(chunk[0])? << 18) | (val(chunk[1])? << 12) | ((if chunk[2] == b'=' { 0 } else { val(chunk[2])? }) << 6) | (if chunk[3] == b'=' { 0 } else { val(chunk[3])? });
        out.push(((triple >> 16) & 0xFF) as u8);
        if pad < 2 { out.push(((triple >> 8) & 0xFF) as u8); }
        if pad < 1 { out.push((triple & 0xFF) as u8); }
    }
    Ok(out)
}

fn man_page(cmd: &str) -> Option<String> {
    let page = match cmd {
        "file" => "NOMBRE\n  file - identifica formato ELF32/ELF64, arquitectura y scripts",
        "checksec" => "NOMBRE\n  checksec - inspecciona protecciones binarias ELF32/ELF64\n\nSINOPSIS\n  checksec /opt/ctf/vuln_stack",
        "readelf" => "NOMBRE\n  readelf - inspecciona cabeceras (-h), segmentos (-l), secciones (-S) y símbolos (-s)",
        "pwn" => "NOMBRE\n  pwn - ejecuta un binario de laboratorio con una entrada controlada\n\nSINOPSIS\n  pwn <binario> <entrada>\n\nEJEMPLO\n  pwn /opt/ctf/vuln_stack A*72+0x00401196",
        "gdb" => "NOMBRE\n  gdb - depurador binario integrado\n\nSINOPSIS\n  gdb <binario> [vmmap|regs|stack|heap|disass]",
        "insmod" => "NOMBRE\n  insmod - carga un módulo de kernel (.ko) con privilegios root\n\nEJEMPLO\n  sudo insmod /opt/kernel/kvuln.ko",
        "machines" => "NOMBRE\n  machines - lista los nodos de laboratorio en 10.0.2.0/24",
        "ebpf" => "NOMBRE\n  ebpf - controla sondas eBPF del kernel\n\nSINOPSIS\n  ebpf <list|stat|attach|detach> [programa]",
        "sysctl" => "NOMBRE\n  sysctl - ajusta parámetros del kernel en caliente\n\nEJEMPLO\n  sysctl kernel.randomize_va_space=0",
        _ => {
            if let Some((_, usage, desc)) = COMMAND_LIST.iter().find(|(c, _, _)| *c == cmd) {
                return Some(format!("NOMBRE\n  {cmd} - {desc}\n\nSINOPSIS\n  {usage}"));
            }
            return None;
        }
    };
    Some(page.to_string())
}
