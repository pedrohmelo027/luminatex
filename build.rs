fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=oauth.json");

    // Credenciais OAuth embutidas no programa (opcional).
    // oauth.json: { "client_id": "...", "client_secret": "..." }
    let (mut id, mut secret) = (String::new(), String::new());
    if let Ok(text) = std::fs::read_to_string("oauth.json") {
        id = field(&text, "client_id");
        secret = field(&text, "client_secret");
    }
    println!("cargo:rustc-env=LUMINA_CLIENT_ID={id}");
    println!("cargo:rustc-env=LUMINA_CLIENT_SECRET={secret}");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "LuminaTeX");
        res.set("FileDescription", "LuminaTeX");
        res.compile().expect("falha ao embutir o ícone");
    }
}

/// Lê `"chave": "valor"` de um JSON simples, sem dependências.
fn field(text: &str, key: &str) -> String {
    let Some(i) = text.find(&format!("\"{key}\"")) else { return String::new() };
    let rest = &text[i + key.len() + 2..];
    let Some(colon) = rest.find(':') else { return String::new() };
    let rest = &rest[colon + 1..];
    let Some(q1) = rest.find('"') else { return String::new() };
    let rest = &rest[q1 + 1..];
    let Some(q2) = rest.find('"') else { return String::new() };
    rest[..q2].trim().to_string()
}
