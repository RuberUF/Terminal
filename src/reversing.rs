use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ElfProfile {
    pub name: String,
    pub pie: bool,
    pub nx: bool,
    pub canary: bool,
    pub relro: String,
    pub cet: bool,
    pub entry: String,
    pub win_addr: Option<String>,
    pub overflow_offset: Option<usize>,
    pub flag: Option<String>,
}

pub fn parse_elf_profile(path: &str, content: &str) -> Option<ElfProfile> {
    if !content.starts_with("\x7fELF") {
        return None;
    }
    let meta = content
        .split('[')
        .nth(1)
        .and_then(|s| s.split(']').next())
        .unwrap_or("");

    let mut map = BTreeMap::new();
    for pair in meta.split('|') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(k.trim(), v.trim());
        }
    }

    let flag = content
        .find("FLAG{")
        .and_then(|idx| content[idx..].split('}').next().map(|s| format!("{s}}}")));

    Some(ElfProfile {
        name: path.rsplit('/').next().unwrap_or(path).to_string(),
        pie: map.get("PIE").copied() == Some("1"),
        nx: map.get("NX").copied() == Some("1"),
        canary: map.get("CANARY").copied() == Some("1"),
        relro: map.get("RELRO").copied().unwrap_or("Partial").to_string(),
        cet: map.get("CET").copied() == Some("1"),
        entry: map.get("ENTRY").copied().unwrap_or("0x401050").to_string(),
        win_addr: map.get("WIN").map(|s| (*s).to_string()),
        overflow_offset: map.get("BUF").and_then(|s| s.parse::<usize>().ok()),
        flag,
    })
}

pub fn format_checksec(path: &str, p: &ElfProfile) -> String {
    format!(
        "[*] '{path}'\n    Arch:       amd64-64-little\n    RELRO:      {}\n    Stack:      {}\n    NX:         {}\n    PIE:        {}\n    IBT/SHSTK:  {}",
        p.relro,
        if p.canary { "Canary found" } else { "No canary found" },
        if p.nx { "NX enabled" } else { "NX disabled (RWX stack)" },
        if p.pie { "PIE enabled" } else { "No PIE (0x400000)" },
        if p.cet { "CET / Shadow Stack enabled" } else { "Disabled" }
    )
}

pub fn format_readelf(p: &ElfProfile, mode: &str) -> String {
    match mode {
        "h" => format!(
            "ELF Header:\n  Magic:   7f 45 4c 46 02 01 01 00 00 00 00 00 00 00 00 00\n  Class:                             ELF64\n  Data:                              2's complement, little endian\n  Machine:                           Advanced Micro Devices X86-64\n  Type:                              {}\n  Entry point address:               {}",
            if p.pie { "DYN (Position-Independent Executable)" } else { "EXEC (Executable file)" },
            p.entry
        ),
        "S" => format!(
            "Section Headers:\n  [Nr] Name              Type             Address           Size\n  [ 1] .interp           PROGBITS         0x0000000000000318  0x00001c\n  [ 2] .text             PROGBITS         {}  0x000340\n  [ 3] .rodata           PROGBITS         0x0000000000402000  0x000120\n  [ 4] .got.plt          PROGBITS         0x0000000000404000  0x000048\n  [ 5] .data             PROGBITS         0x0000000000404050  0x000020\n  [ 6] .bss              NOBITS           0x0000000000404070  0x000080",
            p.entry
        ),
        _ => {
            let mut syms = vec![
                format!("Symbol table '.symtab' for {}:", p.name),
                "   Num:    Value          Size Type    Bind   Name".to_string(),
                format!("     1: {}    48 FUNC    GLOBAL _start", p.entry),
                "     2: 0000000000401136    64 FUNC    GLOBAL vuln".to_string(),
                "     3: 0000000000401176    32 FUNC    GLOBAL main".to_string(),
            ];
            if let Some(win) = &p.win_addr {
                syms.push(format!("     4: {win:<16}    42 FUNC    GLOBAL win"));
            }
            if p.name == "vault_rev" {
                syms.push("     4: 0000000000001120    58 FUNC    GLOBAL xor_verify".into());
            }
            syms.push("     5: 0000000000000000     0 FUNC    GLOBAL gets@GLIBC_2.2.5".into());
            syms.push("     6: 0000000000000000     0 FUNC    GLOBAL system@GLIBC_2.2.5".into());
            syms.join("\n")
        }
    }
}

