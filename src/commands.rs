use crate::parser::{parse_pipeline, Pipeline, RawChainItem, Separator, SimpleCommand};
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
    ("stat", "stat <ruta>", "Muestra metadatos y permisos de un nodo"),
    ("du", "du [ruta]", "Calcula el tamaño en bytes de archivos o directorios"),
    ("mkdir", "mkdir [-p] <dir...>", "Crea uno o varios directorios"),
    ("rmdir", "rmdir <dir...>", "Elimina directorios vacíos"),
    ("touch", "touch <archivo...>", "Crea archivos vacíos o actualiza su marca"),
    ("cat", "cat [-n] [archivo...]", "Muestra contenido de archivos o entrada estándar"),
    ("cp", "cp [-r] <origen> <destino>", "Copia archivos o directorios"),
    ("mv", "mv <origen> <destino>", "Mueve o renombra archivos o directorios"),
    ("rm", "rm [-r] [-f] <ruta...>", "Elimina archivos o directorios"),
    ("chmod", "chmod <modo> <ruta>", "Modifica los permisos octales (ej. 755, 644)"),
    ("echo", "echo [-n] [texto...]", "Imprime texto en pantalla o hacia redirección"),
    ("grep", "grep [-i] [-n] [-v] <patron> [archivo]", "Filtra líneas que coinciden con un patrón"),
    ("head", "head [-n N] [archivo]", "Muestra las primeras N líneas"),
    ("tail", "tail [-n N] [archivo]", "Muestra las últimas N líneas"),
    ("wc", "wc [-l] [-w] [-c] [archivo]", "Cuenta líneas, palabras y bytes"),
    ("sort", "sort [-r] [-u] [archivo]", "Ordena líneas alfabéticamente"),
    ("uniq", "uniq [archivo]", "Elimina líneas duplicadas consecutivas"),
    ("nl", "nl [archivo]", "Numera líneas de la entrada o archivo"),
    ("env", "env", "Muestra todas las variables de entorno"),
    ("export", "export CLAVE=VALOR", "Define o actualiza una variable de entorno"),
    ("unset", "unset CLAVE", "Elimina una variable de entorno"),
    ("alias", "alias [nombre=comando]", "Lista o define alias de comandos"),
    ("unalias", "unalias <nombre>", "Elimina un alias definido"),
    ("history", "history", "Muestra el historial de comandos de la sesión"),
    ("which", "which <comando>", "Indica la resolución de un comando o alias"),
    ("whoami", "whoami", "Muestra el usuario actual de la sesión"),
    ("hostname", "hostname", "Muestra el nombre del host virtual"),
    ("uname", "uname [-a]", "Muestra información del sistema"),
    ("date", "date", "Muestra la marca lógica actual del entorno"),
];

pub struct ShellState {
    pub cwd: String,
    pub old_pwd: String,
    pub vfs: Vfs,
    pub env: BTreeMap<String, String>,
    pub aliases: BTreeMap<String, String>,
    pub history: Vec<String>,
    pub last_exit_code: i32,
}

impl ShellState {
    pub fn new() -> Self {
        let mut env = BTreeMap::new();
        env.insert("USER".into(), "guest".into());
        env.insert("HOME".into(), "/home/guest".into());
        env.insert("PWD".into(), "/".into());
        env.insert("OLDPWD".into(), "/".into());
        env.insert("SHELL".into(), "/bin/wasm-sh".into());
        env.insert("TERM".into(), "xterm-256color".into());
        env.insert("LANG".into(), "es_ES.UTF-8".into());
        env.insert("HOSTNAME".into(), "terminal-wasm".into());

        Self {
            cwd: "/".into(),
            old_pwd: "/".into(),
            vfs: Vfs::new(),
            env,
            aliases: BTreeMap::new(),
            history: Vec::new(),
            last_exit_code: 0,
        }
    }

