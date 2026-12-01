mod commands;
mod parser;
mod reversing;
mod vfs;

use crate::reversing::format_xxd;
use commands::{ShellState, COMMAND_LIST};
use parser::split_chain;
use reversing::parse_elf_profile;
use vfs::{file_name, parent_of, Node, NodeKind};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Session {
    state: ShellState,
    failed: bool,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl Session {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            state: ShellState::new(),
            failed: false,
        }
    }

    pub fn cwd(&self) -> String {
        self.state.cwd.clone()
    }

    pub fn current_user(&self) -> String {
        self.state.current_user().to_string()
    }

    pub fn hostname(&self) -> String {
        self.state
            .env
            .get("HOSTNAME")
            .cloned()
            .unwrap_or_else(|| "wasm-vm".into())
    }

    pub fn entry_count(&self) -> usize {
        self.state.vfs.nodes.len().saturating_sub(1)
    }

    pub fn file_count(&self) -> usize {
        self.state.vfs.counts().0
    }

    pub fn dir_count(&self) -> usize {
        self.state.vfs.counts().1
    }

    pub fn total_bytes(&self) -> usize {
        self.state.vfs.counts().2
    }

    pub fn last_exit_code(&self) -> i32 {
        self.state.last_exit_code
    }

    pub fn failed(&self) -> bool {
        self.failed
    }

    pub fn take_pending_editor(&mut self) -> String {
        self.state.pending_editor_path.take().unwrap_or_default()
    }

    pub fn take_pending_reboot(&mut self) -> bool {
        let flag = self.state.pending_reboot;
        self.state.pending_reboot = false;
        flag
    }

    pub fn execute(&mut self, input: &str) -> String {
        let trimmed = input.trim();
        if !trimmed.is_empty() {
            self.state.history.push(trimmed.to_string());
            if self.state.history.len() > 200 {
                self.state.history.remove(0);
            }
        }

        match split_chain(input) {
            Ok(chain) => {
                if chain.is_empty() {
                    self.failed = false;
                    self.state.last_exit_code = 0;
                    return String::new();
                }
                match self.state.execute_chain(&chain) {
                    Ok(out) => {
                        self.failed = false;
                        out
                    }
                    Err((_code, msg)) => {
                        self.failed = true;
                        msg
                    }
                }
            }
            Err(msg) => {
                self.failed = true;
                self.state.last_exit_code = 2;
                msg
            }
        }
    }

    pub fn execute_monitor(&mut self, input: &str) -> String {
        let parts: Vec<&str> = input.split_whitespace().collect();
        if parts.is_empty() {
            return String::new();
        }
        self.failed = false;
        match parts.as_slice() {
            ["help"] => "Comandos del monitor QEMU:\n  info status      Estado de la máquina virtual\n  info mem         Uso de memoria RAM virtual\n  info block       Dispositivos de almacenamiento VFS\n  info network     Adaptadores de red y puertos\n  info snapshots   Lista instantáneas guardadas\n  savevm <nombre>  Guarda instantánea completa de la VM\n  loadvm <nombre>  Restaura instantánea guardada\n  delvm <nombre>   Elimina instantánea\n  system_reset     Reinicia la máquina virtual".into(),
            ["info", "status"] => "VM status: running (QEMU-WASM Q35 / Kernel 6.12-ebpf)".into(),
            ["info", "mem"] => {
                let (_, _, bytes) = self.state.vfs.counts();
                let used_kb = self.state.processes.iter().map(|p| p.mem_kb).sum::<usize>() + (bytes / 1024);
                format!("RAM total: 256 MB (262144 KB) | Usada: {used_kb} KB | Libre: {} KB", self.state.total_ram_kb.saturating_sub(used_kb))
            }
            ["info", "block"] => {
                let (files, dirs, bytes) = self.state.vfs.counts();
                format!("virtio0 (/): tmpfs-wasm rw | {files} archivos, {dirs} directorios, {bytes} bytes usados")
            }
            ["info", "network"] => {
                let open_ports: Vec<String> = self
                    .state
                    .services
                    .iter()
                    .filter(|s| s.active && s.port.is_some())
                    .map(|s| format!(":{} ({})", s.port.unwrap(), s.name))
                    .collect();
                format!("eth0: user-net 10.0.2.15/24 | Puertos activos: {}", if open_ports.is_empty() { "ninguno".into() } else { open_ports.join(", ") })
            }
            ["info", "snapshots"] => {
                if self.state.snapshots.is_empty() {
                    "No hay instantáneas guardadas.".into()
                } else {
                    self.state.snapshots.keys().cloned().collect::<Vec<_>>().join("\n")
                }
            }
            ["savevm", name] => match self.state.save_snapshot(name) {
                Ok(()) => format!("Instantánea '{name}' guardada."),
                Err(e) => {
                    self.failed = true;
                    e
                }
            },
            ["loadvm", name] => match self.state.load_snapshot(name) {
                Ok(()) => format!("Instantánea '{name}' restaurada."),
                Err(e) => {
                    self.failed = true;
                    e
                }
            },
            ["delvm", name] => {
                if self.state.snapshots.remove(*name).is_some() {
                    format!("Instantánea '{name}' eliminada.")
                } else {
                    self.failed = true;
                    format!("No existe la instantánea: '{name}'")
                }
            }
            ["system_reset"] => {
                self.state.pending_reboot = true;
                self.state.dmesg = ShellState::initial_boot_log();
                "Señal system_reset enviada al kernel.".into()
            }
            _ => {
                self.failed = true;
                format!("Comando de monitor desconocido: '{}' (usa 'help')", parts[0])
            }
        }
    }

    pub fn list_elf_binaries_json(&self) -> String {
        let mut items = Vec::new();
        for (path, node) in &self.state.vfs.nodes {
            if node.is_dir() {
                continue;
            }
            if let Some(prof) = parse_elf_profile(path, node.as_bytes()) {
                items.push(format!(
                    "{{\"path\":\"{}\",\"name\":\"{}\",\"arch\":\"{}\",\"isReal\":{},\"pie\":{},\"nx\":{},\"canary\":{},\"relro\":\"{}\",\"cet\":{},\"stripped\":{}}}",
                    escape_json(path),
                    escape_json(&prof.name),
                    escape_json(&prof.arch),
                    prof.is_real,
                    prof.pie,
                    prof.nx,
                    prof.canary,
                    escape_json(&prof.relro),
                    prof.cet,
                    prof.stripped
                ));
            }
        }
        format!("[{}]", items.join(","))
    }

    pub fn preview_file(&self, raw_path: &str) -> String {
        let Ok(path) = self
            .state
            .vfs
            .resolve(&self.state.cwd, self.state.home(), raw_path)
        else {
            return String::new();
        };
        match self.state.vfs.nodes.get(&path).map(|n| &n.kind) {
            Some(NodeKind::File(content)) => content.clone(),
            Some(NodeKind::Binary(bytes)) => format!(
                "[Archivo binario: {} bytes]\n\n{}",
                bytes.len(),
                format_xxd(&bytes[..bytes.len().min(256)])
            ),
            _ => String::new(),
        }
    }

    pub fn write_file_direct(&mut self, raw_path: &str, content: &str) -> bool {
        let Ok(path) = self
            .state
            .vfs
            .resolve(&self.state.cwd, self.state.home(), raw_path)
        else {
            return false;
        };
        let owner = self.state.current_user().to_string();
        self.state
            .vfs
            .write_file(path, content.to_string(), false, &owner)
            .is_ok()
    }

    pub fn write_binary_direct(&mut self, raw_path: &str, bytes: &[u8]) -> bool {
        let Ok(path) = self
            .state
            .vfs
            .resolve(&self.state.cwd, self.state.home(), raw_path)
        else {
            return false;
        };
        let owner = self.state.current_user().to_string();
        self.state
            .vfs
            .write_binary(path, bytes.to_vec(), &owner)
            .is_ok()
    }

    pub fn kernel_modules_json(&self) -> String {
        let items: Vec<String> = self
            .state
            .modules
            .iter()
            .map(|m| {
                format!(
                    "{{\"name\":\"{}\",\"size\":{},\"usedBy\":{},\"path\":\"{}\",\"description\":\"{}\"}}",
                    escape_json(&m.name),
                    m.size,
                    m.used_by,
                    escape_json(&m.path),
                    escape_json(&m.description)
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }

    pub fn dmesg_text(&self) -> String {
        self.state.dmesg.join("\n")
    }

    pub fn ps_json(&self) -> String {
        let items: Vec<String> = self
            .state
            .processes
            .iter()
            .map(|p| {
                format!(
                    "{{\"pid\":{},\"user\":\"{}\",\"stat\":\"{}\",\"cpu\":\"{}\",\"memKb\":{},\"command\":\"{}\",\"protected\":{}}}",
                    p.pid,
                    escape_json(&p.user),
                    escape_json(&p.stat),
                    escape_json(&p.cpu),
                    p.mem_kb,
                    escape_json(&p.command),
                    p.protected
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }

    pub fn services_json(&self) -> String {
        let items: Vec<String> = self
            .state
            .services
            .iter()
            .map(|s| {
                format!(
                    "{{\"name\":\"{}\",\"description\":\"{}\",\"active\":{},\"port\":{},\"pid\":{}}}",
                    escape_json(&s.name),
                    escape_json(&s.description),
                    s.active,
                    s.port.map(|v| v.to_string()).unwrap_or_else(|| "null".into()),
                    s.pid.map(|v| v.to_string()).unwrap_or_else(|| "null".into())
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }

    pub fn toggle_service(&mut self, name: &str, action: &str) -> String {
        match self.state.control_service(name, action) {
            Ok(msg) => {
                self.failed = false;
                msg
            }
            Err((_c, msg)) => {
                self.failed = true;
                msg
            }
        }
    }

    pub fn snapshots_json(&self) -> String {
        let items: Vec<String> = self
            .state
            .snapshots
            .values()
            .map(|s| {
                format!(
                    "{{\"name\":\"{}\",\"cwd\":\"{}\",\"entries\":{}}}",
                    escape_json(&s.name),
                    escape_json(&s.cwd),
                    s.vfs.nodes.len().saturating_sub(1)
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }

    pub fn save_snapshot(&mut self, name: &str) -> bool {
        self.state.save_snapshot(name).is_ok()
    }

    pub fn load_snapshot(&mut self, name: &str) -> bool {
        self.state.load_snapshot(name).is_ok()
    }

    pub fn delete_snapshot(&mut self, name: &str) -> bool {
        self.state.snapshots.remove(name).is_some()
    }

    pub fn list_entries_json(&self, raw_path: &str) -> String {
        let target = if raw_path.is_empty() { "." } else { raw_path };
        let Ok(dir) = self
            .state
            .vfs
            .resolve(&self.state.cwd, self.state.home(), target)
        else {
            return "[]".into();
        };
        let mut items = Vec::new();
        for name in self.state.vfs.children(&dir) {
            let full = if dir == "/" {
                format!("/{name}")
            } else {
                format!("{dir}/{name}")
            };
            if let Some(node) = self.state.vfs.nodes.get(&full) {
                items.push(format!(
                    "{{\"name\":\"{}\",\"path\":\"{}\",\"isDir\":{},\"bytes\":{},\"mode\":\"{}\",\"owner\":\"{}\"}}",
                    escape_json(name),
                    escape_json(&full),
                    node.is_dir(),
                    node.byte_len(),
                    node.format_mode(),
                    escape_json(&node.owner)
                ));
            }
        }
        format!("[{}]", items.join(","))
    }

    pub fn export_snapshot_json(&self) -> String {
        let mut entries = Vec::new();
        for (path, node) in &self.state.vfs.nodes {
            let content_field = match &node.kind {
                NodeKind::Dir => "\"type\":\"dir\"".to_string(),
                NodeKind::File(text) => {
                    format!("\"type\":\"file\",\"content\":\"{}\"", escape_json(text))
                }
                NodeKind::Binary(bytes) => {
                    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                    format!("\"type\":\"binary\",\"hex\":\"{hex}\"")
                }
            };
            entries.push(format!(
                "{{\"path\":\"{}\",{content_field},\"mode\":{},\"owner\":\"{}\"}}",
                escape_json(path),
                node.mode,
                escape_json(&node.owner)
            ));
        }
        format!(
            "{{\"cwd\":\"{}\",\"entries\":[{}]}}",
            escape_json(&self.state.cwd),
            entries.join(",")
        )
    }

    pub fn complete(&self, line: &str) -> String {
        let trimmed_start = line.trim_start();
        if trimmed_start.is_empty() || !trimmed_start.contains(char::is_whitespace) {
            let mut candidates: Vec<String> = COMMAND_LIST
                .iter()
                .map(|(c, _, _)| (*c).to_string())
                .chain(["clear", "reset"].into_iter().map(String::from))
                .chain(self.state.aliases.keys().cloned())
                .filter(|c| c.starts_with(trimmed_start))
                .collect();
            candidates.sort();
            candidates.dedup();
            return candidates.join("\n");
        }

        let token = line.rsplit_once(char::is_whitespace).map(|x| x.1).unwrap_or("");
        let (dir_prefix, name_prefix) = match token.rfind('/') {
            Some(idx) => (&token[..=idx], &token[idx + 1..]),
            None => ("", token),
        };
        let lookup_dir = if dir_prefix.is_empty() { "." } else { dir_prefix };
        let Ok(resolved_dir) =
            self.state
                .vfs
                .resolve(&self.state.cwd, self.state.home(), lookup_dir)
        else {
            return String::new();
        };

        let mut matches = Vec::new();
        for child in self.state.vfs.children(&resolved_dir) {
            if child.starts_with(name_prefix) {
                let full = if resolved_dir == "/" {
                    format!("/{child}")
                } else {
                    format!("{resolved_dir}/{child}")
                };
                let suffix = if self.state.vfs.nodes.get(&full).is_some_and(Node::is_dir) {
                    "/"
                } else {
                    ""
                };
                matches.push(format!("{dir_prefix}{child}{suffix}"));
            }
        }
        matches.join("\n")
    }

    pub fn command_catalog_json(&self) -> String {
        let items: Vec<String> = COMMAND_LIST
            .iter()
            .map(|(name, usage, desc)| {
                format!(
                    "{{\"name\":\"{}\",\"usage\":\"{}\",\"description\":\"{}\"}}",
                    escape_json(name),
                    escape_json(usage),
                    escape_json(desc)
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[allow(dead_code)]
fn _keep_helpers_linked(p: &str) -> (&str, &str) {
    (parent_of(p), file_name(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pwn_reversing_ebpf_and_compilers() {
        let mut s = Session::new();
        assert!(s.execute("file /opt/ctf/vuln_stack").contains("ELF64"));
        assert!(s.execute("checksec /opt/ctf/vuln_stack").contains("No canary"));
        assert!(s.execute("readelf -l /opt/ctf/rop_gate").contains("GNU_STACK"));
        assert!(s.execute("objdump -d /opt/ctf/vuln_stack").contains("<win>"));
        assert!(s.execute("ropgadget /opt/ctf/vuln_stack").contains("pop rdi ; ret"));
        let pat = s.execute("cyclic 80");
        assert_eq!(pat.len(), 80);
        assert!(s.execute("cyclic -l aaad").contains("12"));
        assert!(s.execute("pwn /opt/ctf/vuln_stack A*72+0x00401196").contains("FLAG{stack_smashed_like_a_pro}"));
        assert!(s.execute("pwn /opt/ctf/rop_gate A*40+0x40123b+0x402040+0x401090").contains("FLAG{rop_chain_nx_bypass_defcon}"));
        assert!(s.execute("pwn /opt/ctf/fmt_vault %11$p").contains("0x7fffffffe120"));
        assert!(s.execute("pwn /opt/ctf/fmt_vault %72c%11$n").contains("FLAG{fmt_string_arbitrary_write}"));
        assert!(s.execute("sudo insmod /opt/kernel/kvuln.ko").contains("kvuln"));
        assert!(s.execute("lsmod").contains("kvuln"));
        assert!(s.execute("sysctl kernel.kptr_restrict=0").contains("= 0"));
        assert!(s.execute("cat /proc/kallsyms").contains("kvuln_ioctl"));
        assert!(s.execute("nmap 10.0.2.0/24").contains("dc-node01.ctf"));
        assert!(s.execute("nc 10.0.2.20 31337 A*40+0x40123b+0x402040+0x401090").contains("FLAG{defcon_dc_node01_rop_verified}"));
        assert!(s.execute("ebpf stat").contains("trace_exec"));
        assert!(s.execute("sysctl kernel.randomize_va_space=0").contains("= 0"));
        assert!(s.execute("cc /home/guest/proyectos/vuln.c -fno-stack-protector -no-pie -o /tmp/myvuln").contains("compilado"));
        assert!(s.execute("checksec /tmp/myvuln").contains("No canary"));
        assert!(s.execute("rustc /home/guest/proyectos/main.rs -o /tmp/rustapp").contains("rustc"));
        assert!(s.execute("cd /tmp && git init && git commit -m 'init'").contains("init"));
    }
}
