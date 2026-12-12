use std::fs;
use std::path::Path;

fn main() {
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

    let output_path = Path::new("Omnifile.html");
    fs::write(output_path, generated)
        .unwrap_or_else(|e| panic!("cannot write {}: {}", output_path.display(), e));
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
