use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Separator {
    Seq, // ;
    And, // &&
    Or,  // ||
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redirect {
    pub target: String,
    pub append: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleCommand {
    pub args: Vec<String>,
    pub redirect: Option<Redirect>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipeline {
    pub commands: Vec<SimpleCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawChainItem {
    pub raw_pipeline: String,
    pub next_op: Option<Separator>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RawToken {
    Word { value: String, quoted: bool },
    Pipe,
    Redirect { append: bool },
}

pub fn split_chain(input: &str) -> Result<Vec<RawChainItem>, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut items = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if let Some(q) = quote {
            current.push(ch);
            if ch == q {
                quote = None;
            } else if q == '"' && ch == '\\' && i + 1 < chars.len() {
                current.push(chars[i + 1]);
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }

        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                current.push(ch);
                i += 1;
            }
            '\\' => {
                if i + 1 >= chars.len() {
                    return Err("Escape incompleto al final de la línea".into());
                }
                current.push(ch);
                current.push(chars[i + 1]);
                i += 2;
            }
            '#' if current.trim().is_empty() || current.ends_with(char::is_whitespace) => {
                break;
            }
            ';' => {
                let trimmed = current.trim().to_string();
                current.clear();
                if !trimmed.is_empty() {
                    items.push(RawChainItem {
                        raw_pipeline: trimmed,
                        next_op: Some(Separator::Seq),
                    });
                }
                i += 1;
            }
            '&' if i + 1 < chars.len() && chars[i + 1] == '&' => {
                let trimmed = current.trim().to_string();
                current.clear();
                if trimmed.is_empty() {
                    return Err("Error de sintaxis cerca de '&&'".into());
                }
                items.push(RawChainItem {
                    raw_pipeline: trimmed,
                    next_op: Some(Separator::And),
                });
                i += 2;
            }
            '|' if i + 1 < chars.len() && chars[i + 1] == '|' => {
                let trimmed = current.trim().to_string();
                current.clear();
                if trimmed.is_empty() {
                    return Err("Error de sintaxis cerca de '||'".into());
                }
                items.push(RawChainItem {
                    raw_pipeline: trimmed,
                    next_op: Some(Separator::Or),
                });
                i += 2;
            }
            _ => {
                current.push(ch);
                i += 1;
            }
        }
    }

    if quote.is_some() {
        return Err("Falta cerrar una comilla".into());
    }

    let trimmed = current.trim().to_string();
    if !trimmed.is_empty() {
        items.push(RawChainItem {
            raw_pipeline: trimmed,
            next_op: None,
        });
    } else if let Some(last) = items.last() {
        if matches!(last.next_op, Some(Separator::And | Separator::Or)) {
            return Err("Falta un comando después de '&&' o '||'".into());
        }
    }

    Ok(items)
}

fn expand_var_at(chars: &[char], idx: usize, env: &BTreeMap<String, String>) -> Option<(String, usize)> {
    if idx + 1 >= chars.len() {
        return None;
    }
    if chars[idx + 1] == '{' {
        if let Some(end) = chars[idx + 2..].iter().position(|&c| c == '}') {
            if end > 0 {
                let key: String = chars[idx + 2..idx + 2 + end].iter().collect();
                let val = env.get(&key).cloned().unwrap_or_default();
                return Some((val, idx + 3 + end));
            }
        }
        return None;
    }
    if chars[idx + 1].is_ascii_alphanumeric() || chars[idx + 1] == '_' {
        let mut j = idx + 1;
        while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
            j += 1;
        }
        let key: String = chars[idx + 1..j].iter().collect();
        let val = env.get(&key).cloned().unwrap_or_default();
        return Some((val, j));
    }
    None
}

fn tokenize(input: &str, env: &BTreeMap<String, String>) -> Result<Vec<RawToken>, String> {
    let mut tokens = Vec::new();
    let mut word = String::new();
    let mut has_word = false;
    let mut any_quoted = false;
    let mut quote: Option<char> = None;

    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    let flush_word = |tokens: &mut Vec<RawToken>,
                      word: &mut String,
                      has_word: &mut bool,
                      any_quoted: &mut bool| {
        if *has_word {
            tokens.push(RawToken::Word {
                value: std::mem::take(word),
                quoted: *any_quoted,
            });
            *has_word = false;
            *any_quoted = false;
        }
    };

    while i < chars.len() {
        let ch = chars[i];
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else if q == '"' && ch == '\\' && i + 1 < chars.len() {
                let next = chars[i + 1];
                match next {
                    '"' | '\\' | '$' => {
                        word.push(next);
                        i += 2;
                        continue;
                    }
                    'n' => {
                        word.push('\n');
                        i += 2;
                        continue;
                    }
                    't' => {
                        word.push('\t');
                        i += 2;
                        continue;
                    }
                    _ => word.push(ch),
                }
            } else if q == '"' && ch == '$' {
                if let Some((val, next_i)) = expand_var_at(&chars, i, env) {
                    word.push_str(&val);
                    i = next_i;
                    continue;
                }
                word.push(ch);
            } else {
                word.push(ch);
            }
            i += 1;
            continue;
        }

        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                has_word = true;
                any_quoted = true;
                i += 1;
            }
            '\\' => {
                if i + 1 < chars.len() {
                    let next = chars[i + 1];
                    match next {
                        'n' => word.push('\n'),
                        't' => word.push('\t'),
                        _ => word.push(next),
                    }
                    has_word = true;
                    any_quoted = true;
                    i += 2;
                } else {
                    return Err("Escape incompleto al final de la línea".into());
                }
            }
            c if c.is_whitespace() => {
                flush_word(&mut tokens, &mut word, &mut has_word, &mut any_quoted);
                i += 1;
            }
            '|' => {
                flush_word(&mut tokens, &mut word, &mut has_word, &mut any_quoted);
                tokens.push(RawToken::Pipe);
                i += 1;
            }
            '>' => {
                flush_word(&mut tokens, &mut word, &mut has_word, &mut any_quoted);
                if i + 1 < chars.len() && chars[i + 1] == '>' {
                    tokens.push(RawToken::Redirect { append: true });
                    i += 2;
                } else {
                    tokens.push(RawToken::Redirect { append: false });
                    i += 1;
                }
            }
            '$' => {
                if let Some((val, next_i)) = expand_var_at(&chars, i, env) {
                    word.push_str(&val);
                    has_word = true;
                    i = next_i;
                    continue;
                }
                word.push('$');
                has_word = true;
                i += 1;
            }
            _ => {
                word.push(ch);
                has_word = true;
                i += 1;
            }
        }
    }

    if quote.is_some() {
        return Err("Falta cerrar una comilla".into());
    }
    flush_word(&mut tokens, &mut word, &mut has_word, &mut any_quoted);
    Ok(tokens)
}

