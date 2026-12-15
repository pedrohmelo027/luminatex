use std::{
    fs,
    path::PathBuf,
    sync::mpsc::{channel, Receiver, Sender},
    thread,
    time::{Duration, Instant, SystemTime},
};

use egui::{
    pos2, text::CCursor, text::CCursorRange, text::LayoutJob, vec2, Align, Align2, Color32,
    FontId, Key, KeyboardShortcut, Modifiers, Rect, Sense, Stroke, TextFormat, Ui, UiBuilder,
};

use crate::{
    compile::{self, CompileResult},
    config::{Config, Zoom},
    drive::{self, Drive},
    pdf_view::{self, RenderedPage},
    project::{self, Project},
    theme::{self, *},
};

enum Msg {
    Compiled(CompileResult),
    Rendered(Result<Vec<RenderedPage>, String>),
    Synced(Result<String, String>),
    Downloaded(Result<String, String>, PathBuf),
    Authorized(Result<(String, Option<String>), String>),
    RemoteProjects(Result<Vec<String>, String>),
}

#[derive(PartialEq, Clone, Copy)]
enum BuildState {
    None,
    Compiling,
    Ok,
    Error,
}

#[derive(PartialEq, Clone, Copy)]
enum ProjectsTab {
    Local,
    Drive,
}

#[derive(PartialEq, Clone, Copy)]
enum SettingsPage {
    Editor,
    Pdf,
    Drive,
    About,
}

enum AfterLoading {
    Open(PathBuf),
    WaitDrive,
}

struct Loading {
    label: String,
    start: Instant,
    then: AfterLoading,
}

struct PdfPage {
    tex: egui::TextureHandle,
    size_pt: egui::Vec2,
}

pub struct LuminaApp {
    cfg: Config,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,

    // projeto aberto
    project: Option<Project>,
    open_file: Option<PathBuf>,
    buffer: String,
    dirty: bool,
    last_edit: Instant,
    outline: Vec<project::OutlineItem>,
    outline_open: bool,
    jump_to_line: Option<usize>,
    hl_cache: Option<(u64, f32, LayoutJob)>,

    // compilação e PDF
    build: BuildState,
    log: String,
    show_log: bool,
    pdf_path: Option<PathBuf>,
    pages: Vec<PdfPage>,
    current_page: usize,
    scroll_to_page: Option<usize>,

    // tela de projetos
    tab: ProjectsTab,
    search: String,
    new_name: String,
    remote_projects: Vec<String>,

    // estados gerais
    drive_busy: bool,
    drive_error: Option<String>,
    loading: Option<Loading>,
    settings: Option<SettingsPage>,
    account_menu: bool,
    project_menu: bool,
    project_dialog: Option<ProjectDialog>,
    toast: Option<(String, Instant)>,
    t0: Instant,
}

const EDITOR_ID: &str = "lumina_editor";

mod views;
mod project_menu;
use project_menu::ProjectDialog;

