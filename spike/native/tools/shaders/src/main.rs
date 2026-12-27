// Compiles gpui's HLSL with the d3dcompiler_47.dll that ships in Windows, so
// building needs no Windows SDK (fxc.exe) and no admin prompt.
// shaders <shaders.hlsl> <out dir>
use windows::Win32::Graphics::Direct3D::{Fxc::*, ID3DBlob, ID3DInclude};
use windows::core::{HSTRING, PCSTR};

const MODULES: [&str; 8] = [
    "quad", "opaque_quad", "shadow", "path_tile", "underline", "monochrome_sprite", "subpixel_sprite", "polychrome_sprite",
];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let src = HSTRING::from(&a[1]);
    std::fs::create_dir_all(&a[2]).unwrap();
    for m in MODULES {
        for (stage, sfx) in [("vertex", "vs"), ("fragment", "ps")] {
            let entry = format!("{m}_{stage}\0");
            let target = format!("{sfx}_4_1\0");
            let (mut code, mut err): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
            let r = unsafe {
                // D3D_COMPILE_STANDARD_FILE_INCLUDE
                let inc: std::mem::ManuallyDrop<ID3DInclude> = std::mem::transmute(1usize);
                D3DCompileFromFile(&src, None, &*inc, PCSTR(entry.as_ptr()), PCSTR(target.as_ptr()),
                    D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut code, Some(&mut err))
            };
            let bytes = |b: &ID3DBlob| unsafe {
                std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec()
            };
            if let Err(e) = r {
                eprintln!("{m}_{stage}: {e} {}", err.map(|b| String::from_utf8_lossy(&bytes(&b)).into_owned()).unwrap_or_default());
                std::process::exit(1);
            }
            std::fs::write(format!("{}/{m}_{sfx}.cso", a[2]), bytes(&code.unwrap())).unwrap();
        }
    }
    println!("16 shaders compiled");
}