    pub fn home(&self) -> &str {
        self.env.get("HOME").map(String::as_str).unwrap_or("/home/guest")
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

            let pipeline = parse_pipeline(&item.raw_pipeline, &self.env, &self.aliases)
                .map_err(|msg| (2, msg))?;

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
                self.vfs
                    .write_file(target, content, redir.append)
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

        match name.as_str() {
            "help" => {
                if !args.is_empty() {
                    return Err((2, "Uso: help".into()));
                }
                let mut lines = vec!["Comandos disponibles:".to_string()];
                for (_, usage, desc) in COMMAND_LIST {
                    lines.push(format!("{usage:<42} {desc}"));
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
            "mkdir" => self.cmd_mkdir(args),
            "rmdir" => self.cmd_rmdir(args),
            "touch" => {
                if args.is_empty() {
                    return Err((2, "Uso: touch <archivo...>".into()));
                }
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
                    self.vfs.touch_file(path).map_err(|e| (1, e))?;
                }
                Ok(String::new())
            }
            "cat" => self.cmd_cat(args, stdin),
            "cp" => self.cmd_cp(args),
            "mv" => self.cmd_mv(args),
            "rm" => self.cmd_rm(args),
            "chmod" => self.cmd_chmod(args),
            "echo" => {
                let (no_newline, rest) = if args.first().map(String::as_str) == Some("-n") {
                    (true, &args[1..])
                } else {
                    (false, args)
                };
                let _ = no_newline;
                Ok(rest.join(" "))
            }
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
                let lines: Vec<String> = text
                    .lines()
                    .enumerate()
                    .map(|(i, l)| format!("{:>4}  {l}", i + 1))
                    .collect();
                Ok(lines.join("\n"))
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
                    if k.is_empty()
                        || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    {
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
                    .map(|(i, cmd)| format!("{:>4}  {cmd}", i + 1))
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
                } else if COMMAND_LIST.iter().any(|(c, _, _)| *c == q) {
                    Ok(format!("/bin/{q}"))
                } else {
                    Err((1, format!("{q} no encontrado")))
                }
            }
            "whoami" => Ok(self
                .env
                .get("USER")
                .cloned()
                .unwrap_or_else(|| "guest".into())),
            "hostname" => Ok(self
                .env
                .get("HOSTNAME")
                .cloned()
                .unwrap_or_else(|| "terminal-wasm".into())),
            "uname" => {
                if args.first().map(String::as_str) == Some("-a") {
                    Ok("WasmOS terminal-wasm 0.2.0 wasm32-unknown-unknown Rust/WASM".into())
                } else {
                    Ok("WasmOS".into())
                }
            }
            "date" => Ok(format!("Tick lógico #{}", self.vfs.tick)),
            _ => Err((127, format!("Comando desconocido: {name}"))),
        }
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
                        "{}  {:>6}  {}",
                        node.format_mode(),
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
                            "{}  {:>6}  {}",
                            node.format_mode(),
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
            format!("Entradas directas: {}", self.vfs.children(&path).len())
        } else {
            let lines = match &node.kind {
                NodeKind::File(s) => s.lines().count(),
                NodeKind::Dir => 0,
            };
            format!("Líneas: {lines}")
        };
        Ok(format!(
            "Ruta:       {path}\nTipo:       {kind_label}\nPermisos:   {} ({:04o})\nTamaño:     {} bytes\n{extra}\nMarca:      tick #{}",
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
        for raw in dirs {
            if parents {
                self.vfs
                    .mkdir_p(&self.cwd, self.home(), raw)
                    .map_err(|e| (1, e))?;
            } else {
                let trimmed = raw.trim_end_matches('/');
                let candidate = if trimmed.is_empty() { raw } else { trimmed };
                let path = self
                    .vfs
                    .resolve(&self.cwd, self.home(), candidate)
                    .map_err(|e| (1, e))?;
                self.vfs.mkdir_single(path).map_err(|e| (1, e))?;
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
            return Err((2, "Uso: chmod <modo-octal> <ruta> (ej. chmod 755 script.sh)".into()));
        }
        let mode = u16::from_str_radix(&args[0], 8)
            .ok()
            .filter(|m| *m <= 0o777)
            .ok_or_else(|| (2, format!("Modo octal inválido: '{}' (usa 000..777)", args[0])))?;
        let path = self
            .vfs
            .resolve(&self.cwd, self.home(), &args[1])
            .map_err(|e| (1, e))?;
        let node = self
            .vfs
            .nodes
            .get_mut(&path)
            .ok_or_else(|| (1, format!("No existe la ruta: {path}")))?;
        node.mode = mode;
        node.modified_tick = self.vfs.tick;
        self.vfs.tick += 1;
        Ok(String::new())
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
}

fn man_page(cmd: &str) -> Option<String> {
    let page = match cmd {
        "ls" => "NOMBRE\n  ls - lista el contenido de directorios\n\nSINOPSIS\n  ls [-a] [-l] [ruta...]\n\nOPCIONES\n  -a  Incluye entradas ocultas (. y ..)\n  -l  Formato largo con permisos y tamaño en bytes",
        "cd" => "NOMBRE\n  cd - cambia el directorio de trabajo\n\nSINOPSIS\n  cd [directorio]\n\nDETALLES\n  Sin argumentos vuelve a $HOME (~). Con '-' regresa al directorio anterior ($OLDPWD).",
        "tree" => "NOMBRE\n  tree - visualiza la estructura en árbol\n\nSINOPSIS\n  tree [-L nivel] [ruta]\n\nOPCIONES\n  -L nivel  Limita la profundidad máxima de directorios",
        "find" => "NOMBRE\n  find - busca archivos y directorios recursivamente\n\nSINOPSIS\n  find [ruta] [-name patron] [-type f|d]\n\nEJEMPLOS\n  find / -name '*.txt'\n  find /docs -type f",
        "mkdir" => "NOMBRE\n  mkdir - crea directorios\n\nSINOPSIS\n  mkdir [-p] <dir...>\n\nOPCIONES\n  -p  Crea directorios padres necesarios sin error si ya existen",
        "rm" => "NOMBRE\n  rm - elimina archivos o directorios\n\nSINOPSIS\n  rm [-r] [-f] <ruta...>\n\nOPCIONES\n  -r  Elimina directorios y su contenido recursivamente\n  -f  Ignora archivos o rutas inexistentes",
        "cp" => "NOMBRE\n  cp - copia archivos o directorios\n\nSINOPSIS\n  cp [-r] <origen> <destino>",
        "mv" => "NOMBRE\n  mv - mueve o renombra archivos y directorios\n\nSINOPSIS\n  mv <origen> <destino>",
        "grep" => "NOMBRE\n  grep - busca líneas que coinciden con un texto\n\nSINOPSIS\n  grep [-i] [-n] [-v] <patron> [archivo...]\n\nOPCIONES\n  -i  Ignora mayúsculas/minúsculas\n  -n  Muestra número de línea\n  -v  Invierte la coincidencia",
        "wc" => "NOMBRE\n  wc - cuenta líneas, palabras y bytes\n\nSINOPSIS\n  wc [-l] [-w] [-c] [archivo...]",
        "chmod" => "NOMBRE\n  chmod - cambia permisos octales\n\nSINOPSIS\n  chmod <modo> <ruta>\n\nEJEMPLO\n  chmod 755 /home/guest/notas.txt",
        _ => {
            if let Some((_, usage, desc)) = COMMAND_LIST.iter().find(|(c, _, _)| *c == cmd) {
                return Some(format!("NOMBRE\n  {cmd} - {desc}\n\nSINOPSIS\n  {usage}"));
            }
            return None;
        }
    };
    Some(page.to_string())
}