impl LuminaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        theme::install_style(&cc.egui_ctx);
        let (tx, rx) = channel();
        let cfg = Config::load();
        let _ = fs::create_dir_all(cfg.workspace());
        Self {
            cfg,
            tx,
            rx,
            project: None,
            open_file: None,
            buffer: String::new(),
            dirty: false,
            last_edit: Instant::now(),
            outline: vec![],
            outline_open: true,
            jump_to_line: None,
            hl_cache: None,
            build: BuildState::None,
            log: String::new(),
            show_log: false,
            pdf_path: None,
            pages: vec![],
            current_page: 0,
            scroll_to_page: None,
            tab: ProjectsTab::Local,
            search: String::new(),
            new_name: String::new(),
            remote_projects: vec![],
            drive_busy: false,
            drive_error: None,
            loading: None,
            settings: None,
            account_menu: false,
            project_menu: false,
            project_dialog: None,
            toast: None,
            t0: Instant::now(),
        }
    }

    fn notify(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }

    fn drive_ready(&self) -> bool {
        self.cfg.refresh_token.is_some() && !self.cfg.client_id().is_empty()
    }

    // ================= projetos e arquivos =================

    fn open_project(&mut self, root: PathBuf) {
        self.save();
        match Project::open(root) {
            Ok(p) => {
                let main = p.main_file();
                let pdf = main
                    .as_ref()
                    .map(|m| p.root.join("build").join(m.with_extension("pdf").file_name().unwrap_or_default()));
                self.project = Some(p);
                self.open_file = None;
                self.pages.clear();
                self.build = BuildState::None;
                self.show_log = false;
                self.log.clear();
                self.current_page = 0;
                if let Some(m) = main {
                    self.open_path(m);
                }
                if let Some(pdf) = pdf.filter(|p| p.exists()) {
                    self.build = BuildState::Ok;
                    self.render_pdf(pdf);
                }
            }
            Err(e) => self.notify(format!("Erro ao abrir projeto: {e}")),
        }
    }

    fn close_project(&mut self) {
        self.save();
        self.project = None;
        self.open_file = None;
        self.buffer.clear();
        self.outline.clear();
        self.pages.clear();
        self.pdf_path = None;
    }

    fn open_path(&mut self, rel: PathBuf) {
        self.save();
        let Some(p) = &self.project else { return };
        match fs::read_to_string(p.root.join(&rel)) {
            Ok(s) => {
                self.buffer = s;
                self.dirty = false;
                self.outline = project::outline(&self.buffer);
                self.open_file = Some(rel);
                self.hl_cache = None;
            }
            Err(_) => self.notify(format!("{} não é um arquivo de texto", rel.display())),
        }
    }

    fn save(&mut self) {
        if !self.dirty {
            return;
        }
        if let (Some(p), Some(f)) = (&self.project, &self.open_file) {
            match fs::write(p.root.join(f), &self.buffer) {
                Ok(()) => self.dirty = false,
                Err(e) => {
                    let msg = format!("Erro ao salvar: {e}");
                    self.notify(msg);
                }
            }
        }
    }

    fn save_and_maybe_sync(&mut self) {
        self.save();
        if self.cfg.sync_on_save && self.drive_ready() && !self.drive_busy {
            self.sync();
        }
    }

    fn import_file(&mut self) {
        let Some(p) = &self.project else { return };
        if let Some(src) = rfd::FileDialog::new().pick_file() {
            let name = src.file_name().unwrap_or_default().to_owned();
            if let Err(e) = fs::copy(&src, p.root.join(&name)) {
                self.notify(format!("Erro ao importar: {e}"));
            }
        }
        if let Some(p) = &mut self.project {
            let _ = p.rescan();
        }
    }

    fn create_project(&mut self, name: String) {
        match Project::create(&self.cfg.workspace(), &name) {
            Ok(p) => {
                self.new_name.clear();
                self.loading = Some(Loading {
                    label: "Criando seu projeto".into(),
                    start: Instant::now(),
                    then: AfterLoading::Open(p.root),
                });
            }
            Err(e) => self.notify(format!("Erro: {e}")),
        }
    }

    fn start_open(&mut self, root: PathBuf) {
        self.loading = Some(Loading {
            label: "Abrindo seu projeto".into(),
            start: Instant::now(),
            then: AfterLoading::Open(root),
        });
    }

    // ================= tarefas em segundo plano =================

    fn compile(&mut self) {
        if self.build == BuildState::Compiling {
            return;
        }
        self.save();
        let Some(p) = &self.project else { return };
        let Some(main) = p.main_file() else {
            self.notify("Nenhum .tex com \\documentclass no projeto");
            return;
        };
        let root = p.root.clone();
        let tx = self.tx.clone();
        self.build = BuildState::Compiling;
        thread::spawn(move || {
            let _ = tx.send(Msg::Compiled(compile::compile(&root, &main)));
        });
    }

    fn render_pdf(&mut self, path: PathBuf) {
        let tx = self.tx.clone();
        let scale = if self.cfg.pdf_hi_res { 2.5 } else { 1.5 };
        self.pdf_path = Some(path.clone());
        thread::spawn(move || {
            let _ = tx.send(Msg::Rendered(pdf_view::render_file(&path, scale)));
        });
    }

    fn sync(&mut self) {
        self.save();
        let Some(p) = &self.project else { return };
        let (name, root) = (p.name(), p.root.clone());
        self.spawn_drive(move |d| Msg::Synced(d.sync_project(&name, &root)));
    }

    fn fetch_remote_projects(&mut self) {
        self.spawn_drive(|d| Msg::RemoteProjects(d.list_projects()));
    }

    fn download_project(&mut self, name: String) {
        let root = self.cfg.workspace().join(&name);
        self.loading = Some(Loading {
            label: "Baixando do Google Drive".into(),
            start: Instant::now(),
            then: AfterLoading::WaitDrive,
        });
        let r2 = root.clone();
        self.spawn_drive(move |d| Msg::Downloaded(d.sync_project(&name, &r2), root));
    }

    fn spawn_drive(&mut self, job: impl FnOnce(&Drive) -> Msg + Send + 'static) {
        if !self.drive_ready() {
            self.settings = Some(SettingsPage::Drive);
            self.loading = None;
            self.notify("Conecte sua conta Google primeiro");
            return;
        }
        let (id, secret) = (self.cfg.client_id(), self.cfg.client_secret());
        let refresh = self.cfg.refresh_token.clone().unwrap_or_default();
        let tx = self.tx.clone();
        self.drive_busy = true;
        thread::spawn(move || {
            let msg = match Drive::connect(&id, &secret, &refresh) {
                Ok(d) => job(&d),
                Err(e) => Msg::Synced(Err(e)),
            };
            let _ = tx.send(msg);
        });
    }

    fn authorize(&mut self) {
        let (id, secret) = (self.cfg.client_id(), self.cfg.client_secret());
        let tx = self.tx.clone();
        self.drive_busy = true;
        self.drive_error = None;
        Config::log("iniciando autorização do Google");
        self.notify("Autorize o LuminaTeX no navegador que abriu");
        thread::spawn(move || {
            let r = drive::authorize(&id, &secret).map(|tok| {
                let name = Drive::connect(&id, &secret, &tok).and_then(|d| d.user_name()).ok();
                (tok, name)
            });
            let _ = tx.send(Msg::Authorized(r));
        });
    }

    fn handle_messages(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Compiled(r) => {
                    self.log = r.log;
                    if r.ok {
                        self.build = BuildState::Ok;
                        self.show_log = false;
                        if let Some(pdf) = r.pdf {
                            self.render_pdf(pdf);
                        }
                        // leva o PDF novo para o Drive
                        if self.cfg.sync_on_save && self.drive_ready() && !self.drive_busy {
                            self.sync();
                        }
                    } else {
                        self.build = BuildState::Error;
                        self.show_log = true;
                    }
                }
                Msg::Rendered(r) => match r {
                    Ok(pages) => {
                        self.pages = pages
                            .into_iter()
                            .enumerate()
                            .map(|(i, p)| PdfPage {
                                tex: ctx.load_texture(
                                    format!("pdf_page_{i}"),
                                    egui::ColorImage::from_rgba_premultiplied([p.width, p.height], &p.rgba),
                                    egui::TextureOptions::LINEAR,
                                ),
                                size_pt: vec2(p.size_pt[0], p.size_pt[1]),
                            })
                            .collect();
                        self.current_page = self.current_page.min(self.pages.len().saturating_sub(1));
                    }
                    Err(e) => self.notify(format!("Não foi possível mostrar o PDF: {e}")),
                },
                Msg::Synced(r) => {
                    self.drive_busy = false;
                    match r {
                        Ok(s) => self.notify(s),
                        Err(e) => {
                            Config::log(&format!("erro no Drive: {e}"));
                            self.drive_error = Some(e.clone());
                            self.log = e;
                            self.notify("Erro no Google Drive (veja em Configurações → Google Drive)");
                        }
                    }
                    if matches!(self.loading, Some(Loading { then: AfterLoading::WaitDrive, .. })) {
                        self.loading = None;
                    }
                    if let Some(p) = &mut self.project {
                        let _ = p.rescan();
                    }
                    if let Some(f) = self.open_file.clone() {
                        if !self.dirty {
                            self.open_path(f);
                        }
                    }
                }
                Msg::Downloaded(r, root) => {
                    self.drive_busy = false;
                    self.loading = None;
                    match r {
                        Ok(_) => self.open_project(root),
                        Err(e) => self.notify(format!("Erro ao baixar: {e}")),
                    }
                }
                Msg::Authorized(r) => {
                    self.drive_busy = false;
                    match r {
                        Ok((tok, name)) => {
                            self.cfg.refresh_token = Some(tok);
                            self.cfg.account_name = name;
                            self.cfg.save();
                            self.drive_error = None;
                            Config::log("conta Google conectada");
                            self.notify("Conta Google conectada");
                        }
                        Err(e) => {
                            Config::log(&format!("falha ao conectar: {e}"));
                            self.drive_error = Some(e);
                            self.settings = Some(SettingsPage::Drive);
                            self.notify("Não foi possível conectar (veja em Configurações → Google Drive)");
                        }
                    }
                }
                Msg::RemoteProjects(r) => {
                    self.drive_busy = false;
                    match r {
                        Ok(v) => self.remote_projects = v,
                        Err(e) => self.notify(e),
                    }
                }
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let save = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
        let build = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);
        if ctx.input_mut(|i| i.consume_shortcut(&save)) {
            self.save_and_maybe_sync();
        }
        if ctx.input_mut(|i| i.consume_shortcut(&build)) && self.project.is_some() {
            self.compile();
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.settings = None;
            self.account_menu = false;
        }
    }

    // ================= carregamento =================

    fn loading_screen(&mut self, ui: &mut Ui, full: Rect) {
        let Some(l) = &self.loading else { return };
        let p = ui.painter();
        p.rect_filled(full, 0.0, Color32::from_rgb(23, 23, 23));
        let t = self.t0.elapsed().as_secs_f32();
        let c = full.center() - vec2(0.0, 40.0);
        theme::logo(p, c, 24.0, t);
        let bar = Rect::from_center_size(c + vec2(0.0, 55.0), vec2(250.0, 3.0));
        p.rect_filled(bar, 2.0, Color32::from_gray(40));
        let frac = match l.then {
            AfterLoading::Open(_) => (l.start.elapsed().as_secs_f32() / 0.9).min(1.0),
            AfterLoading::WaitDrive => 0.15 + 0.7 * (1.0 - (-l.start.elapsed().as_secs_f32() / 3.0).exp()),
        };
        p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * frac, 3.0)), 2.0, ACCENT);
        p.text(bar.center() + vec2(0.0, 26.0), Align2::CENTER_CENTER, &l.label, inter(13.0), TEXT_FAINT);

        if let AfterLoading::Open(root) = &l.then {
            if l.start.elapsed() > Duration::from_millis(900) {
                let root = root.clone();
                self.loading = None;
                self.open_project(root);
            }
        }
    }

    // ================= configurações =================

    fn settings_modal(&mut self, ctx: &egui::Context) {
        let Some(page) = self.settings else { return };
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("dim"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(150));
                if resp.clicked() {
                    self.settings = None;
                }
            });

        let size = vec2(960.0f32.min(screen.width() - 80.0), 720.0f32.min(screen.height() - 80.0));
        let rect = Rect::from_center_size(screen.center(), size);
        egui::Area::new(egui::Id::new("settings"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(size, Sense::click());
                let p = ui.painter().clone();
                p.rect_filled(r, 24.0, MODAL_BG);
                let nav = Rect::from_min_max(r.min, pos2(r.left() + 240.0, r.bottom()));
                p.rect_filled(nav, egui::Rounding { nw: 24.0, sw: 24.0, ne: 0.0, se: 0.0 }, PANEL);
                p.rect_stroke(r, 24.0, Stroke::new(2.0, Color32::WHITE));

                let pages = [
                    (SettingsPage::Editor, "{ }", "Editor"),
                    (SettingsPage::Pdf, "▤", "Visualizador de PDF"),
                    (SettingsPage::Drive, "☁", "Google Drive"),
                    (SettingsPage::About, "ⓘ", "Sobre"),
                ];
                let mut y = r.top() + 24.0;
                for (pg, icon, label) in pages {
                    let ir = Rect::from_min_size(pos2(nav.left() + 16.0, y), vec2(nav.width() - 32.0, 36.0));
                    let resp = ui.interact(ir, ui.id().with(label), Sense::click());
                    if page == pg {
                        p.rect_filled(ir, 10.0, Color32::from_gray(48));
                    } else if resp.hovered() {
                        p.rect_filled(ir, 10.0, Color32::from_gray(38));
                    }
                    p.text(pos2(ir.left() + 14.0, ir.center().y), Align2::LEFT_CENTER, icon, inter(13.0), TEXT_DIM);
                    p.text(pos2(ir.left() + 40.0, ir.center().y), Align2::LEFT_CENTER, label, inter(14.0), if page == pg { TEXT } else { TEXT_DIM });
                    if resp.clicked() {
                        self.settings = Some(pg);
                    }
                    y += 40.0;
                }

                // fechar
                let close = Rect::from_center_size(pos2(r.right() - 36.0, r.top() + 36.0), vec2(26.0, 26.0));
                let cr = ui.interact(close, ui.id().with("close"), Sense::click());
                if cr.hovered() {
                    p.circle_filled(close.center(), 13.0, Color32::from_gray(55));
                }
                let s = Stroke::new(1.4, TEXT_DIM);
                p.line_segment([close.center() + vec2(-5.0, -5.0), close.center() + vec2(5.0, 5.0)], s);
                p.line_segment([close.center() + vec2(-5.0, 5.0), close.center() + vec2(5.0, -5.0)], s);
                if cr.clicked() {
                    self.settings = None;
                    self.cfg.save();
                    return;
                }

                let content = Rect::from_min_max(pos2(nav.right() + 32.0, r.top() + 30.0), pos2(r.right() - 48.0, r.bottom() - 20.0));
                ui.allocate_new_ui(UiBuilder::new().max_rect(content), |ui| {
                    egui::ScrollArea::vertical().id_salt("settings_scroll").auto_shrink([false, false]).show(ui, |ui| {
                        self.settings_content(ui, page);
                    });
                });
            });
    }

    fn settings_content(&mut self, ui: &mut Ui, page: SettingsPage) {
        let title = match page {
            SettingsPage::Editor => "Editor",
            SettingsPage::Pdf => "Visualizador de PDF",
            SettingsPage::Drive => "Google Drive",
            SettingsPage::About => "Sobre",
        };
        ui.label(egui::RichText::new(title).font(inter(24.0)).color(TEXT));
        ui.add_space(24.0);
        let mut changed = false;
        match page {
            SettingsPage::Editor => {
                setting_row(ui, "Tamanho da fonte", "Ajuste o tamanho da fonte do editor.", |ui| {
                    let label = match self.cfg.font_size as u32 {
                        0..=12 => "Pequeno",
                        13..=14 => "Normal",
                        15..=16 => "Grande",
                        _ => "Muito grande",
                    };
                    egui::ComboBox::from_id_salt("font_size").selected_text(label).show_ui(ui, |ui| {
                        for (v, l) in [(12.0, "Pequeno"), (14.0, "Normal"), (16.0, "Grande"), (19.0, "Muito grande")] {
                            changed |= ui.selectable_value(&mut self.cfg.font_size, v, l).changed();
                        }
                    });
                });
                setting_row(ui, "Compilação em tempo real", "Compilar automaticamente enquanto você digita.", |ui| {
                    changed |= theme::toggle(ui, &mut self.cfg.live_compile).changed();
                });
                setting_row(ui, "Quebra automática de linha", "Quebrar linhas longas para caber na largura do editor.", |ui| {
                    changed |= theme::toggle(ui, &mut self.cfg.word_wrap).changed();
                });
                setting_row(ui, "Números de linha", "Mostrar o número de cada linha à esquerda do código.", |ui| {
                    changed |= theme::toggle(ui, &mut self.cfg.line_numbers).changed();
                });
            }
            SettingsPage::Pdf => {
                setting_row(ui, "Zoom padrão", "Como as páginas do PDF aparecem ao lado do código.", |ui| {
                    egui::ComboBox::from_id_salt("zoom").selected_text(self.cfg.pdf_zoom.label()).show_ui(ui, |ui| {
                        for z in Zoom::ALL {
                            changed |= ui.selectable_value(&mut self.cfg.pdf_zoom, z, z.label()).changed();
                        }
                    });
                });
                setting_row(ui, "Alta resolução", "Renderiza o PDF com mais nitidez (usa um pouco mais de memória).", |ui| {
                    changed |= theme::toggle(ui, &mut self.cfg.pdf_hi_res).changed();
                });
            }
            SettingsPage::Drive => {
                setting_row(ui, "Pasta dos projetos", &self.cfg.workspace().display().to_string(), |ui| {
                    if ui.button("Alterar").clicked() {
                        if let Some(d) = rfd::FileDialog::new().pick_folder() {
                            self.cfg.workspace = Some(d);
                            changed = true;
                        }
                    }
                });
                setting_row(ui, "Sincronizar ao salvar", "Envia as mudanças e o PDF para o Drive sempre que você salva (Ctrl+S) ou compila.", |ui| {
                    changed |= theme::toggle(ui, &mut self.cfg.sync_on_save).changed();
                });
                ui.add_space(8.0);
                if !Config::has_embedded_credentials() {
                    ui.label(egui::RichText::new("Credenciais OAuth").font(inter(15.0)).color(TEXT));
                    ui.label(
                        egui::RichText::new("Crie um cliente OAuth do tipo \"App para computador\" no Google Cloud Console e cole os dados abaixo. O LuminaTeX só acessa os arquivos que ele mesmo cria no seu Drive.")
                            .font(inter(13.0))
                            .color(TEXT_DIM),
                    );
                    ui.add_space(8.0);
                    egui::Grid::new("oauth").num_columns(2).spacing(vec2(12.0, 10.0)).show(ui, |ui| {
                        ui.label(egui::RichText::new("Client ID").font(inter(13.0)));
                        changed |= ui.add(egui::TextEdit::singleline(&mut self.cfg.google_client_id).desired_width(400.0)).changed();
                        ui.end_row();
                        ui.label(egui::RichText::new("Client secret").font(inter(13.0)));
                        changed |= ui.add(egui::TextEdit::singleline(&mut self.cfg.google_client_secret).password(true).desired_width(400.0)).changed();
                        ui.end_row();
                    });
                } else {
                    ui.label(
                        egui::RichText::new("Entre com sua conta Google para guardar seus projetos e PDFs no seu Drive, na pasta LuminaTeX. O LuminaTeX só acessa os arquivos que ele mesmo cria.")
                            .font(inter(13.0))
                            .color(TEXT_DIM),
                    );
                }
                ui.add_space(10.0);
                if let Some(e) = &self.drive_error {
                    ui.add(egui::Label::new(egui::RichText::new(format!("Último erro: {e}")).font(inter(13.0)).color(ERROR)).wrap());
                    ui.add_space(8.0);
                }
                ui.horizontal(|ui| {
                    let can = !self.cfg.client_id().is_empty() && !self.cfg.client_secret().is_empty() && !self.drive_busy;
                    if self.cfg.refresh_token.is_none() {
                        if ui.add_enabled(can, egui::Button::new("Conectar conta Google")).clicked() {
                            self.cfg.save();
                            self.authorize();
                        }
                        if self.drive_busy {
                            ui.spinner();
                        }
                    } else {
                        let who = self.cfg.account_name.clone().unwrap_or_else(|| "Conta Google".into());
                        ui.label(egui::RichText::new(format!("✔ Conectado: {who}")).color(Color32::LIGHT_GREEN));
                        if ui.button("Desconectar").clicked() {
                            self.cfg.refresh_token = None;
                            self.cfg.account_name = None;
                            changed = true;
                        }
                    }
                });
            }
            SettingsPage::About => {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                    theme::logo(ui.painter(), r.center(), 18.0, self.t0.elapsed().as_secs_f32());
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("LuminaTeX").font(franklin(24.0)));
                        ui.label(egui::RichText::new(format!("Versão {}", env!("CARGO_PKG_VERSION"))).font(inter(13.0)).color(TEXT_DIM));
                    });
                });
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("Editor LaTeX desktop feito em Rust. Compila com o Tectonic e mostra o PDF com o hayro, um leitor de PDF 100% Rust.")
                        .font(inter(13.0))
                        .color(TEXT_DIM),
                );
            }
        }
        if changed {
            self.hl_cache = None;
            self.cfg.save();
        }
    }

    fn toast(&mut self, ctx: &egui::Context) {
        let Some((msg, at)) = &self.toast else { return };
        let age = at.elapsed().as_secs_f32();
        if age > 4.0 {
            self.toast = None;
            return;
        }
        let alpha = ((4.0 - age) / 0.4).min(1.0);
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("toast"))
            .order(egui::Order::Tooltip)
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -40.0))
            .interactable(false)
            .show(ctx, |ui| {
                let g = ui.painter().layout_no_wrap(msg.clone(), inter(14.0), TEXT);
                let size = g.size() + vec2(36.0, 20.0);
                let (r, _) = ui.allocate_exact_size(size.min(screen.size()), Sense::hover());
                ui.painter().rect_filled(r, 18.0, Color32::from_black_alpha((230.0 * alpha) as u8));
                ui.painter().galley(r.min + vec2(18.0, 10.0), g, TEXT);
            });
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

