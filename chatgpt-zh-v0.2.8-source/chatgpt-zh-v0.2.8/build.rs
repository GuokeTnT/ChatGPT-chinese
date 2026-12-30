fn main() {
    println!("cargo:rerun-if-changed=resources/icons/app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("resources/icons/app.ico");
    resource.set(
        "FileDescription",
        "ChatGPT 汉化助手 — 本地化 · 模型供应商 · 用量统计",
    );
    resource.set("ProductName", "ChatGPT 汉化助手");
    resource.set("OriginalFilename", "ai-client-zh.exe");
    resource.set("LegalCopyright", "MIT License · 非官方开源项目");
    resource.set_language(0x0804);
    if let Err(error) = resource.compile() {
        // A resource compiler is optional for developers. Keep normal builds
        // usable while making missing release metadata visible.
        println!("cargo:warning=Windows resource embedding skipped: {error}");
    }
}
