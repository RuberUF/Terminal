use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Dir,
    File(String),
    Binary(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub mode: u16,
    pub owner: String,
    pub modified_tick: u64,
}

impl Node {
    pub fn dir(mode: u16, owner: &str, tick: u64) -> Self {
        Self {
            kind: NodeKind::Dir,
            mode,
            owner: owner.to_string(),
            modified_tick: tick,
        }
    }

    pub fn file(content: impl Into<String>, mode: u16, owner: &str, tick: u64) -> Self {
        Self {
            kind: NodeKind::File(content.into()),
            mode,
            owner: owner.to_string(),
            modified_tick: tick,
        }
    }

    pub fn binary(bytes: Vec<u8>, mode: u16, owner: &str, tick: u64) -> Self {
        Self {
            kind: NodeKind::Binary(bytes),
            mode,
            owner: owner.to_string(),
            modified_tick: tick,
        }
    }

    pub fn is_dir(&self) -> bool {
        matches!(self.kind, NodeKind::Dir)
    }

    pub fn byte_len(&self) -> usize {
        match &self.kind {
            NodeKind::Dir => 0,
            NodeKind::File(text) => text.len(),
            NodeKind::Binary(bytes) => bytes.len(),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        match &self.kind {
            NodeKind::Dir => &[],
            NodeKind::File(text) => text.as_bytes(),
            NodeKind::Binary(bytes) => bytes.as_slice(),
        }
    }

    pub fn format_mode(&self) -> String {
        let prefix = if self.is_dir() { 'd' } else { '-' };
        let mut out = String::with_capacity(10);
        out.push(prefix);
        for shift in [6, 3, 0] {
            let bits = (self.mode >> shift) & 0o7;
            out.push(if bits & 4 != 0 { 'r' } else { '-' });
            out.push(if bits & 2 != 0 { 'w' } else { '-' });
            out.push(if bits & 1 != 0 { 'x' } else { '-' });
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct Vfs {
    pub nodes: BTreeMap<String, Node>,
    pub tick: u64,
}

impl Default for Vfs {
    fn default() -> Self {
        Self::new()
    }
}

impl Vfs {
    pub fn new() -> Self {
        let mut nodes = BTreeMap::new();
        for dir in [
            "/",
            "/bin",
            "/dev",
            "/docs",
            "/etc",
            "/home",
            "/home/guest",
            "/home/guest/proyectos",
            "/opt",
            "/opt/ctf",
            "/opt/kernel",
            "/proc",
            "/tmp",
            "/var",
            "/var/log",
        ] {
            let mode = if dir == "/tmp" { 0o777 } else { 0o755 };
            let owner = if dir.starts_with("/home/guest") {
                "guest"
            } else {
                "root"
            };
            nodes.insert(dir.into(), Node::dir(mode, owner, 1));
        }

        nodes.insert(
            "/flag.txt".into(),
            Node::file("FLAG{nocnoc_noc}", 0o644, "root", 1),
        );
        nodes.insert(
            "/readme.txt".into(),
            Node::file(
                "WasmOS 2.6 LTS — Estación de análisis binario, kernel y explotación CTF.\nDocumentación en /docs/guia.txt y objetivos en /opt/ctf/ y /opt/kernel/.",
                0o644,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/etc/hostname".into(),
            Node::file("wasm-vm", 0o644, "root", 1),
        );
        nodes.insert(
            "/etc/os-release".into(),
            Node::file(
                "NAME=\"WasmOS Linux\"\nVERSION=\"2.6 LTS (QEMU-WASM Kernel 6.12)\"\nID=wasmos\nPRETTY_NAME=\"WasmOS Linux 2.6 LTS\"\nKERNEL=\"6.12.0-wasm64-ebpf\"\n",
                0o644,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/etc/passwd".into(),
            Node::file(
                "root:x:0:0:root:/root:/bin/wasm-sh\nguest:x:1000:1000:Guest User:/home/guest:/bin/wasm-sh\n",
                0o644,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/etc/hosts".into(),
            Node::file(
                "127.0.0.1   localhost wasm-vm\n10.0.2.2    gateway.qemu\n10.0.2.15   eth0.local\n10.0.2.20   dc-node01.ctf\n10.0.2.30   kern-box02.ctf\n10.0.2.40   heap-srv03.ctf\n",
                0o644,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/etc/motd".into(),
            Node::file(
                "WasmOS 2.6 LTS (QEMU-WASM Q35) · Linux 6.12.0-wasm64-ebpf\nSubsistemas activos: ELF64/Reversing, Kernel/eBPF, LKM (/opt/kernel), Red CTF (10.0.2.0/24), Compilación.",
                0o644,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/docs/guia.txt".into(),
            Node::file(
                "Manual operativo WasmOS\n1. Análisis binario ELF: file, checksec, readelf [-h|-l|-S|-s], objdump -d, strings, xxd, ropgadget, cyclic, gdb, pwn\n2. Subida y evaluación de ELF reales: usa el botón 'Subir' del explorador o 'Subir ELF' en Reversing / PWN\n3. Kernel, LKM y trazado: dmesg, lsmod, insmod, rmmod, modinfo, capsh, strace, ebpf, sysctl, seccomp, lsm, cat /proc/kallsyms\n4. Red y nodos CTF: machines, nmap 10.0.2.0/24, nc <ip> <puerto> [payload], ssh <user>@<host>, ss, ping, curl\n5. Compilación y control: cc, rustc, python3, git, sh, nano",
                0o644,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/home/guest/notas.txt".into(),
            Node::file(
                "Objetivos locales (/opt/ctf y /opt/kernel):\n- /opt/ctf/vuln_stack : Stack overflow x86-64 (offset 72 -> 0x00401196)\n- /opt/ctf/rop_gate   : Bypass NX mediante ROP chain (offset 40 -> pop rdi 0x40123b -> \"/bin/sh\" 0x402040 -> system 0x401090)\n- /opt/ctf/fmt_vault  : Format string (%11$p leak, %72c%11$n overwrite)\n- /opt/ctf/heap_notes : UAF / tcache poisoning glibc 2.40 (PIE + Full RELRO + Canary + CET)\n- /opt/ctf/vault_rev  : Verificación XOR 0x5a\n- /opt/kernel/kvuln.ko: Módulo de kernel LKM (sudo insmod /opt/kernel/kvuln.ko; sysctl kernel.kptr_restrict=0; cat /proc/kallsyms)",
                0o644,
                "guest",
                1,
            ),
        );
        nodes.insert(
            "/home/guest/proyectos/hola.sh".into(),
            Node::file(
                "#!/bin/wasm-sh\necho \"Diagnóstico de $HOSTNAME...\"\nuname -a\nsysctl kernel.randomize_va_space\nebpf stat\n",
                0o755,
                "guest",
                1,
            ),
        );
        nodes.insert(
            "/home/guest/proyectos/vuln.c".into(),
            Node::file(
                "#include <stdio.h>\n#include <stdlib.h>\n\nvoid win() {\n    system(\"/bin/sh\");\n}\n\nvoid vuln() {\n    char buf[64];\n    gets(buf);\n}\n\nint main() {\n    vuln();\n    return 0;\n}\n",
                0o644,
                "guest",
                1,
            ),
        );
        nodes.insert(
            "/home/guest/proyectos/main.rs".into(),
            Node::file(
                "fn main() {\n    println!(\"Compilado con rustc en WasmOS 2.6\");\n}\n",
                0o644,
                "guest",
                1,
            ),
        );
        nodes.insert(
            "/home/guest/proyectos/exploit.py".into(),
            Node::file(
                "# Payload Pwntools para /opt/ctf/vuln_stack\nprint('A'*72 + p64(0x00401196))\n",
                0o644,
                "guest",
                1,
            ),
        );

        // ELF64 binary challenges
        nodes.insert(
            "/opt/ctf/vuln_stack".into(),
            Node::file(
                "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|KIND=stack|PIE=0|NX=0|CANARY=0|RELRO=Partial|ENTRY=0x401050|WIN=0x00401196|BUF=72]gets\0puts\0system\0/bin/sh\0FLAG{stack_smashed_like_a_pro}\0",
                0o755,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/opt/ctf/rop_gate".into(),
            Node::file(
                "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|KIND=rop|PIE=0|NX=1|CANARY=0|RELRO=Partial|ENTRY=0x401050|BUF=40]read\0system\0/bin/sh\0FLAG{rop_chain_nx_bypass_defcon}\0",
                0o755,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/opt/ctf/fmt_vault".into(),
            Node::file(
                "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|KIND=fmt|PIE=1|NX=1|CANARY=1|RELRO=Partial|ENTRY=0x1150]printf\0exit\0audit_log\0FLAG{fmt_string_arbitrary_write}\0",
                0o755,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/opt/ctf/heap_notes".into(),
            Node::file(
                "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|KIND=heap|PIE=1|NX=1|CANARY=1|RELRO=Full|CET=1|ENTRY=0x1140|HEAP=glibc-2.40-tcache]malloc\0free\0read\0tcache_entry_corrupted\0FLAG{glibc_tcache_uaf_mastered}\0",
                0o755,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/opt/ctf/vault_rev".into(),
            Node::file(
                "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|KIND=rev|PIE=1|NX=1|CANARY=1|RELRO=Full|ENTRY=0x10a0|KEY=0x5a]xor_verify\0Access Denied\0FLAG{rev_xor_0x5a_master}\0",
                0o755,
                "root",
                1,
            ),
        );

        // Kernel Loadable Modules (.ko)
        nodes.insert(
            "/opt/kernel/kvuln.ko".into(),
            Node::file(
                "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|KIND=kernel|PIE=1|NX=1|CANARY=0|RELRO=Partial|ENTRY=0xffffffffc0001080]kvuln_ioctl\0commit_creds\0prepare_kernel_cred\0FLAG{ring0_kernel_lpe_defcon}\0",
                0o644,
                "root",
                1,
            ),
        );
        nodes.insert(
            "/opt/kernel/ebpf_guard.ko".into(),
            Node::file(
                "\x7fELF\x02\x01\x01\x00[ELF64-x86_64|KIND=kmod_safe|PIE=1|NX=1|CANARY=1|RELRO=Full|CET=1|ENTRY=0xffffffffc0004000]ebpf_lsm_hook\0verifier_check\0",
                0o644,
                "root",
                1,
            ),
        );

        nodes.insert(
            "/dev/null".into(),
            Node::file("", 0o666, "root", 1),
        );
        nodes.insert(
            "/var/log/syslog".into(),
            Node::file(
                "[boot] systemd[1]: Reached target Multi-User System.\n[boot] ebpf[12]: Loaded kprobe/sys_execve & xdp/eth0_filter.\n[boot] sshd[108]: Server listening on 0.0.0.0 port 22.\n",
                0o644,
                "root",
                1,
            ),
        );

        Self { nodes, tick: 2 }
    }

    pub fn next_tick(&mut self) -> u64 {
        let current = self.tick;
        self.tick += 1;
        current
    }

    pub fn require_dir(&self, path: &str) -> Result<(), String> {
        match self.nodes.get(path).map(|n| &n.kind) {
            Some(NodeKind::Dir) => Ok(()),
            Some(NodeKind::File(_) | NodeKind::Binary(_)) => Err(format!("No es un directorio: {path}")),
            None => Err(format!("No existe el directorio: {path}")),
        }
    }

    pub fn resolve(&self, cwd: &str, home: &str, raw_path: &str) -> Result<String, String> {
        if raw_path.is_empty() {
            return Err("La ruta está vacía".into());
        }
        let expanded = if raw_path == "~" {
            home.to_string()
        } else if let Some(rest) = raw_path.strip_prefix("~/") {
            format!("{}/{rest}", home.trim_end_matches('/'))
        } else {
            raw_path.to_string()
        };

        let mut current = if expanded.starts_with('/') {
            "/".to_string()
        } else {
            cwd.to_string()
        };

        for part in expanded.split('/').filter(|p| !p.is_empty()) {
            self.require_dir(&current)?;
            match part {
                "." => (),
                ".." => {
                    let pos = current.rfind('/').unwrap_or(0).max(1);
                    current.truncate(pos);
                }
                name => {
                    if current != "/" {
                        current.push('/');
                    }
                    current.push_str(name);
                }
            }
        }

        if expanded.ends_with('/') && expanded != "/" {
            self.require_dir(&current)?;
        }
        Ok(current)
    }

    pub fn children(&self, path: &str) -> Vec<&str> {
        let base = path.trim_end_matches('/');
        let prefix = format!("{base}/");
        self.nodes
            .range(prefix.clone()..)
            .map(|(k, _)| k)
            .take_while(|k| k.starts_with(&prefix))
            .map(|k| &k[prefix.len()..])
            .filter(|name| !name.is_empty() && !name.contains('/'))
            .collect()
    }

    pub fn write_file(
        &mut self,
        path: String,
        content: String,
        append: bool,
        owner: &str,
    ) -> Result<(), String> {
        if path == "/dev/null" {
            return Ok(());
        }
        if let Some(node) = self.nodes.get(&path) {
            if node.is_dir() {
                return Err(format!("Es un directorio: {path}"));
            }
        } else {
            self.require_dir(parent_of(&path))?;
        }
        let tick = this_next_tick(self);
        match self.nodes.get_mut(&path) {
            Some(node) => {
                if let NodeKind::File(ref mut existing) = node.kind {
                    if append {
                        existing.push_str(&content);
                    } else {
                        *existing = content;
                    }
                    node.modified_tick = tick;
                } else if !append {
                    node.kind = NodeKind::File(content);
                    node.modified_tick = tick;
                }
            }
            None => {
                self.nodes
                    .insert(path, Node::file(content, 0o644, owner, tick));
            }
        }
        Ok(())
    }

    pub fn write_binary(
        &mut self,
        path: String,
        bytes: Vec<u8>,
        owner: &str,
    ) -> Result<(), String> {
        if let Some(node) = self.nodes.get(&path) {
            if node.is_dir() {
                return Err(format!("Es un directorio: {path}"));
            }
        } else {
            self.require_dir(parent_of(&path))?;
        }
        let tick = this_next_tick(self);
        let is_elf = bytes.starts_with(b"\x7fELF");
        let mode = if is_elf { 0o755 } else { 0o644 };
        self.nodes.insert(path, Node::binary(bytes, mode, owner, tick));
        Ok(())
    }

    pub fn touch_file(&mut self, path: String, owner: &str) -> Result<(), String> {
        let tick = self.next_tick();
        if let Some(node) = self.nodes.get_mut(&path) {
            node.modified_tick = tick;
            return Ok(());
        }
        self.nodes
            .insert(path, Node::file(String::new(), 0o644, owner, tick));
        Ok(())
    }

    pub fn mkdir_single(&mut self, path: String, owner: &str) -> Result<(), String> {
        if self.nodes.contains_key(&path) {
            return Err(format!("Ya existe: {path}"));
        }
        let parent = parent_of(&path);
        self.require_dir(parent)?;
        let tick = self.next_tick();
        self.nodes.insert(path, Node::dir(0o755, owner, tick));
        Ok(())
    }

    pub fn mkdir_p(
        &mut self,
        cwd: &str,
        home: &str,
        raw_path: &str,
        owner: &str,
    ) -> Result<(), String> {
        if raw_path.is_empty() {
            return Err("La ruta está vacía".into());
        }
        let expanded = if raw_path == "~" {
            home.to_string()
        } else if let Some(rest) = raw_path.strip_prefix("~/") {
            format!("{}/{rest}", home.trim_end_matches('/'))
        } else {
            raw_path.to_string()
        };

        let mut current = if expanded.starts_with('/') {
            "/".to_string()
        } else {
            cwd.to_string()
        };

        for part in expanded.split('/').filter(|p| !p.is_empty()) {
            match part {
                "." => (),
                ".." => {
                    let pos = current.rfind('/').unwrap_or(0).max(1);
                    current.truncate(pos);
                }
                name => {
                    if current != "/" {
                        current.push('/');
                    }
                    current.push_str(name);
                    if let Some(existing) = self.nodes.get(&current) {
                        if !existing.is_dir() {
                            return Err(format!("No es un directorio: {current}"));
                        }
                    } else {
                        let tick = self.next_tick();
                        self.nodes
                            .insert(current.clone(), Node::dir(0o755, owner, tick));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn remove_subtree(&mut self, path: &str, recursive: bool) -> Result<(), String> {
        if path == "/" {
            return Err("No se puede eliminar la raíz '/'".into());
        }
        let node = self
            .nodes
            .get(path)
            .ok_or_else(|| format!("No existe la ruta: {path}"))?;

        if node.is_dir() {
            if !recursive {
                return Err(format!("Es un directorio (usa -r): {path}"));
            }
            let prefix = format!("{path}/");
            let keys: Vec<String> = self
                .nodes
                .keys()
                .filter(|k| *k == path || k.starts_with(&prefix))
                .cloned()
                .collect();
            for key in keys {
                self.nodes.remove(&key);
            }
        } else {
            self.nodes.remove(path);
        }
        Ok(())
    }

    pub fn copy_node(&mut self, src: &str, dst: &str, recursive: bool) -> Result<(), String> {
        if src == dst {
            return Err(format!("'{src}' y '{dst}' son el mismo archivo"));
        }
        let src_node = self
            .nodes
            .get(src)
            .cloned()
            .ok_or_else(|| format!("No existe el origen: {src}"))?;

        let final_dst = match self.nodes.get(dst) {
            Some(n) if n.is_dir() => {
                let name = file_name(src);
                if dst == "/" {
                    format!("/{name}")
                } else {
                    format!("{dst}/{name}")
                }
            }
            _ => dst.to_string(),
        };

        if src_node.is_dir() {
            if !recursive {
                return Err(format!("Omitiendo directorio '{src}' (usa -r)"));
            }
            if final_dst == src || final_dst.starts_with(&format!("{src}/")) {
                return Err(format!(
                    "No se puede copiar un directorio dentro de sí mismo: {src}"
                ));
            }
            let prefix = if src == "/" {
                "/".to_string()
            } else {
                format!("{src}/")
            };
            let to_copy: Vec<(String, Node)> = self
                .nodes
                .iter()
                .filter(|(k, _)| *k == src || k.starts_with(&prefix))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let tick = self.next_tick();
            for (key, mut node) in to_copy {
                let suffix = key.strip_prefix(src).unwrap_or("");
                let target_path = if final_dst == "/" {
                    suffix.to_string()
                } else {
                    format!("{final_dst}{suffix}")
                };
                node.modified_tick = tick;
                self.nodes.insert(target_path, node);
            }
        } else {
            let parent = parent_of(&final_dst);
            self.require_dir(parent)?;
            let mut copy = src_node;
            copy.modified_tick = self.next_tick();
            self.nodes.insert(final_dst, copy);
        }
        Ok(())
    }

    pub fn subtree_bytes(&self, path: &str) -> Result<usize, String> {
        let node = self
            .nodes
            .get(path)
            .ok_or_else(|| format!("No existe la ruta: {path}"))?;
        if !node.is_dir() {
            return Ok(node.byte_len());
        }
        let prefix = if path == "/" {
            "/".to_string()
        } else {
            format!("{path}/")
        };
        let total = self
            .nodes
            .iter()
            .filter(|(k, _)| *k == path || k.starts_with(&prefix))
            .map(|(_, v)| v.byte_len())
            .sum();
        Ok(total)
    }

    pub fn counts(&self) -> (usize, usize, usize) {
        let mut files = 0;
        let mut dirs = 0;
        let mut bytes = 0;
        for (path, node) in &self.nodes {
            if path == "/" {
                continue;
            }
            if node.is_dir() {
                dirs += 1;
            } else {
                files += 1;
                bytes += node.byte_len();
            }
        }
        (files, dirs, bytes)
    }
}

fn this_next_tick(vfs: &mut Vfs) -> u64 {
    vfs.next_tick()
}

pub fn parent_of(path: &str) -> &str {
    if path == "/" {
        return "/";
    }
    match path.rfind('/') {
        Some(0) | None => "/",
        Some(idx) => &path[..idx],
    }
}

pub fn file_name(path: &str) -> &str {
    if path == "/" {
        return "/";
    }
    path.rsplit('/').next().unwrap_or(path)
}

pub fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0, 0);
    let (mut star_p, mut star_t) = (None, 0);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_p = Some(pi);
            star_t = ti;
            pi += 1;
        } else if let Some(sp) = star_p {
            pi = sp + 1;
            star_t += 1;
            ti = star_t;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}
