//! Sincronização com o Google Drive (API v3, escopo drive.file).
//!
//! Estrutura no Drive:  Meu Drive / Tinta / <projeto> / arquivos...
//! O escopo drive.file só dá acesso aos arquivos criados pelo próprio app.

use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs,
    path::Path,
    time::SystemTime,
};

use crate::project::is_ignored;

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const FILES_URL: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD_URL: &str = "https://www.googleapis.com/upload/drive/v3/files";
const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
const FOLDER_MIME: &str = "application/vnd.google-apps.folder";
const ROOT_FOLDER: &str = "LuminaTeX";
const ABOUT_URL: &str = "https://www.googleapis.com/drive/v3/about";

type Res<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn check(r: reqwest::blocking::Response) -> Res<reqwest::blocking::Response> {
    if r.status().is_success() {
        Ok(r)
    } else {
        let s = r.status();
        Err(format!("Google respondeu {s}: {}", r.text().unwrap_or_default()))
    }
}

#[derive(Deserialize)]
struct TokenResp {
    access_token: String,
    refresh_token: Option<String>,
}

/// Fluxo OAuth para apps desktop (redirecionamento para 127.0.0.1).
/// Abre o navegador e devolve o refresh token.
pub fn authorize(client_id: &str, client_secret: &str) -> Res<String> {
    let server = tiny_http::Server::http("127.0.0.1:0").map_err(err)?;
    let port = server
        .server_addr()
        .to_ip()
        .ok_or("endereço local inválido")?
        .port();
    let redirect = format!("http://127.0.0.1:{port}");
    let url = url::Url::parse_with_params(
        AUTH_URL,
        &[
            ("client_id", client_id),
            ("redirect_uri", &redirect),
            ("response_type", "code"),
            ("scope", SCOPE),
            ("access_type", "offline"),
            ("prompt", "consent"),
        ],
    )
    .map_err(err)?;
    open::that(url.as_str()).map_err(err)?;

    let code = loop {
        let req = match server
            .recv_timeout(std::time::Duration::from_secs(300))
            .map_err(err)?
        {
            Some(r) => r,
            None => return Err("Tempo esgotado esperando a autorização no navegador".into()),
        };
        let full = url::Url::parse(&format!("http://localhost{}", req.url())).map_err(err)?;
        let mut code = None;
        let mut error = None;
        for (k, v) in full.query_pairs() {
            match k.as_ref() {
                "code" => code = Some(v.into_owned()),
                "error" => error = Some(v.into_owned()),
                _ => {}
            }
        }
        if code.is_none() && error.is_none() {
            let _ = req.respond(tiny_http::Response::empty(404));
            continue;
        }
        let msg = if code.is_some() {
            "LuminaTeX conectado ao Google Drive. Pode fechar esta aba."
        } else {
            "Autorização cancelada. Pode fechar esta aba."
        };
        let html = format!("<html><meta charset='utf-8'><body style='font-family:sans-serif'><h2>{msg}</h2></body></html>");
        let header: tiny_http::Header = "Content-Type: text/html; charset=utf-8".parse().unwrap();
        let _ = req.respond(tiny_http::Response::from_string(html).with_header(header));
        match code {
            Some(c) => break c,
            None => return Err(format!("Autorização negada: {}", error.unwrap_or_default())),
        }
    };

    let tok: TokenResp = check(
        reqwest::blocking::Client::new()
            .post(TOKEN_URL)
            .form(&[
                ("code", code.as_str()),
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("redirect_uri", redirect.as_str()),
                ("grant_type", "authorization_code"),
            ])
            .send()
            .map_err(err)?,
    )?
    .json()
    .map_err(err)?;
    tok.refresh_token
        .ok_or_else(|| "O Google não devolveu um refresh token".into())
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct RemoteFile {
    id: String,
    name: String,
    mime_type: String,
    modified_time: Option<String>,
}

impl RemoteFile {
    fn is_folder(&self) -> bool {
        self.mime_type == FOLDER_MIME
    }
    fn modified(&self) -> Option<DateTime<Utc>> {
        self.modified_time
            .as_deref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.with_timezone(&Utc))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileList {
    files: Vec<RemoteFile>,
    next_page_token: Option<String>,
}

pub struct Drive {
    http: reqwest::blocking::Client,
    token: String,
}

impl Drive {
    pub fn connect(client_id: &str, client_secret: &str, refresh_token: &str) -> Res<Self> {
        let http = reqwest::blocking::Client::new();
        let tok: TokenResp = check(
            http.post(TOKEN_URL)
                .form(&[
                    ("client_id", client_id),
                    ("client_secret", client_secret),
                    ("refresh_token", refresh_token),
                    ("grant_type", "refresh_token"),
                ])
                .send()
                .map_err(err)?,
        )?
        .json()
        .map_err(err)?;
        Ok(Drive { http, token: tok.access_token })
    }

    fn children(&self, parent: &str) -> Res<Vec<RemoteFile>> {
        let q = format!("'{parent}' in parents and trashed = false");
        let mut out = vec![];
        let mut page: Option<String> = None;
        loop {
            let mut req = self
                .http
                .get(FILES_URL)
                .bearer_auth(&self.token)
                .query(&[
                    ("q", q.as_str()),
                    ("fields", "nextPageToken,files(id,name,mimeType,modifiedTime)"),
                    ("pageSize", "1000"),
                ]);
            if let Some(p) = &page {
                req = req.query(&[("pageToken", p.as_str())]);
            }
            let list: FileList = check(req.send().map_err(err)?)?.json().map_err(err)?;
            out.extend(list.files);
            match list.next_page_token {
                Some(t) => page = Some(t),
                None => return Ok(out),
            }
        }
    }

    fn create_folder(&self, name: &str, parent: &str) -> Res<String> {
        let f: RemoteFile = check(
            self.http
                .post(FILES_URL)
                .bearer_auth(&self.token)
                .query(&[("fields", "id,name,mimeType,modifiedTime")])
                .json(&serde_json::json!({ "name": name, "mimeType": FOLDER_MIME, "parents": [parent] }))
                .send()
                .map_err(err)?,
        )?
        .json()
        .map_err(err)?;
        Ok(f.id)
    }

    fn root_folder(&self) -> Res<String> {
        let existing = self.children("root")?;
        if let Some(f) = existing.iter().find(|f| f.is_folder() && f.name == ROOT_FOLDER) {
            return Ok(f.id.clone());
        }
        self.create_folder(ROOT_FOLDER, "root")
    }

    fn folder_in(&self, parent: &str, name: &str) -> Res<String> {
        let kids = self.children(parent)?;
        if let Some(f) = kids.iter().find(|f| f.is_folder() && f.name == name) {
            return Ok(f.id.clone());
        }
        self.create_folder(name, parent)
    }

    /// Envia o conteúdo; cria o arquivo se `id` for None. Devolve o modifiedTime remoto.
    fn upload(&self, local: &Path, name: &str, parent: &str, id: Option<&str>) -> Res<Option<DateTime<Utc>>> {
        let bytes = fs::read(local).map_err(err)?;
        let id = match id {
            Some(id) => id.to_string(),
            None => {
                let f: RemoteFile = check(
                    self.http
                        .post(FILES_URL)
                        .bearer_auth(&self.token)
                        .query(&[("fields", "id,name,mimeType")])
                        .json(&serde_json::json!({ "name": name, "parents": [parent] }))
                        .send()
                        .map_err(err)?,
                )?
                .json()
                .map_err(err)?;
                f.id
            }
        };
        let f: RemoteFile = check(
            self.http
                .patch(format!("{UPLOAD_URL}/{id}"))
                .bearer_auth(&self.token)
                .query(&[("uploadType", "media"), ("fields", "id,name,mimeType,modifiedTime")])
                .body(bytes)
                .send()
                .map_err(err)?,
        )?
        .json()
        .map_err(err)?;
        Ok(f.modified())
    }

    fn download(&self, id: &str, local: &Path) -> Res<()> {
        let bytes = check(
            self.http
                .get(format!("{FILES_URL}/{id}"))
                .bearer_auth(&self.token)
                .query(&[("alt", "media")])
                .send()
                .map_err(err)?,
        )?
        .bytes()
        .map_err(err)?;
        if let Some(dir) = local.parent() {
            fs::create_dir_all(dir).map_err(err)?;
        }
        fs::write(local, &bytes).map_err(err)
    }

    /// Nome da conta Google conectada.
    pub fn user_name(&self) -> Res<String> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct User {
            display_name: String,
        }
        #[derive(Deserialize)]
        struct About {
            user: User,
        }
        let a: About = check(
            self.http
                .get(ABOUT_URL)
                .bearer_auth(&self.token)
                .query(&[("fields", "user(displayName)")])
                .send()
                .map_err(err)?,
        )?
        .json()
        .map_err(err)?;
        Ok(a.user.display_name)
    }

    pub fn list_projects(&self) -> Res<Vec<String>> {
        let root = self.root_folder()?;
        let mut names: Vec<String> = self
            .children(&root)?
            .into_iter()
            .filter(|f| f.is_folder())
            .map(|f| f.name)
            .collect();
        names.sort();
        Ok(names)
    }

    /// Sincroniza nos dois sentidos: o lado modificado por último vence.
    pub fn sync_project(&self, name: &str, local_root: &Path) -> Res<String> {
        let root = self.root_folder()?;
        let folder = self.folder_in(&root, name)?;
        fs::create_dir_all(local_root).map_err(err)?;
        let mut stats = Stats::default();
        self.sync_dir(local_root, &folder, &mut stats, false)?;
        Ok(format!(
            "Drive: {} enviado(s), {} baixado(s), {} sem mudança",
            stats.up, stats.down, stats.same
        ))
    }

    /// `pdf_only`: dentro da pasta `build/`, só os PDFs compilados vão para o Drive
    /// (logs e arquivos intermediários ficam de fora).
    fn sync_dir(&self, local: &Path, folder: &str, st: &mut Stats, pdf_only: bool) -> Res<()> {
        let remote = self.children(folder)?;
        let mut seen = HashSet::new();

        for entry in fs::read_dir(local).map_err(err)? {
            let entry = entry.map_err(err)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if skip(&name, path.is_dir(), pdf_only) {
                continue;
            }
            seen.insert(name.clone());
            let rf = remote.iter().find(|r| r.name == name);

            if path.is_dir() {
                let id = match rf {
                    Some(r) if r.is_folder() => r.id.clone(),
                    _ => self.create_folder(&name, folder)?,
                };
                self.sync_dir(&path, &id, st, name == "build")?;
                continue;
            }

            let local_mod: DateTime<Utc> = entry
                .metadata()
                .and_then(|m| m.modified())
                .map(DateTime::<Utc>::from)
                .map_err(err)?;
            let slack = Duration::seconds(2);
            match rf.filter(|r| !r.is_folder()) {
                None => {
                    let t = self.upload(&path, &name, folder, None)?;
                    set_mtime(&path, t);
                    st.up += 1;
                }
                Some(r) => {
                    let remote_mod = r.modified().unwrap_or(local_mod);
                    if local_mod > remote_mod + slack {
                        let t = self.upload(&path, &name, folder, Some(&r.id))?;
                        set_mtime(&path, t);
                        st.up += 1;
                    } else if remote_mod > local_mod + slack {
                        self.download(&r.id, &path)?;
                        set_mtime(&path, r.modified());
                        st.down += 1;
                    } else {
                        st.same += 1;
                    }
                }
            }
        }

        for r in remote.iter().filter(|r| !seen.contains(&r.name)) {
            if skip(&r.name, r.is_folder(), pdf_only)
                || r.mime_type.starts_with("application/vnd.google-apps.") && !r.is_folder()
            {
                continue; // ignora Docs/Sheets nativos do Google
            }
            let path = local.join(&r.name);
            if r.is_folder() {
                fs::create_dir_all(&path).map_err(err)?;
                self.sync_dir(&path, &r.id, st, r.name == "build")?;
            } else {
                self.download(&r.id, &path)?;
                set_mtime(&path, r.modified());
                st.down += 1;
            }
        }
        Ok(())
    }
}

/// Decide o que fica fora da sincronização.
fn skip(name: &str, is_dir: bool, pdf_only: bool) -> bool {
    if pdf_only {
        return is_dir || !name.to_lowercase().ends_with(".pdf");
    }
    if name == "build" && is_dir {
        return false; // entra na pasta, mas só para levar os PDFs
    }
    is_ignored(name)
}

#[derive(Default)]
struct Stats {
    up: usize,
    down: usize,
    same: usize,
}

/// Alinha o mtime local ao do Drive para não reenviar o mesmo arquivo na próxima sincronização.
fn set_mtime(path: &Path, t: Option<DateTime<Utc>>) {
    if let Some(t) = t {
        if let Ok(f) = fs::File::options().write(true).open(path) {
            let _ = f.set_modified(SystemTime::from(t));
        }
    }
}
