use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

enum Token {
    Word(String),
    Redirect(bool), // true for append
}

// Only a standalone, unquoted > or >> is an operator. A tag such as <b>
// stays a word, and an explicitly quoted ">" stays a word too.
fn tokenize(input: &str) -> Result<Vec<Token>, ()> {
    let mut tokens = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    let mut quoted = false;
    for ch in input.chars().chain(std::iter::once(' ')) {
        if let Some(end) = quote {
            if ch == end {
                quote = None;
            } else {
                word.push(ch);
            }
        } else if ch == '\'' || ch == '"' {
            quote = Some(ch);
            quoted = true;
        } else if ch.is_whitespace() {
            if quoted || !word.is_empty() {
                let token = match (quoted, word.as_str()) {
                    (false, ">") => Token::Redirect(false),
                    (false, ">>") => Token::Redirect(true),
                    _ => Token::Word(std::mem::take(&mut word)),
                };
                tokens.push(token);
                word.clear();
                quoted = false;
            }
        } else {
            word.push(ch);
        }
    }
    quote.is_none().then_some(tokens).ok_or(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    Dir,
    File(String),
}

#[wasm_bindgen]
pub struct Session {
    cwd: String,
    nodes: BTreeMap<String, Node>,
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
            cwd: "/".into(),
            failed: false,
            nodes: BTreeMap::from([
                ("/".into(), Node::Dir),
                ("/flag.txt".into(), Node::File("FLAG{nocnoc_noc}".into())),
                ("/readme.txt".into(), Node::File("welcome :3".into())),
            ]),
        }
    }

    pub fn cwd(&self) -> String {
        self.cwd.clone()
    }

    /// Total files and directories below the filesystem root.
    pub fn entry_count(&self) -> usize {
        self.nodes.len() - 1
    }

    /// Whether the most recent execute call returned a command error.
    pub fn failed(&self) -> bool {
        self.failed
    }

    pub fn execute(&mut self, input: &str) -> String {
        let result = self.run(input);
        self.failed = result.is_err();
        result.unwrap_or_else(|message| message)
    }
}

const COMMANDS: &[&str] = &[
    "help",
    "ls [ruta]",
    "tree [ruta]",
    "cat archivo",
    "pwd",
    "cd directorio",
    "mkdir directorio",
    "touch archivo",
    "rm archivo",
    "echo [texto] [> archivo | >> archivo]",
];

impl Session {
    fn require_dir(&self, path: &str) -> Result<(), String> {
        match self.nodes.get(path) {
            Some(Node::Dir) => Ok(()),
            Some(Node::File(_)) => Err(format!("No es un directorio: {path}")),
            None => Err(format!("No existe el directorio: {path}")),
        }
    }

    // Validate each directory before stepping through it, even before `..`.
    fn resolve(&self, path: &str) -> Result<String, String> {
        if path.is_empty() {
            return Err("La ruta está vacía".into());
        }
        let mut current = if path.starts_with('/') {
            "/".into()
        } else {
            self.cwd()
        };
        for part in path.split('/').filter(|part| !part.is_empty()) {
            self.require_dir(&current)?;
            match part {
                "." => (),
                ".." => current.truncate(current.rfind('/').unwrap().max(1)),
                name => {
                    if current != "/" {
                        current.push('/');
                    }
                    current.push_str(name);
                }
            }
        }
        if path.ends_with('/') {
            self.require_dir(&current)?;
        }
        Ok(current)
    }

    fn children(&self, path: &str) -> Vec<&str> {
        let prefix = format!("{}/", path.trim_end_matches('/'));
        self.nodes
            .range(prefix.clone()..)
            .map(|(key, _)| key)
            .take_while(|key| key.starts_with(&prefix))
            .map(|key| &key[prefix.len()..])
            .filter(|name| !name.is_empty() && !name.contains('/'))
            .collect()
    }

    fn append_tree(&self, path: &str, prefix: &str, lines: &mut Vec<String>) {
        let children = self.children(path);
        for (i, name) in children.iter().enumerate() {
            let last = i + 1 == children.len();
            let branch = if last { "└── " } else { "├── " };
            let child = format!("{}/{name}", path.trim_end_matches('/'));
            if matches!(self.nodes.get(&child), Some(Node::Dir)) {
                lines.push(format!("{prefix}{branch}{name}/"));
                let indent = if last { "    " } else { "│   " };
                self.append_tree(&child, &format!("{prefix}{indent}"), lines);
            } else {
                lines.push(format!("{prefix}{branch}{name}"));
            }
        }
    }

    fn file_mut(&mut self, path: String) -> Result<&mut String, String> {
        if matches!(self.nodes.get(&path), Some(Node::Dir)) {
            return Err(format!("Es un directorio: {path}"));
        }
        match self
            .nodes
            .entry(path)
            .or_insert_with(|| Node::File(String::new()))
        {
            Node::File(contents) => Ok(contents),
            Node::Dir => unreachable!(),
        }
    }

