mod commands;
mod parser;
mod vfs;

use commands::{ShellState, COMMAND_LIST};
use parser::split_chain;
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

    /// Total files and directories below the filesystem root.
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

    /// Whether the most recent execute call returned a command error.
    pub fn failed(&self) -> bool {
        self.failed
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

    /// Reads a file directly for the sidebar inspector.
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
            _ => String::new(),
        }
    }

    /// Returns JSON array of entries for the current directory (or specified path) for UI explorer.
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
                    "{{\"name\":\"{}\",\"path\":\"{}\",\"isDir\":{},\"bytes\":{},\"mode\":\"{}\"}}",
                    escape_json(name),
                    escape_json(&full),
                    node.is_dir(),
                    node.byte_len(),
                    node.format_mode()
                ));
            }
        }
        format!("[{}]", items.join(","))
    }

    /// Exports the virtual filesystem snapshot as JSON.
    pub fn export_snapshot_json(&self) -> String {
        let mut entries = Vec::new();
        for (path, node) in &self.state.vfs.nodes {
            let content_field = match &node.kind {
                NodeKind::Dir => "\"type\":\"dir\"".to_string(),
                NodeKind::File(text) => {
                    format!("\"type\":\"file\",\"content\":\"{}\"", escape_json(text))
                }
            };
            entries.push(format!(
                "{{\"path\":\"{}\",{content_field},\"mode\":{}}}",
                escape_json(path),
                node.mode
            ));
        }
        format!(
            "{{\"cwd\":\"{}\",\"entries\":[{}]}}",
            escape_json(&self.state.cwd),
            entries.join(",")
        )
    }

    /// Tab-completion helper returning newline-separated candidate completions for the current token.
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
    fn seeded_session_and_help() {
        let mut s = Session::new();
        assert!(s.execute("ls").contains("flag.txt"));
        assert_eq!(s.execute("cat flag.txt"), "FLAG{nocnoc_noc}");
        assert_eq!(s.execute("cat readme.txt"), "welcome :3");
        assert_eq!(s.execute("  "), "");
        assert!(s.execute("bogus").contains("desconocido"));
        assert_eq!(s.last_exit_code(), 127);
        assert!(s.execute("help").contains("grep"));
    }

    #[test]
    fn navigation_and_sorted_immediate_children() {
        let mut s = Session::new();
        for input in [
            "mkdir 'my dir/'",
            "cd 'my dir'",
            "touch z",
            "mkdir a",
            "touch a/nested",
        ] {
            assert_eq!(s.execute(input), "", "{input}");
            assert!(!s.failed(), "{input}");
        }
        assert_eq!(s.cwd(), "/my dir");
        assert_eq!(s.execute("pwd"), "/my dir");
        assert_eq!(s.execute("ls ./a/.."), "a/  z");
        assert_eq!(s.execute("ls a"), "nested");
        assert_eq!(s.execute("rm ./a/nested"), "");
        assert_eq!(s.execute("ls a"), "");
        assert_eq!(s.execute("cd /../../"), "");
        assert_eq!(s.cwd(), "/");
    }

    #[test]
    fn pipes_chaining_env_and_text_tools() {
        let mut s = Session::new();
        assert_eq!(s.execute("export GREETING=hola && echo \"$GREETING mundo\""), "hola mundo");
        assert_eq!(
            s.execute("echo 'b\na\nb\nc' > list.txt && sort -u list.txt | wc -l"),
            "3"
        );
        assert_eq!(s.execute("cat list.txt | grep -n b"), "1:b\n3:b");
        assert_eq!(s.execute("cat missing || echo recuperado"), "recuperado");
        assert_eq!(s.last_exit_code(), 0);
    }

    #[test]
    fn cp_mv_find_chmod_and_errors() {
        let mut s = Session::new();
        assert_eq!(s.execute("mkdir -p work/sub && echo data > work/sub/a.txt"), "");
        assert_eq!(s.execute("cp -r work backup"), "");
        assert_eq!(s.execute("cat backup/sub/a.txt"), "data");
        assert_eq!(s.execute("mv backup/sub/a.txt backup/b.txt"), "");
        assert_eq!(s.execute("find backup -name '*.txt'"), "/backup/b.txt");
        assert_eq!(s.execute("chmod 755 backup/b.txt"), "");
        assert!(s.execute("ls -l backup/b.txt").starts_with("-rwxr-xr-x"));
        assert!(s.execute("rm /").contains("raíz"));
        assert!(s.failed());
    }
}
