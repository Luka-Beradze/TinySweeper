include!("icon.rs");
// Win32 .res records, each aligned to a DWORD boundary.
fn resource(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    for word in [
        data.len() as u32,
        32,
        (kind as u32) << 16 | 65535,
        (id as u32) << 16 | 65535,
        0,
        0,
        0,
        0,
    ] {
        out.extend(word.to_le_bytes());
    }
    out.extend(data);
    while out.len() % 4 != 0 {
        out.push(0)
    }
}
fn main() {
    println!("cargo:rerun-if-changed=icon.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let mut res = vec![];
    resource(&mut res, 0, 0, &[]);
    let mut bmp = vec![];
    for n in [40u32, 16, 32, 0x40001, 0, 128, 0, 0, 0, 0] {
        bmp.extend(n.to_le_bytes())
    }
    for i in 0..16 {
        bmp.extend((PALETTE.get(i).copied().unwrap_or(0) & 0xffffff).to_le_bytes())
    }
    for row in PIXELS.iter().rev() {
        bmp.extend(row.to_be_bytes())
    }
    for row in PIXELS.iter().rev() {
        let mut mask = 0u16;
        for i in 0..16 {
            if (row >> (4 * i)) & 15 == 0 {
                mask |= 1 << i
            }
        }
        bmp.extend(mask.to_be_bytes());
        bmp.extend([0, 0]);
    }
    resource(&mut res, 3, 1, &bmp);
    let mut group = vec![0, 0, 1, 0, 1, 0, 16, 16, 16, 0, 1, 0, 4, 0];
    group.extend((bmp.len() as u32).to_le_bytes());
    group.extend([1, 0]);
    resource(&mut res, 14, 1, &group);
    let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.res");
    std::fs::write(&path, res).unwrap();
    println!("cargo:rustc-link-arg={}", path.display());
    if std::env::var("PROFILE").unwrap() == "release" {
        for flag in [
            "/ENTRY:start",
            "/NODEFAULTLIB",
            "/OPT:REF,ICF",
            "/MERGE:.rdata=.text",
        ] {
            println!("cargo:rustc-link-arg={flag}");
        }
    }
}
