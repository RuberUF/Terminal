use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ElfPhdr {
    pub p_type: String,
    pub offset: u64,
    pub vaddr: u64,
    pub filesz: u64,
    pub memsz: u64,
    pub flags: String,
}

#[derive(Debug, Clone)]
pub struct ElfSection {
    pub name: String,
    pub s_type: String,
    pub addr: u64,
    pub offset: u64,
    pub size: u64,
    pub flags: String,
}

#[derive(Debug, Clone)]
pub struct ElfSymbol {
    pub value: u64,
    pub size: u64,
    pub sym_type: String,
    pub bind: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ElfProfile {
    pub name: String,
    pub is_real: bool,
    pub arch: String,
    pub class_label: String,
    pub endian_label: String,
    pub e_type: String,
    pub pie: bool,
    pub nx: bool,
    pub canary: bool,
    pub relro: String,
    pub cet: bool,
    pub stripped: bool,
    pub interp: Option<String>,
    pub entry: String,
    pub win_addr: Option<String>,
    pub overflow_offset: Option<usize>,
    pub flag: Option<String>,
    pub challenge_kind: Option<String>,
    pub phdrs: Vec<ElfPhdr>,
    pub sections: Vec<ElfSection>,
    pub symbols: Vec<ElfSymbol>,
    pub rop_gadgets: Vec<String>,
    pub disass_text: Option<String>,
}

fn read_u16(data: &[u8], off: usize, le: bool) -> Option<u16> {
    let b = data.get(off..off + 2)?;
    Some(if le {
        u16::from_le_bytes([b[0], b[1]])
    } else {
        u16::from_be_bytes([b[0], b[1]])
    })
}

fn read_u32(data: &[u8], off: usize, le: bool) -> Option<u32> {
    let b = data.get(off..off + 4)?;
    Some(if le {
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    } else {
        u32::from_be_bytes([b[0], b[1], b[2], b[3]])
    })
}

fn read_u64(data: &[u8], off: usize, le: bool) -> Option<u64> {
    let b = data.get(off..off + 8)?;
    Some(if le {
        u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
    } else {
        u64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
    })
}

fn read_cstr(data: &[u8], off: usize) -> String {
    if off >= data.len() {
        return String::new();
    }
    let slice = &data[off..];
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len()).min(256);
    String::from_utf8_lossy(&slice[..end]).to_string()
}

fn format_p_flags(f: u32) -> String {
    format!(
        "{}{}{}",
        if f & 4 != 0 { 'R' } else { ' ' },
        if f & 2 != 0 { 'W' } else { ' ' },
        if f & 1 != 0 { 'E' } else { ' ' }
    )
}

fn format_sh_flags(f: u64) -> String {
    let mut s = String::new();
    if f & 0x1 != 0 { s.push('W'); }
    if f & 0x2 != 0 { s.push('A'); }
    if f & 0x4 != 0 { s.push('X'); }
    if s.is_empty() { "-".into() } else { s }
}

fn phdr_type_name(t: u32) -> String {
    match t {
        0 => "NULL".into(),
        1 => "LOAD".into(),
        2 => "DYNAMIC".into(),
        3 => "INTERP".into(),
        4 => "NOTE".into(),
        5 => "SHLIB".into(),
        6 => "PHDR".into(),
        7 => "TLS".into(),
        0x6474e550 => "GNU_EH_FRAME".into(),
        0x6474e551 => "GNU_STACK".into(),
        0x6474e552 => "GNU_RELRO".into(),
        0x6474e553 => "GNU_PROPERTY".into(),
        _ => format!("0x{t:08x}"),
    }
}

fn shdr_type_name(t: u32) -> String {
    match t {
        0 => "NULL".into(),
        1 => "PROGBITS".into(),
        2 => "SYMTAB".into(),
        3 => "STRTAB".into(),
        4 => "RELA".into(),
        5 => "HASH".into(),
        6 => "DYNAMIC".into(),
        7 => "NOTE".into(),
        8 => "NOBITS".into(),
        9 => "REL".into(),
        11 => "DYNSYM".into(),
        14 => "INIT_ARRAY".into(),
        15 => "FINI_ARRAY".into(),
        0x6ffffff6 => "GNU_HASH".into(),
        0x6ffffffe => "VERNEED".into(),
        0x6fffffff => "VERSYM".into(),
        _ => format!("0x{t:x}"),
    }
}