pub fn format_objdump(p: &ElfProfile) -> String {
    if p.name == "vault_rev" {
        return "Disassembly of section .text:\n\n0000000000001120 <xor_verify>:\n  1120: 55                    push   rbp\n  1121: 48 89 e5              mov    rbp,rsp\n  1124: 80 34 07 5a           xor    BYTE PTR [rdi+rax*1],0x5a\n  1128: 48 83 c0 01           add    rax,0x1\n  112c: 75 f6                 jne    1124 <xor_verify+0x4>\n  112e: b8 01 00 00 00        mov    eax,0x1\n  1133: 5d                    pop    rbp\n  1134: c3                    ret".into();
    }
    if p.name == "heap_notes" {
        return "Disassembly of section .text:\n\n0000000000001140 <alloc_note>:\n  1140: f3 0f 1e fa           endbr64\n  1144: 55                    push   rbp\n  1145: 48 89 e5              mov    rbp,rsp\n  1148: bf 40 00 00 00        mov    edi,0x40\n  114d: e8 fe fe ff ff        call   malloc@plt\n  1152: 5d                    pop    rbp\n  1153: c3                    ret\n\n0000000000001160 <delete_note>:\n  1160: f3 0f 1e fa           endbr64\n  1164: e8 c7 fe ff ff        call   free@plt  ; pointer not nulled (UAF)\n  1169: c3                    ret".into();
    }
    let win_block = if let Some(win) = &p.win_addr {
        format!("\n\n{win} <win>:\n  401196: 55                    push   rbp\n  401197: 48 89 e5              mov    rbp,rsp\n  40119a: 48 8d 3d 63 0e 00 00  lea    rdi,[rip+0xe63]  # '/bin/sh'\n  4011a1: e8 9a fe ff ff        call   system@plt\n  4011a6: 5d                    pop    rbp\n  4011a7: c3                    ret")
    } else {
        String::new()
    };
    format!(
        "Disassembly of section .text:\n\n0000000000401136 <vuln>:\n  401136: 55                    push   rbp\n  401137: 48 89 e5              mov    rbp,rsp\n  40113a: 48 83 ec 40           sub    rsp,0x40        ; buffer 64 bytes + saved RBP (8) = offset 72\n  40113e: 48 8d 45 c0           lea    rax,[rbp-0x40]\n  401142: 48 89 c7              mov    rdi,rax\n  401145: e8 e6 fe ff ff        call   gets@plt        ; <-- buffer overflow sin límites\n  40114a: c9                    leave\n  40114b: c3                    ret\n\n0000000000401176 <main>:\n  401176: 55                    push   rbp\n  401177: 48 89 e5              mov    rbp,rsp\n  40117a: e8 b7 ff ff ff        call   401136 <vuln>\n  40117f: b8 00 00 00 00        mov    eax,0x0\n  401184: 5d                    pop    rbp\n  401185: c3                    ret{win_block}"
    )
}

pub fn format_rop_gadgets(p: &ElfProfile) -> String {
    let base = if p.pie { "0x000000000000" } else { "0x000000000040" };
    format!(
        "Gadgets encontrados en {}:\n{base}1016 : ret\n{base}114a : leave ; ret\n{base}123b : pop rdi ; ret\n{base}1239 : pop rsi ; pop r15 ; ret\n{base}1241 : pop rbp ; ret\n{base}1280 : xor eax, eax ; ret\n{base}1294 : syscall ; ret",
        p.name
    )
}

pub fn generate_cyclic(len: usize) -> String {
    let mut out = String::with_capacity(len);
    for a in b'a'..=b'z' {
        for b in b'a'..=b'z' {
            for c in b'a'..=b'z' {
                for d in b'a'..=b'z' {
                    for ch in [a, b, c, d] {
                        if out.len() >= len {
                            return out;
                        }
                        out.push(ch as char);
                    }
                }
            }
        }
    }
    out
}

pub fn find_cyclic_offset(needle: &str) -> Option<usize> {
    let hay = generate_cyclic(4096);
    if let Some(hex_str) = needle.strip_prefix("0x") {
        if let Ok(val) = u64::from_str_radix(hex_str, 16) {
            let bytes = val.to_le_bytes();
            let ascii: String = bytes
                .iter()
                .take_while(|&&b| b != 0)
                .map(|&b| b as char)
                .collect();
            if ascii.len() >= 4 {
                return hay.find(&ascii[..4]);
            }
        }
    }
    hay.find(needle)
}

pub fn format_xxd(data: &[u8]) -> String {
    let mut lines = Vec::new();
    for (idx, chunk) in data.chunks(16).take(64).enumerate() {
        let mut hex_part = String::new();
        let mut ascii_part = String::new();
        for (j, b) in chunk.iter().enumerate() {
            hex_part.push_str(&format!("{b:02x}"));
            if j % 2 == 1 {
                hex_part.push(' ');
            }
            ascii_part.push(if b.is_ascii_graphic() || *b == b' ' {
                *b as char
            } else {
                '.'
            });
        }
        lines.push(format!("{:08x}: {:<40} {ascii_part}", idx * 16, hex_part));
    }
    if data.len() > 1024 {
        lines.push(format!("... ({} bytes más omitidos)", data.len() - 1024));
    }
    lines.join("\n")
}

pub fn format_strings(data: &[u8], min_len: usize) -> String {
    let mut out = Vec::new();
    let mut cur = String::new();
    for &b in data {
        if (0x20..=0x7e).contains(&b) {
            cur.push(b as char);
        } else {
            if cur.len() >= min_len {
                out.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= min_len {
        out.push(cur);
    }
    out.join("\n")
}