    fn run(&mut self, input: &str) -> Result<String, String> {
        let tokens = tokenize(input).map_err(|_| "Falta cerrar una comilla")?;
        let mut words = Vec::new();
        let mut tokens = tokens.iter();
        let mut destination = None;
        while let Some(token) = tokens.next() {
            match token {
                Token::Word(word) => words.push(word.as_str()),
                Token::Redirect(append) => match tokens.as_slice() {
                    [Token::Word(name)] if words.first() == Some(&"echo") => {
                        destination = Some((name, *append));
                        break;
                    }
                    _ => return Err("Uso: echo [texto] > archivo o echo [texto] >> archivo".into()),
                },
            }
        }
        match words.as_slice() {
            [] => (),
            ["help"] => return Ok(format!("Comandos disponibles:\n{}", COMMANDS.join("\n"))),
            ["pwd"] => return Ok(self.cwd()),
            ["ls"] | ["ls", _] => {
                let path = self.resolve(words.get(1).copied().unwrap_or("."))?;
                self.require_dir(&path)?;
                return Ok(self.children(&path).join(" "));
            }
            ["tree"] | ["tree", _] => {
                let path = self.resolve(words.get(1).copied().unwrap_or("."))?;
                self.require_dir(&path)?;
                let mut lines = vec![path.clone()];
                self.append_tree(&path, "", &mut lines);
                return Ok(lines.join("\n"));
            }
            ["cd", path] => {
                let path = self.resolve(path)?;
                self.require_dir(&path)?;
                self.cwd = path;
            }
            ["mkdir", path] => {
                let trimmed = path.trim_end_matches('/');
                let path = self.resolve(if trimmed.is_empty() { path } else { trimmed })?;
                if self.nodes.contains_key(&path) {
                    return Err(format!("Ya existe: {path}"));
                }
                self.nodes.insert(path, Node::Dir);
            }
            ["touch", path] => {
                self.file_mut(self.resolve(path)?)?;
            }
            [command @ ("cat" | "rm"), path] => {
                let path = self.resolve(path)?;
                match self.nodes.get(&path) {
                    Some(Node::File(text)) if *command == "cat" => return Ok(text.clone()),
                    Some(Node::File(_)) => {
                        self.nodes.remove(&path);
                    }
                    Some(Node::Dir) => return Err(format!("Es un directorio: {path}")),
                    None => return Err(format!("No existe el archivo: {path}")),
                }
            }
            ["echo", args @ ..] => {
                let output = args.join(" ");
                if let Some((name, append)) = destination {
                    let file = self.file_mut(self.resolve(name)?)?;
                    if !append {
                        file.clear();
                    }
                    file.push_str(&output);
                } else {
                    return Ok(output);
                }
            }
            [command, ..] => {
                if let Some(usage) = COMMANDS
                    .iter()
                    .find(|usage| usage.split_whitespace().next() == Some(command))
                {
                    return Err(format!("Uso: {usage}"));
                }
                return Err(format!("Comando desconocido: {command}"));
            }
        }
        Ok(String::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_session_and_help() {
        let mut s = Session::new();
        assert_eq!(s.execute("ls"), "flag.txt readme.txt");
        assert_eq!(s.execute("cat flag.txt"), "FLAG{nocnoc_noc}");
        assert_eq!(s.execute("cat readme.txt"), "welcome :3");
        assert_eq!(s.execute("  "), "");
        assert!(s.execute("bogus").contains("desconocido"));
        let help = s.execute("help");
        for usage in COMMANDS {
            assert!(help.lines().any(|line| line == *usage));
        }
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
        }
        assert_eq!(s.cwd(), "/my dir");
        assert_eq!(s.execute("pwd"), "/my dir");
        assert_eq!(s.execute("ls /"), "flag.txt my dir readme.txt");
        assert_eq!(s.execute("ls ./a/.."), "a z");
        assert_eq!(s.execute("ls a"), "nested");
        assert_eq!(s.execute("rm ./a/nested"), "");
        assert_eq!(s.execute("ls a"), "");
        assert_eq!(s.execute("cd /../../"), "");
        assert_eq!(s.cwd(), "/");
    }

    #[test]
    fn quoted_redirects_and_plain_text() {
        let mut s = Session::new();
        assert_eq!(
            s.execute("echo <b>x</b> '&' '>' \"two  words\" > 'my file'"),
            ""
        );
        assert_eq!(s.execute("echo '>>' >> 'my file'"), "");
        assert_eq!(s.execute("touch 'my file'"), "");
        assert_eq!(s.execute("cat 'my file'"), "<b>x</b> & > two  words>>");
        assert_eq!(s.execute("echo '<br>\n&' > 'my file'"), "");
        assert_eq!(s.execute("cat 'my file'"), "<br>\n&");
        assert_eq!(s.execute("echo 'a b'"), "a b");
    }

    #[test]
    fn errors_preserve_files_directories_and_cwd() {
        let mut s = Session::new();
        assert_eq!(s.execute("mkdir d"), "");
        assert_eq!(s.execute("cd d"), "");
        let before = s.nodes.clone();
        for command in ["cd", "mkdir", "touch", "cat", "rm"] {
            assert!(s.execute(command).starts_with("Uso:"));
        }
        for input in [
            "rm /",
            "rm .",
            "rm missing",
            "touch /",
            "cd missing",
            "cd /flag.txt",
            "cat .",
            "ls /flag.txt",
            "mkdir .",
            "mkdir /flag.txt",
            "touch x/",
            "mkdir missing/../x",
            "rm missing/../../flag.txt",
            "touch /flag.txt/../x",
            "echo x > missing/../../readme.txt",
            "echo x > /flag.txt/.",
            "echo x > .",
            "echo x >",
            "echo x > /flag.txt extra",
            "echo > a > b",
            "echo 'x > /flag.txt",
            "cd / > x",
        ] {
            assert!(!s.execute(input).is_empty(), "{input}");
            assert_eq!(s.nodes, before, "{input}");
            assert_eq!(s.cwd(), "/d", "{input}");
        }
    }

    #[test]
    fn sessions_are_independent() {
        let mut a = Session::new();
        let mut b = Session::new();
        assert_eq!(a.execute("mkdir private"), "");
        assert_eq!(a.execute("cd private"), "");
        assert_eq!(a.execute("echo changed > /readme.txt"), "");
        assert_eq!(b.cwd(), "/");
        assert_eq!(b.execute("ls"), "flag.txt readme.txt");
        assert_eq!(b.execute("cat readme.txt"), "welcome :3");
    }
}