fn machine_name(m: u16) -> String {
    match m {
        0x03 => "x86 (i386)".into(),
        0x28 => "ARM".into(),
        0x3e => "x86-64".into(),
        0xb7 => "AArch64".into(),
        0xf3 => "RISC-V".into(),
        _ => format!("machine(0x{m:x})"),
    }
}

pub fn parse_elf_profile(path: &str, data: &[u8]) -> Option<ElfProfile> {
    if !data.starts_with(b"\x7fELF") {
        return None;
    }
    if data.get(8) == Some(&b'[') {
        return parse_synthetic_elf(path, &String::from_utf8_lossy(data));
    }
    parse_real_elf(path, data)
}

fn parse_synthetic_elf(path: &str, content: &str) -> Option<ElfProfile> {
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
    let name = path.rsplit('/').next().unwrap_or(path).to_string();
    let pie = map.get("PIE").copied() == Some("1");
    let kind = map.get("KIND").map(|s| (*s).to_string());
    let entry = map.get("ENTRY").copied().unwrap_or("0x401050").to_string();
    let entry_u64 = u64::from_str_radix(entry.trim_start_matches("0x"), 16).unwrap_or(0x401050);
    let win_addr = map.get("WIN").map(|s| (*s).to_string());

    let phdrs = vec![
        ElfPhdr { p_type: "PHDR".into(), offset: 0x40, vaddr: 0x400040, filesz: 0x1f8, memsz: 0x1f8, flags: "R  ".into() },
        ElfPhdr { p_type: "INTERP".into(), offset: 0x318, vaddr: 0x400318, filesz: 0x1c, memsz: 0x1c, flags: "R  ".into() },
        ElfPhdr { p_type: "LOAD".into(), offset: 0x1000, vaddr: if pie { 0x1000 } else { 0x401000 }, filesz: 0x540, memsz: 0x540, flags: "R E".into() },
        ElfPhdr { p_type: "GNU_STACK".into(), offset: 0, vaddr: 0, filesz: 0, memsz: 0, flags: if map.get("NX").copied() == Some("1") { "RW ".into() } else { "RWE".into() } },
        ElfPhdr { p_type: "GNU_RELRO".into(), offset: 0x3df0, vaddr: 0x403df0, filesz: 0x210, memsz: 0x210, flags: "R  ".into() },
    ];

    let sections = vec![
        ElfSection { name: ".interp".into(), s_type: "PROGBITS".into(), addr: 0x400318, offset: 0x318, size: 0x1c, flags: "A".into() },
        ElfSection { name: ".text".into(), s_type: "PROGBITS".into(), addr: entry_u64, offset: 0x1050, size: 0x340, flags: "AX".into() },
        ElfSection { name: ".rodata".into(), s_type: "PROGBITS".into(), addr: 0x402000, offset: 0x2000, size: 0x120, flags: "A".into() },
        ElfSection { name: ".got.plt".into(), s_type: "PROGBITS".into(), addr: 0x404000, offset: 0x4000, size: 0x48, flags: "WA".into() },
        ElfSection { name: ".data".into(), s_type: "PROGBITS".into(), addr: 0x404050, offset: 0x4050, size: 0x20, flags: "WA".into() },
        ElfSection { name: ".bss".into(), s_type: "NOBITS".into(), addr: 0x404070, offset: 0x4070, size: 0x80, flags: "WA".into() },
    ];

    let mut symbols = vec![
        ElfSymbol { value: entry_u64, size: 48, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "_start".into() },
        ElfSymbol { value: 0x401136, size: 64, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "vuln".into() },
        ElfSymbol { value: 0x401176, size: 32, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "main".into() },
    ];
    if let Some(w) = &win_addr {
        let wv = u64::from_str_radix(w.trim_start_matches("0x"), 16).unwrap_or(0x401196);
        symbols.push(ElfSymbol { value: wv, size: 42, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "win".into() });
    }
    if name == "vault_rev" {
        symbols.push(ElfSymbol { value: 0x1120, size: 58, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "xor_verify".into() });
    }
    if name == "rop_gate" {
        symbols.push(ElfSymbol { value: 0x401090, size: 16, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "system@plt".into() });
        symbols.push(ElfSymbol { value: 0x402040, size: 8, sym_type: "OBJECT".into(), bind: "GLOBAL".into(), name: "bin_sh_str".into() });
    }
    if name == "kvuln.ko" {
        symbols.push(ElfSymbol { value: 0xffffffffc0001080, size: 96, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "kvuln_ioctl".into() });
        symbols.push(ElfSymbol { value: 0, size: 0, sym_type: "NOTYPE".into(), bind: "GLOBAL".into(), name: "commit_creds".into() });
        symbols.push(ElfSymbol { value: 0, size: 0, sym_type: "NOTYPE".into(), bind: "GLOBAL".into(), name: "prepare_kernel_cred".into() });
    }
    symbols.push(ElfSymbol { value: 0, size: 0, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "gets@GLIBC_2.2.5".into() });
    symbols.push(ElfSymbol { value: 0, size: 0, sym_type: "FUNC".into(), bind: "GLOBAL".into(), name: "system@GLIBC_2.2.5".into() });

    let base = if pie { "0x000000000000" } else { "0x000000000040" };
    let rop_gadgets = vec![
        format!("{base}1016 : ret"),
        format!("{base}114a : leave ; ret"),
        format!("{base}123b : pop rdi ; ret"),
        format!("{base}1239 : pop rsi ; pop r15 ; ret"),
        format!("{base}1241 : pop rbp ; ret"),
        format!("{base}1280 : xor eax, eax ; ret"),
        format!("{base}1294 : syscall ; ret"),
    ];

    Some(ElfProfile {
        name: name.clone(),
        is_real: false,
        arch: "x86-64".into(),
        class_label: "ELF64".into(),
        endian_label: "little".into(),
        e_type: if name.ends_with(".ko") {
            "REL (Kernel Module .ko)".into()
        } else if pie {
            "DYN (Position-Independent Executable)".into()
        } else {
            "EXEC (Executable file)".into()
        },
        pie,
        nx: map.get("NX").copied() == Some("1"),
        canary: map.get("CANARY").copied() == Some("1"),
        relro: map.get("RELRO").copied().unwrap_or("Partial").to_string(),
        cet: map.get("CET").copied() == Some("1"),
        stripped: false,
        interp: if name.ends_with(".ko") { None } else { Some("/lib64/ld-linux-x86-64.so.2".into()) },
        entry,
        win_addr,
        overflow_offset: map.get("BUF").and_then(|s| s.parse::<usize>().ok()),
        flag,
        challenge_kind: kind,
        phdrs,
        sections,
        symbols,
        rop_gadgets,
        disass_text: None,
    })
}

