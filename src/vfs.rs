use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Dir,
    File(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub mode: u16,
    pub modified_tick: u64,
}

impl Node {
    pub fn dir(mode: u16, tick: u64) -> Self {
        Self {
            kind: NodeKind::Dir,
            mode,
            modified_tick: tick,
        }
    }

    pub fn file(content: impl Into<String>, mode: u16, tick: u64) -> Self {
        Self {
            kind: NodeKind::File(content.into()),
            mode,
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
        nodes.insert("/".into(), Node::dir(0o755, 1));
        nodes.insert("/docs".into(), Node::dir(0o755, 1));
        nodes.insert("/etc".into(), Node::dir(0o755, 1));
        nodes.insert("/home".into(), Node::dir(0o755, 1));
        nodes.insert("/home/guest".into(), Node::dir(0o755, 1));
        nodes.insert(
            "/flag.txt".into(),
            Node::file("FLAG{nocnoc_noc}", 0o644, 1),
        );
        nodes.insert("/readme.txt".into(), Node::file("welcome :3", 0o644, 1));
        nodes.insert(
            "/etc/hostname".into(),
            Node::file("terminal-wasm", 0o644, 1),
        );
        nodes.insert(
            "/etc/motd".into(),
            Node::file(
                "Terminal-L0L · Entorno virtual POSIX en memoria.\nUsa 'help' para ver comandos o 'man <comando>' para consultar su manual.",
                0o644,
                1,
            ),
        );
        nodes.insert(
            "/docs/guia.txt".into(),
            Node::file(
                "Guía rápida de Terminal-L0L\n1. Navegación: pwd, cd, ls -la, tree, find\n2. Archivos: mkdir -p, touch, cat, cp -r, mv, rm -r, chmod\n3. Texto y tuberías: echo, grep, head, tail, wc, sort, uniq, nl\n4. Redirecciones: comando > archivo (sobrescribir) | comando >> archivo (añadir)\n5. Encadenamiento: cmd1 ; cmd2 | cmd1 && cmd2 | cmd1 || cmd2",
                0o644,
                1,
            ),
        );
        nodes.insert(
            "/home/guest/notas.txt".into(),
            Node::file(
                "Notas de sesión\n- Los archivos viven en memoria durante la sesión.\n- Puedes usar Tab para autocompletar comandos y rutas.\n- Exporta tu sistema de archivos en JSON desde la barra superior.",
                0o644,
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
            Some(NodeKind::File(_)) => Err(format!("No es un directorio: {path}")),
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

    pub fn write_file(&mut self, path: String, content: String, append: bool) -> Result<(), String> {
        if let Some(node) = self.nodes.get(&path) {
            if node.is_dir() {
                return Err(format!("Es un directorio: {path}"));
            }
        }
        let tick = self.next_tick();
        match self.nodes.get_mut(&path) {
            Some(node) => {
                if let NodeKind::File(ref mut existing) = node.kind {
                    if append {
                        existing.push_str(&content);
                    } else {
                        *existing = content;
                    }
                    node.modified_tick = tick;
                }
            }
            None => {
                self.nodes.insert(path, Node::file(content, 0o644, tick));
            }
        }
        Ok(())
    }

    pub fn touch_file(&mut self, path: String) -> Result<(), String> {
        let tick = self.next_tick();
        if let Some(node) = self.nodes.get_mut(&path) {
            node.modified_tick = tick;
            return Ok(());
        }
        self.nodes.insert(path, Node::file(String::new(), 0o644, tick));
        Ok(())
    }

    pub fn mkdir_single(&mut self, path: String) -> Result<(), String> {
        if self.nodes.contains_key(&path) {
            return Err(format!("Ya existe: {path}"));
        }
        let parent = parent_of(&path);
        self.require_dir(parent)?;
        let tick = self.next_tick();
        self.nodes.insert(path, Node::dir(0o755, tick));
        Ok(())
    }

    pub fn mkdir_p(&mut self, cwd: &str, home: &str, raw_path: &str) -> Result<(), String> {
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
                        self.nodes.insert(current.clone(), Node::dir(0o755, tick));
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
                return Err(format!("No se puede copiar un directorio dentro de sí mismo: {src}"));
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
