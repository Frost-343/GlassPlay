use std::ffi::{c_void, CString};
use std::fs;
use std::path::PathBuf;
use windows::core::PCSTR;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;

fn compile_hlsl(src: &[u8], entry: &str, target: &str) -> Vec<u8> {
    let mut blob: Option<ID3DBlob> = None;
    let mut err: Option<ID3DBlob> = None;
    let entry_c = CString::new(entry).expect("entry");
    let target_c = CString::new(target).expect("target");
    let hr = unsafe {
        D3DCompile(
            src.as_ptr() as *const c_void,
            src.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(entry_c.as_ptr() as *const u8),
            PCSTR(target_c.as_ptr() as *const u8),
            0,
            0,
            &mut blob,
            Some(&mut err),
        )
    };
    if let Err(e) = hr {
        let msg = err
            .and_then(|b| unsafe {
                let s = std::slice::from_raw_parts(
                    b.GetBufferPointer() as *const u8,
                    b.GetBufferSize(),
                );
                std::str::from_utf8(s).ok().map(str::to_owned)
            })
            .unwrap_or_else(|| e.to_string());
        panic!("HLSL precompile {entry} ({target}) failed: {msg}");
    }
    let blob = blob.expect("null DXBC blob");
    unsafe {
        std::slice::from_raw_parts(blob.GetBufferPointer() as *const u8, blob.GetBufferSize())
            .to_vec()
    }
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=src/renderer/liquid_glass.hlsl");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // 1. Precompile Liquid Glass HLSL shaders at build time so glassplay.exe never loads d3dcompiler_47.dll
        let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
        let hlsl = fs::read("src/renderer/liquid_glass.hlsl").expect("read liquid_glass.hlsl");
        let vs_dxbc = compile_hlsl(&hlsl, "vs_main", "vs_5_0");
        let ps_dxbc = compile_hlsl(&hlsl, "ps_main", "ps_5_0");
        fs::write(out_dir.join("liquid_glass_vs.dxbc"), vs_dxbc).expect("write vs dxbc");
        fs::write(out_dir.join("liquid_glass_ps.dxbc"), ps_dxbc).expect("write ps dxbc");

        // 2. Embed app icon and version metadata
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "GlassPlay");
        res.set("FileDescription", "GlassPlay — Widget flotante Liquid Glass");
        res.set("CompanyName", "Frost_343");
        res.set("LegalCopyright", "Frost_343");
        res.compile().expect("No se pudo compilar el recurso de ícono Windows");
    }
}