impl eframe::App for LuminaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_messages(ctx);
        self.shortcuts(ctx);

        // compilação em tempo real
        if self.cfg.live_compile && self.dirty && self.project.is_some() {
            if self.last_edit.elapsed() > Duration::from_millis(1200) && self.build != BuildState::Compiling {
                self.compile();
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(WINDOW_BG))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                if self.loading.is_some() {
                    self.loading_screen(ui, full);
                } else if self.project.is_some() {
                    self.editor_screen(ui, full);
                } else {
                    self.projects_screen(ui, full);
                }
            });

        self.settings_modal(ctx);
        self.project_dialog(ctx);
        self.toast(ctx);

        if self.loading.is_some() || self.build == BuildState::Compiling || self.drive_busy {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save();
        self.cfg.save();
    }
}

// ================= auxiliares =================

fn menu_item(ui: &mut Ui, label: &str) -> bool {
    let w = ui.available_width().max(160.0);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 8.0, HOVER);
    }
    ui.painter().text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, label, inter(14.0), TEXT);
    resp.clicked()
}

fn setting_row(ui: &mut Ui, title: &str, desc: &str, control: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let w = ui.available_width();
        ui.allocate_ui_with_layout(vec2(w - 180.0, 0.0), egui::Layout::top_down(Align::LEFT), |ui| {
            ui.label(egui::RichText::new(title).font(inter(15.0)).color(TEXT));
            ui.add(egui::Label::new(egui::RichText::new(desc).font(inter(13.0)).color(TEXT_DIM)).wrap());
        });
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| control(ui));
    });
    ui.add_space(22.0);
}