fn parse_real_elf(path: &str, data: &[u8]) -> Option<ElfProfile> {
    if data.len() < 52 {
        return None;
    }
    let ei_class = data[4];
    let is64 = match ei_class {
        1 => false,
        2 => true,
        _ => return None,
    };
    let le = match data[5] {
        1 => true,
        2 => false,
        _ => return None,
    };
    if is64 && data.len() < 64 {
        return None;
    }

    let e_type_num = read_u16(data, 16, le)?;
    let e_machine = read_u16(data, 18, le)?;
    let e_entry = if is64 { read_u64(data, 24, le)? } else { u64::from(read_u32(data, 24, le)?) };
    let e_phoff = if is64 { read_u64(data, 32, le)? as usize } else { read_u32(data, 28, le)? as usize };
    let e_shoff = if is64 { read_u64(data, 40, le)? as usize } else { read_u32(data, 32, le)? as usize };
    let e_phentsize = read_u16(data, if is64 { 54 } else { 42 }, le)? as usize;
    let e_phnum = read_u16(data, if is64 { 56 } else { 44 }, le)? as usize;
    let e_shentsize = read_u16(data, if is64 { 58 } else { 46 }, le)? as usize;
    let e_shnum = read_u16(data, if is64 { 60 } else { 48 }, le)? as usize;
    let e_shstrndx = read_u16(data, if is64 { 62 } else { 50 }, le)? as usize;

    let mut phdrs = Vec::new();
    let mut has_gnu_stack = false;
    let mut stack_exec = false;
    let mut has_relro = false;
    let mut interp = None;
    let mut dyn_ph_off: Option<(usize, usize)> = None;

    let min_ph = if is64 { 56 } else { 32 };
    if e_phoff > 0 && e_phentsize >= min_ph {
        for i in 0..e_phnum.min(64) {
            let base = e_phoff.saturating_add(i.saturating_mul(e_phentsize));
            if base + min_ph > data.len() {
                break;
            }
            let p_type = read_u32(data, base, le)?;
            let (p_flags, offset, vaddr, filesz, memsz) = if is64 {
                (
                    read_u32(data, base + 4, le)?,
                    read_u64(data, base + 8, le)?,
                    read_u64(data, base + 16, le)?,
                    read_u64(data, base + 32, le)?,
                    read_u64(data, base + 40, le)?,
                )
            } else {
                (
                    read_u32(data, base + 24, le)?,
                    u64::from(read_u32(data, base + 4, le)?),
                    u64::from(read_u32(data, base + 8, le)?),
                    u64::from(read_u32(data, base + 16, le)?),
                    u64::from(read_u32(data, base + 20, le)?),
                )
            };
            if p_type == 0x6474e551 {
                has_gnu_stack = true;
                stack_exec = (p_flags & 1) != 0;
            } else if p_type == 0x6474e552 {
                has_relro = true;
            } else if p_type == 3 && (offset as usize) < data.len() {
                interp = Some(read_cstr(data, offset as usize));
            } else if p_type == 2 {
                dyn_ph_off = Some((offset as usize, filesz as usize));
            }
            phdrs.push(ElfPhdr {
                p_type: phdr_type_name(p_type),
                offset,
                vaddr,
                filesz,
                memsz,
                flags: format_p_flags(p_flags),
            });
        }
    }

    // Parse Section Headers
    let mut raw_sections = Vec::new();
    let min_sh = if is64 { 64 } else { 40 };
    if e_shoff > 0 && e_shentsize >= min_sh {
        for i in 0..e_shnum.min(128) {
            let base = e_shoff.saturating_add(i.saturating_mul(e_shentsize));
            if base + min_sh > data.len() {
                break;
            }
            let sh_name = read_u32(data, base, le)? as usize;
            let sh_type = read_u32(data, base + 4, le)?;
            let (sh_flags, sh_addr, sh_offset, sh_size, sh_link) = if is64 {
                (
                    read_u64(data, base + 8, le)?,
                    read_u64(data, base + 16, le)?,
                    read_u64(data, base + 24, le)?,
                    read_u64(data, base + 32, le)?,
                    read_u32(data, base + 40, le)? as usize,
                )
            } else {
                (
                    u64::from(read_u32(data, base + 8, le)?),
                    u64::from(read_u32(data, base + 12, le)?),
                    u64::from(read_u32(data, base + 16, le)?),
                    u64::from(read_u32(data, base + 20, le)?),
                    read_u32(data, base + 24, le)? as usize,
                )
            };
            raw_sections.push((sh_name, sh_type, sh_flags, sh_addr, sh_offset, sh_size, sh_link));
        }
    }

    let shstr_off = raw_sections
        .get(e_shstrndx)
        .map(|s| s.4 as usize)
        .unwrap_or(0);
    let shstr_end = raw_sections
        .get(e_shstrndx)
        .map(|s| (s.4 + s.5) as usize)
        .unwrap_or(0)
        .min(data.len());
    let shstr = if shstr_off < shstr_end { &data[shstr_off..shstr_end] } else { &[] };

    let mut sections = Vec::new();
    let mut has_symtab = false;
    let mut cet = false;
    let mut text_range: Option<(u64, usize, usize)> = None;
    let mut symbols = Vec::new();

    for &(_name_idx, sh_type, sh_flags, sh_addr, sh_offset, sh_size, sh_link) in &raw_sections {
        let name = if _name_idx < shstr.len() { read_cstr(shstr, _name_idx) } else { String::new() };
        if sh_type == 2 {
            has_symtab = true;
        }
        if name == ".text" && sh_size > 0 && (sh_offset as usize) < data.len() {
            text_range = Some((sh_addr, sh_offset as usize, ((sh_offset + sh_size) as usize).min(data.len())));
        }
        if name == ".note.gnu.property" && (sh_offset as usize) < data.len() {
            let end = ((sh_offset + sh_size) as usize).min(data.len());
            let note = &data[sh_offset as usize..end];
            if note.windows(4).any(|w| w == b"GNU\0") {
                cet = true;
            }
        }
        if (sh_type == 2 || sh_type == 11) && symbols.len() < 160 {
            if let Some(str_sec) = raw_sections.get(sh_link) {
                let s_off = str_sec.4 as usize;
                let s_end = ((str_sec.4 + str_sec.5) as usize).min(data.len());
                let strtab = if s_off < s_end { &data[s_off..s_end] } else { &[] };
                let sym_ent = if is64 { 24 } else { 16 };
                let count = ((sh_size as usize) / sym_ent).min(160 - symbols.len());
                for idx in 1..count {
                    let sb = (sh_offset as usize).saturating_add(idx * sym_ent);
                    if sb + sym_ent > data.len() {
                        break;
                    }
                    let st_name = read_u32(data, sb, le)? as usize;
                    let (st_info, st_value, st_size) = if is64 {
                        (
                            data[sb + 4],
                            read_u64(data, sb + 8, le)?,
                            read_u64(data, sb + 16, le)?,
                        )
                    } else {
                        (
                            data[sb + 12],
                            u64::from(read_u32(data, sb + 4, le)?),
                            u64::from(read_u32(data, sb + 8, le)?),
                        )
                    };
                    let sym_name = read_cstr(strtab, st_name);
                    if sym_name.is_empty() {
                        continue;
                    }
                    let bind = match st_info >> 4 {
                        0 => "LOCAL",
                        1 => "GLOBAL",
                        2 => "WEAK",
                        _ => "OTHER",
                    };
                    let stype = match st_info & 0xf {
                        0 => "NOTYPE",
                        1 => "OBJECT",
                        2 => "FUNC",
                        3 => "SECTION",
                        4 => "FILE",
                        _ => "OTHER",
                    };
                    symbols.push(ElfSymbol {
                        value: st_value,
                        size: st_size,
                        sym_type: stype.into(),
                        bind: bind.into(),
                        name: sym_name,
                    });
                }
            }
        }
        sections.push(ElfSection {
            name: if name.is_empty() { "(null)".into() } else { name },
            s_type: shdr_type_name(sh_type),
            addr: sh_addr,
            offset: sh_offset,
            size: sh_size,
            flags: format_sh_flags(sh_flags),
        });
    }

    // Check .dynamic for BIND_NOW / DF_1_NOW / DF_1_PIE
    let mut bind_now = false;
    let mut df1_pie = false;
    if let Some((d_off, d_sz)) = dyn_ph_off {
        let ent = if is64 { 16 } else { 8 };
        let limit = (d_off + d_sz).min(data.len());
        let mut pos = d_off;
        while pos + ent <= limit {
            let (tag, val) = if is64 {
                (read_u64(data, pos, le)?, read_u64(data, pos + 8, le)?)
            } else {
                (u64::from(read_u32(data, pos, le)?), u64::from(read_u32(data, pos + 4, le)?))
            };
            if tag == 0 {
                break;
            }
            if tag == 24 || (tag == 30 && (val & 0x8) != 0) || (tag == 0x6ffffffb && (val & 0x1) != 0) {
                bind_now = true;
            }
            if tag == 0x6ffffffb && (val & 0x0800_0000) != 0 {
                df1_pie = true;
            }
            pos += ent;
        }
    }

    let canary = symbols
        .iter()
        .any(|s| s.name.contains("__stack_chk_fail") || s.name.contains("__stack_chk_guard"));
    let relro = if !has_relro {
        "No RELRO"
    } else if bind_now {
        "Full RELRO"
    } else {
        "Partial RELRO"
    };
    let nx = if has_gnu_stack { !stack_exec } else { true };
    let pie = e_type_num == 3 || df1_pie;
    let e_type = match e_type_num {
        1 => "REL (Relocatable file / LKM)".into(),
        2 => "EXEC (Executable file)".into(),
        3 => if df1_pie || interp.is_some() { "DYN (PIE Executable)".into() } else { "DYN (Shared object)".into() },
        4 => "CORE (Core file)".into(),
        _ => format!("0x{e_type_num:x}"),
    };

    let rop_gadgets = scan_rop_gadgets(data, &sections, e_machine);
    let disass_text = if let Some((t_addr, t_off, t_end)) = text_range {
        Some(disassemble_section(
            &data[t_off..t_end.min(t_off + 384)],
            t_addr,
            e_machine == 0x3e,
            &symbols,
        ))
    } else {
        None
    };

    let win_addr = symbols
        .iter()
        .find(|s| s.name == "win" || s.name == "flag" || s.name == "get_flag")
        .map(|s| format!("0x{:x}", s.value));

    Some(ElfProfile {
        name: path.rsplit('/').next().unwrap_or(path).to_string(),
        is_real: true,
        arch: machine_name(e_machine),
        class_label: if is64 { "ELF64".into() } else { "ELF32".into() },
        endian_label: if le { "little".into() } else { "big".into() },
        e_type,
        pie,
        nx,
        canary,
        relro: relro.into(),
        cet,
        stripped: !has_symtab,
        interp,
        entry: format!("0x{e_entry:x}"),
        win_addr,
        overflow_offset: None,
        flag: None,
        challenge_kind: None,
        phdrs,
        sections,
        symbols,
        rop_gadgets,
        disass_text,
    })
}