pub fn parse_pipeline(
    input: &str,
    env: &BTreeMap<String, String>,
    aliases: &BTreeMap<String, String>,
) -> Result<Pipeline, String> {
    let tokens = tokenize(input, env)?;
    let mut pipeline_cmds: Vec<SimpleCommand> = Vec::new();
    let mut current_args: Vec<String> = Vec::new();
    let mut current_redirect: Option<Redirect> = None;

    let mut i = 0;
    while i < tokens.len() {
        match &tokens[i] {
            RawToken::Word { value, quoted } => {
                if current_args.is_empty() && !quoted {
                    if let Some(alias_body) = aliases.get(value) {
                        let alias_tokens = tokenize(alias_body, env)?;
                        for at in alias_tokens {
                            if let RawToken::Word { value: av, .. } = at {
                                current_args.push(av);
                            } else {
                                return Err("Alias no puede contener operadores complejos".into());
                            }
                        }
                        i += 1;
                        continue;
                    }
                }
                current_args.push(value.clone());
            }
            RawToken::Redirect { append } => {
                if current_args.is_empty() {
                    return Err("Falta el comando antes de la redirección".into());
                }
                if current_redirect.is_some() {
                    return Err("Solo se permite una redirección por comando".into());
                }
                match tokens.get(i + 1) {
                    Some(RawToken::Word { value, .. }) => {
                        current_redirect = Some(Redirect {
                            target: value.clone(),
                            append: *append,
                        });
                        i += 1;
                    }
                    _ => return Err("Falta el archivo destino después de > o >>".into()),
                }
            }
            RawToken::Pipe => {
                if current_args.is_empty() {
                    return Err("Error de sintaxis cerca de '|'".into());
                }
                if current_redirect.is_some() {
                    return Err("No se puede combinar redirección intermedia con '|'".into());
                }
                pipeline_cmds.push(SimpleCommand {
                    args: std::mem::take(&mut current_args),
                    redirect: current_redirect.take(),
                });
            }
        }
        i += 1;
    }

    if !current_args.is_empty() {
        pipeline_cmds.push(SimpleCommand {
            args: current_args,
            redirect: current_redirect,
        });
    } else if !pipeline_cmds.is_empty() {
        return Err("Tubería incompleta al final del comando".into());
    }

    Ok(Pipeline {
        commands: pipeline_cmds,
    })
}