fn project_row(ui: &mut Ui, name: &str, right: &str, width: f32) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 52.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(r, 8.0, HOVER);
    }
    theme::page_icon(p, Rect::from_min_size(pos2(r.left() + 30.0, r.top() + 7.0), vec2(28.0, 38.0)));
    let g = p.layout_no_wrap(name.to_string(), inter(14.0), TEXT);
    p.with_clip_rect(Rect::from_min_max(r.min, pos2(r.right() - 140.0, r.bottom())))
        .galley(pos2(r.left() + 82.0, r.center().y - g.size().y / 2.0), g, TEXT);
    p.text(pos2(r.right() - 46.0, r.center().y), Align2::RIGHT_CENTER, right, inter(12.0), TEXT_DIM);
    for dx in [-5.0, 0.0, 5.0] {
        p.circle_filled(pos2(r.right() - 22.0 + dx, r.center().y), 1.3, TEXT_FAINT);
    }
    p.line_segment([pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())], Stroke::new(1.0, DIVIDER));
    resp.clicked()
}

fn modified(dir: &std::path::Path) -> Option<SystemTime> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| !project::is_ignored(&e.file_name().to_string_lossy()))
        .filter_map(|e| e.metadata().ok()?.modified().ok())
        .max()
}

fn relative(t: Option<SystemTime>) -> String {
    let Some(t) = t else { return String::new() };
    let secs = SystemTime::now().duration_since(t).map(|d| d.as_secs()).unwrap_or(0);
    let (m, h, d) = (60, 3600, 86400);
    match secs {
        s if s < h => format!("{} min", (s / m).max(1)),
        s if s < d => format!("{} h", s / h),
        s if s < 30 * d => format!("{} d", s / d),
        s if s < 365 * d => format!("{}mes", s / (30 * d)),
        s => format!("{}ano", s / (365 * d)),
    }
}