fn scan_rop_gadgets(data: &[u8], sections: &[ElfSection], e_machine: u16) -> Vec<String> {
    if e_machine != 0x3e && e_machine != 0x03 {
        return vec!["Escaneo automático de gadgets x86/x86-64 disponible únicamente para arquitecturas x86.".into()];
    }
    let patterns: &[(&[u8], &str)] = &[
        (&[0x5f, 0xc3], "pop rdi ; ret"),
        (&[0x5e, 0xc3], "pop rsi ; ret"),
        (&[0x5a, 0xc3], "pop rdx ; ret"),
        (&[0x58, 0xc3], "pop rax ; ret"),
        (&[0x5b, 0xc3], "pop rbx ; ret"),
        (&[0x5c, 0xc3], "pop rsp ; ret"),
        (&[0x5d, 0xc3], "pop rbp ; ret"),
        (&[0x41, 0x5f, 0xc3], "pop r15 ; ret"),
        (&[0x5e, 0x41, 0x5f, 0xc3], "pop rsi ; pop r15 ; ret"),
        (&[0x0f, 0x05, 0xc3], "syscall ; ret"),
        (&[0xc9, 0xc3], "leave ; ret"),
        (&[0x31, 0xc0, 0xc3], "xor eax, eax ; ret"),
        (&[0xff, 0xe4], "jmp rsp"),
        (&[0xff, 0xd0], "call rax"),
        (&[0xc3], "ret"),
    ];
    let mut found = Vec::new();
    for sec in sections {
        if !sec.flags.contains('X') || sec.size == 0 {
            continue;
        }
        let start = sec.offset as usize;
        let end = (sec.offset + sec.size) as usize;
        if start >= data.len() || end > data.len() {
            continue;
        }
        let bytes = &data[start..end];
        for (pat, label) in patterns {
            if let Some(pos) = bytes.windows(pat.len()).position(|w| w == *pat) {
                found.push(format!("0x{:016x} : {label}", sec.addr + pos as u64));
                if found.len() >= 30 {
                    return found;
                }
            }
        }
    }
    if found.is_empty() {
        found.push("No se detectaron gadgets comunes en secciones ejecutables.".into());
    }
    found
}

