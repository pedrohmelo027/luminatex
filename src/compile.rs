use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub struct CompileResult {
    pub ok: bool,
    pub log: String,
    pub pdf: Option<PathBuf>,
}

/// Procura o Tectonic ao lado do executável do app e depois no PATH.
fn tectonic_cmd() -> PathBuf {
    let exe_name = if cfg!(windows) { "tectonic.exe" } else { "tectonic" };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join(exe_name);
            if p.exists() {
                return p;
            }
        }
    }
    PathBuf::from(exe_name)
}

pub fn compile(root: &Path, main: &Path) -> CompileResult {
    let out_dir = root.join("build");
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        return CompileResult { ok: false, log: e.to_string(), pdf: None };
    }

    let mut cmd = Command::new(tectonic_cmd());
    cmd.current_dir(root)
        .arg("--outdir")
        .arg("build")
        .arg("--keep-logs")
        .arg(main);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    match cmd.output() {
        Ok(o) => {
            let log = format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            );
            let pdf = out_dir.join(main.with_extension("pdf").file_name().unwrap_or_default());
            CompileResult {
                ok: o.status.success(),
                log,
                pdf: pdf.exists().then_some(pdf),
            }
        }
        Err(e) => CompileResult {
            ok: false,
            log: format!(
                "Não foi possível executar o Tectonic ({e}).\n\
                 Instale-o (https://tectonic-typesetting.github.io) ou coloque o tectonic ao lado do LuminaTeX."
            ),
            pdf: None,
        },
    }
}