fn fast_hash(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// Realce de sintaxe LaTeX: comandos, chaves, comentários e matemática.
fn highlight(text: &str, font: &FontId) -> LayoutJob {
    let mut job = LayoutJob::default();
    let fmt = |c: Color32| TextFormat { font_id: font.clone(), color: c, ..Default::default() };
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => {
                let end = text[i..].find('\n').map(|n| i + n).unwrap_or(b.len());
                job.append(&text[i..end], 0.0, fmt(SYN_COMMENT));
                i = end;
            }
            b'\\' => {
                let mut j = i + 1;
                while j < b.len() && (b[j].is_ascii_alphabetic() || b[j] == b'@') {
                    j += 1;
                }
                if j == i + 1 && j < b.len() {
                    j += text[j..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                } else if j < b.len() && b[j] == b'*' {
                    j += 1;
                }
                job.append(&text[i..j], 0.0, fmt(SYN_CMD));
                i = j;
            }
            b'{' | b'}' | b'[' | b']' => {
                job.append(&text[i..i + 1], 0.0, fmt(SYN_BRACE));
                i += 1;
            }
            b'$' => {
                job.append(&text[i..i + 1], 0.0, fmt(SYN_MATH));
                i += 1;
            }
            _ => {
                let mut j = i;
                while j < b.len() && !matches!(b[j], b'%' | b'\\' | b'{' | b'}' | b'[' | b']' | b'$') {
                    j += 1;
                }
                job.append(&text[i..j], 0.0, fmt(TEXT));
                i = j;
            }
        }
    }
    job
}