fn disassemble_section(bytes: &[u8], base_addr: u64, is_x64: bool, syms: &[ElfSymbol]) -> String {
    let mut out = vec![format!(
        "Disassembly of section .text (base 0x{base_addr:x}, {} bytes analizados):",
        bytes.len()
    )];
    if !is_x64 {
        out.push(format_xxd(bytes));
        return out.join("\n");
    }
    let mut i = 0usize;
    let mut lines = 0usize;
    while i < bytes.len() && lines < 72 {
        let addr = base_addr + i as u64;
        if let Some(sym) = syms.iter().find(|s| s.value == addr && !s.name.is_empty()) {
            out.push(format!("\n{addr:016x} <{}>:", sym.name));
        }
        let (len, mnem) = decode_x64(&bytes[i..], addr);
        let slice = &bytes[i..(i + len).min(bytes.len())];
        let hex_cols: String = slice.iter().map(|b| format!("{b:02x} ")).collect();
        out.push(format!("  {addr:x}: {:<22} {mnem}", hex_cols.trim_end()));
        i += len;
        lines += 1;
    }
    out.join("\n")
}

fn decode_x64(b: &[u8], addr: u64) -> (usize, String) {
    if b.starts_with(&[0xf3, 0x0f, 0x1e, 0xfa]) { return (4, "endbr64".into()); }
    if b.starts_with(&[0x48, 0x89, 0xe5]) { return (3, "mov    rbp,rsp".into()); }
    if b.starts_with(&[0x48, 0x83, 0xec]) && b.len() >= 4 { return (4, format!("sub    rsp,0x{:x}", b[3])); }
    if b.starts_with(&[0x48, 0x83, 0xc4]) && b.len() >= 4 { return (4, format!("add    rsp,0x{:x}", b[3])); }
    if b.starts_with(&[0x31, 0xc0]) { return (2, "xor    eax,eax".into()); }
    if b.starts_with(&[0x31, 0xed]) { return (2, "xor    ebp,ebp".into()); }
    if b.starts_with(&[0x0f, 0x05]) { return (2, "syscall".into()); }
    if b.len() >= 5 && (b[0] == 0xe8 || b[0] == 0xe9) {
        let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as i64;
        let target = (addr as i64 + 5 + rel) as u64;
        return (5, format!("{}   0x{target:x}", if b[0] == 0xe8 { "call" } else { "jmp " }));
    }
    match b[0] {
        0x50..=0x57 => {
            let regs = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi"];
            (1, format!("push   {}", regs[(b[0] - 0x50) as usize]))
        }
        0x58..=0x5f => {
            let regs = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi"];
            (1, format!("pop    {}", regs[(b[0] - 0x58) as usize]))
        }
        0x90 => (1, "nop".into()),
        0xc3 => (1, "ret".into()),
        0xc9 => (1, "leave".into()),
        0xcc => (1, "int3".into()),
        0xf4 => (1, "hlt".into()),
        _ => (1, format!(".byte  0x{:02x}", b[0])),
    }
}

