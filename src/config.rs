use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

const EMBEDDED_ID: &str = env!("LUMINA_CLIENT_ID");
const EMBEDDED_SECRET: &str = env!("LUMINA_CLIENT_SECRET");

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
pub enum Zoom {
    #[default]
    Fit,
    Percent(u32),
}

impl Zoom {
    pub fn label(self) -> String {
        match self {
            Zoom::Fit => "Ajustar à tela".into(),
            Zoom::Percent(p) => format!("{p}%"),
        }
    }
    pub const ALL: [Zoom; 7] = [
        Zoom::Fit,
        Zoom::Percent(50),
        Zoom::Percent(75),
        Zoom::Percent(100),
        Zoom::Percent(125),
        Zoom::Percent(150),
        Zoom::Percent(200),
    ];
}

/// Configuração persistida em <config_dir>/luminatex/config.json
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub workspace: Option<PathBuf>,
    pub google_client_id: String,
    pub google_client_secret: String,
    pub refresh_token: Option<String>,
    pub account_name: Option<String>,

    pub font_size: f32,
    pub live_compile: bool,
    pub word_wrap: bool,
    pub line_numbers: bool,
    pub pdf_zoom: Zoom,
    pub pdf_hi_res: bool,
    pub sync_on_save: bool,
    /// Fração da área principal ocupada pelo código (o resto é o PDF)
    pub split: f32,
    pub sidebar_open: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            workspace: None,
            google_client_id: String::new(),
            google_client_secret: String::new(),
            refresh_token: None,
            account_name: None,
            font_size: 14.0,
            live_compile: false,
            word_wrap: true,
            line_numbers: true,
            pdf_zoom: Zoom::Fit,
            pdf_hi_res: true,
            sync_on_save: false,
            split: 0.5,
            sidebar_open: true,
        }
    }
}

fn path_for(app: &str) -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(app)
        .join("config.json")
}

fn docs() -> PathBuf {
    dirs::document_dir().unwrap_or_else(|| PathBuf::from("."))
}

impl Config {
    pub fn load() -> Self {
        // Lê a configuração antiga (nome provisório "tinta") se ainda não houver uma nova.
        let cfg = [path_for("luminatex"), path_for("tinta")]
            .iter()
            .find_map(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        // Move a pasta de projetos antiga, se existir.
        let old = docs().join("Tinta Projetos");
        let new = docs().join("LuminaTeX Projetos");
        if old.is_dir() && !new.exists() {
            let _ = fs::rename(&old, &new);
        }
        cfg
    }

    pub fn save(&self) {
        let p = path_for("luminatex");
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        match serde_json::to_string_pretty(self) {
            Ok(s) => {
                if let Err(e) = fs::write(&p, s) {
                    Self::log(&format!("erro ao salvar configuração em {}: {e}", p.display()));
                }
            }
            Err(e) => Self::log(&format!("erro ao gerar configuração: {e}")),
        }
    }

    /// Registra uma linha em <config_dir>/luminatex/luminatex.log
    pub fn log(msg: &str) {
        use std::io::Write;
        let p = path_for("luminatex").with_file_name("luminatex.log");
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) {
            let _ = writeln!(f, "[{}] {msg}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
        }
    }

    /// Credenciais digitadas nas Configurações; se vazias, usa as embutidas
    /// no programa na compilação (arquivo `oauth.json`, ver build.rs).
    pub fn client_id(&self) -> String {
        let own = self.google_client_id.trim();
        if own.is_empty() { EMBEDDED_ID.trim().to_string() } else { own.to_string() }
    }

    pub fn client_secret(&self) -> String {
        if self.google_client_id.trim().is_empty() {
            EMBEDDED_SECRET.trim().to_string()
        } else {
            self.google_client_secret.trim().to_string()
        }
    }

    pub fn has_embedded_credentials() -> bool {
        !EMBEDDED_ID.trim().is_empty() && !EMBEDDED_SECRET.trim().is_empty()
    }

    pub fn workspace(&self) -> PathBuf {
        match &self.workspace {
            Some(w) if !w.ends_with("Tinta Projetos") => w.clone(),
            _ => docs().join("LuminaTeX Projetos"),
        }
    }
}
