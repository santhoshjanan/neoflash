// Puts the icon in the Windows program file. The linker takes a compiled resource
// file as it is, so this writes one and needs no resource compiler.
use std::{env, fs, path::Path};

const ICON: u16 = 3;
const ICON_GROUP: u16 = 14;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let file = fs::read("assets/icon.ico").expect("assets/icon.ico");
    let number = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
    // The file starts with an empty resource. Then come the pictures, and a list of them.
    let mut out = Vec::new();
    add(&mut out, 0, 0, &[]);
    let mut list = file[..6].to_vec();
    for i in 0..file[4] {
        let entry = 6 + 16 * usize::from(i);
        let (size, at) = (number(entry + 8), number(entry + 12));
        let id = u16::from(i) + 1;
        add(&mut out, ICON, id, &file[at..at + size]);
        // The same entry, with the picture's number where its place in the file was.
        list.extend(&file[entry..entry + 12]);
        list.extend(id.to_le_bytes());
    }
    add(&mut out, ICON_GROUP, 1, &list);
    let path = Path::new(&env::var_os("OUT_DIR").unwrap()).join("icon.res");
    fs::write(&path, out).unwrap();
    println!("cargo:rustc-link-arg={}", path.display());
}
fn add(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for name in [kind, id] {
        out.extend(0xffffu16.to_le_bytes());
        out.extend(name.to_le_bytes());
    }
    // Versions, flags and language, which an icon does not use.
    out.extend([0; 16]);
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}
