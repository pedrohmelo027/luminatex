use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const TEMPLATE: &str = r"\documentclass[a4paper,11pt]{article}
\usepackage[utf8]{inputenc}
\usepackage[T1]{fontenc}
\usepackage[brazil]{babel}

\title{Novo documento}
\author{}
\date{\today}

\begin{document}
\maketitle

\section{Introdução}
Escreva aqui.

\end{document}
";

pub struct Project {
    pub root: PathBuf,
    /// Caminhos relativos à raiz do projeto
    pub files: Vec<PathBuf>,
}

impl Project {
    pub fn open(root: PathBuf) -> io::Result<Self> {
        let mut p = Project { root, files: vec![] };
        p.rescan()?;
        Ok(p)
    }

    pub fn create(parent: &Path, name: &str) -> io::Result<Self> {
        let root = parent.join(name);
        fs::create_dir_all(&root)?;
        let main = root.join("main.tex");
        if !main.exists() {
            fs::write(&main, TEMPLATE)?;
        }
        Self::open(root)
    }

    pub fn rescan(&mut self) -> io::Result<()> {
        let mut files = vec![];
        walk(&self.root, &self.root, &mut files)?;
        files.sort();
        self.files = files;
        Ok(())
    }

    pub fn name(&self) -> String {
        self.root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Arquivo principal: main.tex, senão o primeiro .tex com \documentclass
    pub fn main_file(&self) -> Option<PathBuf> {
        let main = PathBuf::from("main.tex");
        if self.files.contains(&main) {
            return Some(main);
        }
        self.files
            .iter()
            .filter(|f| f.extension().is_some_and(|e| e == "tex"))
            .find(|f| {
                fs::read_to_string(self.root.join(f))
                    .map(|s| s.contains("\\documentclass"))
                    .unwrap_or(false)
            })
            .cloned()
    }
}

pub fn is_ignored(name: &str) -> bool {
    name.starts_with('.') || name == "build" || name == "desktop.ini"
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if is_ignored(&name.to_string_lossy()) {
            continue;
        }
        let p = entry.path();
        if p.is_dir() {
            walk(root, &p, out)?;
        } else if let Ok(rel) = p.strip_prefix(root) {
            out.push(rel.to_path_buf());
        }
    }
    Ok(())
}

pub fn list_projects(workspace: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(workspace)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .filter(|p| !is_ignored(&p.file_name().unwrap_or_default().to_string_lossy()))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Item da estrutura do documento: (linha, nível, título)
pub struct OutlineItem {
    pub line: usize,
    pub level: usize,
    pub title: String,
}

pub fn outline(src: &str) -> Vec<OutlineItem> {
    const CMDS: [(&str, usize); 4] = [
        ("\\chapter", 0),
        ("\\section", 0),
        ("\\subsection", 1),
        ("\\subsubsection", 2),
    ];
    let mut out = vec![];
    for (i, line) in src.lines().enumerate() {
        let t = line.trim_start();
        if t.starts_with('%') {
            continue;
        }
        for (cmd, level) in CMDS {
            let Some(rest) = t.strip_prefix(cmd) else { continue };
            let rest = rest.strip_prefix('*').unwrap_or(rest);
            let Some(rest) = rest.strip_prefix('{') else { continue };
            let mut depth = 1;
            let mut title = String::new();
            for c in rest.chars() {
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                title.push(c);
            }
            out.push(OutlineItem { line: i, level, title });
            break;
        }
    }
    out
}