pub fn format_checksec(path: &str, p: &ElfProfile) -> String {
    format!(
        "[*] '{path}'\n    Arch:       {} ({}, {}-endian)\n    RELRO:      {}\n    Stack:      {}\n    NX:         {}\n    PIE:        {}\n    IBT/SHSTK:  {}\n    Stripped:   {}",
        p.arch,
        p.class_label,
        p.endian_label,
        p.relro,
        if p.canary { "Canary found" } else { "No canary found" },
        if p.nx { "NX enabled" } else { "NX disabled (RWX stack)" },
        if p.pie { "PIE enabled" } else { "No PIE (0x400000)" },
        if p.cet { "CET / Shadow Stack enabled" } else { "Disabled" },
        if p.stripped { "Yes" } else { "No" }
    )
}

pub fn format_readelf(p: &ElfProfile, mode: &str) -> String {
    match mode {
        "h" => format!(
            "ELF Header:\n  Magic:   7f 45 4c 46\n  Class:                             {}\n  Data:                              2's complement, {} endian\n  Machine:                           {}\n  Type:                              {}\n  Entry point address:               {}\n  Interpreter:                       {}",
            p.class_label,
            p.endian_label,
            p.arch,
            p.e_type,
            p.entry,
            p.interp.as_deref().unwrap_or("(estático / módulo)")
        ),
        "l" => {
            let mut lines = vec![
                "Program Headers:".to_string(),
                "  Type           Offset             VirtAddr           FileSiz            MemSiz             Flg".to_string(),
            ];
            for ph in &p.phdrs {
                lines.push(format!(
                    "  {:<14} 0x{:016x} 0x{:016x} 0x{:016x} 0x{:016x} {}",
                    ph.p_type, ph.offset, ph.vaddr, ph.filesz, ph.memsz, ph.flags
                ));
            }
            lines.join("\n")
        }
        "S" => {
            let mut lines = vec![
                "Section Headers:".to_string(),
                "  [Nr] Name                 Type             Address            Offset   Size     Flg".to_string(),
            ];
            for (i, sec) in p.sections.iter().enumerate() {
                lines.push(format!(
                    "  [{:>2}] {:<20} {:<16} 0x{:016x} 0x{:06x} 0x{:06x} {}",
                    i, sec.name, sec.s_type, sec.addr, sec.offset, sec.size, sec.flags
                ));
            }
            lines.join("\n")
        }
        _ => {
            if p.symbols.is_empty() {
                return format!("Symbol table para {}: sin símbolos visibles (stripped).", p.name);
            }
            let mut lines = vec![
                format!("Symbol table para {} ({} entradas):", p.name, p.symbols.len()),
                "   Num:    Value              Size Type    Bind   Name".to_string(),
            ];
            for (i, sym) in p.symbols.iter().enumerate().take(80) {
                lines.push(format!(
                    "  {:>4}: {:016x} {:>6} {:<7} {:<6} {}",
                    i + 1, sym.value, sym.size, sym.sym_type, sym.bind, sym.name
                ));
            }
            lines.join("\n")
        }
    }
}

