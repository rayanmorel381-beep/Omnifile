use std::fs;
use std::path::Path;

fn main() {
    let languages = [
        "C",
        "COBOL",
        "CPP",
        "CUDA",
        "JAVA",
        "JAVASCRIPT",
        "OPENCL",
        "PYTHON",
        "RUBY",
        "RUST",
        "SQL",
        "SWIFT",
        "TSQL",
        "TYPESCRIPT",
    ];
    let native = ["CPP", "JAVA", "JAVASCRIPT", "PYTHON", "RUST"];
    let mut has_native = false;
    let mut has_projection = false;
    for language in languages {
        if std::env::var_os(format!("CARGO_FEATURE_{language}")).is_some() {
            if native.contains(&language) {
                has_native = true;
            } else {
                has_projection = true;
            }
        }
    }
    for (flag, enabled) in [
        ("omni_code", has_native || has_projection),
        ("omni_native_ast", has_native),
        ("omni_projection", has_projection),
    ] {
        println!("cargo:rustc-check-cfg=cfg({flag})");
        if enabled {
            println!("cargo:rustc-cfg={flag}");
        }
    }
    #[cfg(feature = "opencl")]
    compile_opencl();
    println!("cargo:rerun-if-changed=template/template.html");

    println!("cargo:rerun-if-changed=template/pdf_bridge.js");
    println!("cargo:rerun-if-changed=template/pdf_images.js");

    let template_path = Path::new("template/template.html");
    let template = fs::read_to_string(template_path)
        .unwrap_or_else(|e| panic!("cannot read {}: {}", template_path.display(), e));

    let generated = template
        .replace("{{TITLE}}", &escape("Omnifile Build Output"))
        .replace("{{CONTENT}}", "")
        .replace("{{PDF_IMAGES}}", include_str!("template/pdf_images.js"))
        .replace("{{PDF_BRIDGE}}", include_str!("template/pdf_bridge.js"));

    let output_dir = std::env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR");
    let output_path = Path::new(&output_dir).join("Omnifile.html");
    fs::write(&output_path, generated)
        .unwrap_or_else(|e| panic!("cannot write {}: {}", output_path.display(), e));
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(feature = "opencl")]
fn compile_opencl() {
    let dir = "src/code/opencl/upstream";
    println!("cargo:rerun-if-changed={dir}");
    cc::Build::new()
        .include(dir)
        .file(format!("{dir}/parser.c"))
        .flag_if_supported("-Wno-unused-parameter")
        .flag_if_supported("-Wno-unused-but-set-variable")
        .compile("omnifile_opencl");
}