pub fn format_objdump(p: &ElfProfile) -> String {
    if let Some(real) = &p.disass_text {
        return real.clone();
    }
    if p.name == "vault_rev" {
        return "Disassembly of section .text:\n\n0000000000001120 <xor_verify>:\n  1120: 55                    push   rbp\n  1121: 48 89 e5              mov    rbp,rsp\n  1124: 80 34 07 5a           xor    BYTE PTR [rdi+rax*1],0x5a\n  1128: 48 83 c0 01           add    rax,0x1\n  112c: 75 f6                 jne    1124 <xor_verify+0x4>\n  112e: b8 01 00 00 00        mov    eax,0x1\n  1133: 5d                    pop    rbp\n  1134: c3                    ret".into();
    }
    if p.name == "heap_notes" {
        return "Disassembly of section .text:\n\n0000000000001140 <alloc_note>:\n  1140: f3 0f 1e fa           endbr64\n  1144: 55                    push   rbp\n  1145: 48 89 e5              mov    rbp,rsp\n  1148: bf 40 00 00 00        mov    edi,0x40\n  114d: e8 fe fe ff ff        call   malloc@plt\n  1152: 5d                    pop    rbp\n  1153: c3                    ret\n\n0000000000001160 <delete_note>:\n  1160: f3 0f 1e fa           endbr64\n  1164: e8 c7 fe ff ff        call   free@plt  ; puntero no anulado (UAF tcache)\n  1169: c3                    ret".into();
    }
    if p.name == "rop_gate" {
        return "Disassembly of section .text:\n\n0000000000401090 <system@plt>:\n  401090: ff 25 72 2f 00 00     jmp    QWORD PTR [rip+0x2f72]\n\n0000000000401136 <vuln>:\n  401136: 55                    push   rbp\n  401137: 48 89 e5              mov    rbp,rsp\n  40113a: 48 83 ec 20           sub    rsp,0x20        ; buffer 32 bytes + saved RBP (8) = offset 40\n  40113e: 48 8d 45 e0           lea    rax,[rbp-0x20]\n  401142: 48 89 c7              mov    rdi,rax\n  401145: ba 00 02 00 00        mov    edx,0x200       ; lee 512 bytes sobre buffer de 32 (NX activo)\n  40114a: e8 c1 fe ff ff        call   read@plt\n  40114f: c9                    leave\n  401150: c3                    ret\n\n000000000040123b <gadget_pop_rdi>:\n  40123b: 5f                    pop    rdi\n  40123c: c3                    ret\n\n; .rodata 0x402040 -> \"/bin/sh\"".into();
    }
    if p.name == "fmt_vault" {
        return "Disassembly of section .text:\n\n0000000000001150 <audit_log>:\n  1150: f3 0f 1e fa           endbr64\n  1154: 55                    push   rbp\n  1155: 48 89 e5              mov    rbp,rsp\n  1158: 48 89 fe              mov    rsi,rdi\n  115b: 48 89 f7              mov    rdi,rsi         ; formato controlado por usuario\n  115e: 31 c0                 xor    eax,eax\n  1160: e8 9b fe ff ff        call   printf@plt      ; <-- format string (leak %11$p / write %n)\n  1165: 5d                    pop    rbp\n  1166: c3                    ret".into();
    }
    if p.name == "kvuln.ko" {
        return "Disassembly of section .text (Kernel Module Ring-0):\n\nffffffffc0001080 <kvuln_ioctl>:\n  1080: 48 89 f8              mov    rax,rdi\n  1083: 81 fe 37 13 00 00     cmp    esi,0x1337      ; ioctl cmd == 0x1337\n  1089: 75 18                 jne    10a3 <kvuln_ioctl+0x23>\n  108b: 48 8b 7a 08           mov    rdi,QWORD PTR [rdx+0x8]\n  108f: ff d2                 call   rdx             ; <-- ejecución sin SMEP en Ring-0\n  1091: c3                    ret".into();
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
    let mut lines = vec![format!("Gadgets en {}:", p.name)];
    lines.extend(p.rop_gadgets.iter().cloned());
    lines.join("\n")
}

pub fn format_file_info(path: &str, data: &[u8]) -> String {
    if let Some(p) = parse_elf_profile(path, data) {
        return format!(
            "{path}: {} {} executable/object, {}, {}{}, {}",
            p.class_label,
            p.endian_label,
            p.arch,
            p.e_type,
            p.interp.as_deref().map(|i| format!(", interpreter {i}")).unwrap_or_default(),
            if p.stripped { "stripped" } else { "not stripped" }
        );
    }
    let text = String::from_utf8_lossy(data);
    if text.starts_with("#!") {
        return format!("{path}: script ejecutable ({})", text.lines().next().unwrap_or("#!"));
    }
    if path.ends_with(".c") { return format!("{path}: C source, ASCII text"); }
    if path.ends_with(".rs") { return format!("{path}: Rust source, UTF-8 text"); }
    if path.ends_with(".py") { return format!("{path}: Python script, UTF-8 text"); }
    if data.is_empty() { return format!("{path}: empty"); }
    format!("{path}: UTF-8 / ASCII text ({} bytes)", data.len())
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
