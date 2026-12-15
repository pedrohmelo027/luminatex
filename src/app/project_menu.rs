//! Menu do projeto (seletor no topo da barra lateral): renomear, excluir,
//! duplicar, exportar em .zip e motor de compilação.

use super::*;
use egui::Pos2;
use std::io::Write;
use std::path::Path;

pub enum ProjectDialog {
    Rename(String),
    Delete,
}

// ---------- ícones (traço fino, como na inspiração) ----------

fn ic_pencil(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.2, col);
    let a = c + vec2(-5.0, 5.0);
    let b = c + vec2(4.0, -4.0);
    p.line_segment([a + vec2(1.5, 1.5), b + vec2(1.5, 1.5)], s);
    p.line_segment([a + vec2(-1.5, -1.5), b + vec2(-1.5, -1.5)], s);
    p.line_segment([b + vec2(-1.5, -1.5), b + vec2(1.5, 1.5)], s);
    p.line_segment([a + vec2(-1.5, -1.5), a + vec2(-1.0, 1.0)], s);
    p.line_segment([a + vec2(1.5, 1.5), a + vec2(-1.0, 1.0)], s);
}

fn ic_trash(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.2, col);
    p.line_segment([c + vec2(-6.0, -4.0), c + vec2(6.0, -4.0)], s);
    p.line_segment([c + vec2(-2.0, -6.0), c + vec2(2.0, -6.0)], s);
    p.add(egui::epaint::PathShape::line(
        vec![c + vec2(-4.5, -4.0), c + vec2(-3.8, 6.0), c + vec2(3.8, 6.0), c + vec2(4.5, -4.0)],
        s,
    ));
    p.line_segment([c + vec2(-1.3, -1.5), c + vec2(-1.3, 3.5)], s);
    p.line_segment([c + vec2(1.3, -1.5), c + vec2(1.3, 3.5)], s);
}

fn ic_copy(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.2, col);
    p.rect_stroke(Rect::from_min_size(c + vec2(-6.0, -3.0), vec2(9.0, 9.0)), 2.0, s);
    p.add(egui::epaint::PathShape::line(
        vec![c + vec2(-3.0, -3.5), c + vec2(-3.0, -6.0), c + vec2(6.0, -6.0), c + vec2(6.0, 3.0), c + vec2(3.5, 3.0)],
        s,
    ));
}

fn ic_download(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.2, col);
    p.circle_stroke(c, 7.0, s);
    p.line_segment([c + vec2(0.0, -3.5), c + vec2(0.0, 3.0)], s);
    p.line_segment([c + vec2(-2.8, 0.5), c + vec2(0.0, 3.2)], s);
    p.line_segment([c + vec2(2.8, 0.5), c + vec2(0.0, 3.2)], s);
}

fn ic_sparkle(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.2, col);
    let pts: Vec<Pos2> = (0..=8)
        .map(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let r = if i % 2 == 0 { 7.0 } else { 2.0 };
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(egui::epaint::PathShape::line(pts, s));
}

fn row(ui: &mut Ui, label: &str, icon: fn(&egui::Painter, Pos2, Color32)) -> bool {
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    let col = if resp.hovered() { TEXT } else { TEXT_DIM };
    if resp.hovered() {
        ui.painter().rect_filled(r, 8.0, Color32::from_gray(0x36));
    }
    icon(ui.painter(), pos2(r.left() + 20.0, r.center().y), col);
    ui.painter().text(pos2(r.left() + 42.0, r.center().y), Align2::LEFT_CENTER, label, inter(13.5), col);
    resp.clicked()
}

// ---------- operações em arquivos ----------

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let name = e.file_name();
        if e.file_type()?.is_dir() {
            if name == "build" {
                continue;
            }
            copy_dir(&e.path(), &to.join(&name))?;
        } else {
            fs::copy(e.path(), to.join(&name))?;
        }
    }
    Ok(())
}

fn zip_dir(root: &Path, dest: &Path) -> Result<(), String> {
    let file = fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    fn walk(zip: &mut zip::ZipWriter<fs::File>, root: &Path, dir: &Path, opts: zip::write::SimpleFileOptions) -> Result<(), String> {
        for e in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let e = e.map_err(|e| e.to_string())?;
            let path = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            let rel = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            if path.is_dir() {
                // da pasta build só vai o PDF
                if project::is_ignored(&name) && name != "build" {
                    continue;
                }
                walk(zip, root, &path, opts)?;
            } else {
                let in_build = rel.starts_with("build/");
                if (in_build && !name.to_lowercase().ends_with(".pdf")) || (!in_build && project::is_ignored(&name)) {
                    continue;
                }
                zip.start_file(rel, opts).map_err(|e| e.to_string())?;
                zip.write_all(&fs::read(&path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
    walk(&mut zip, root, root, opts)?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) && name != "." && name != ".."
}

impl LuminaApp {
    /// Desenha o menu aberto abaixo do seletor do projeto.
    pub(super) fn project_menu_popup(&mut self, ui: &mut Ui, anchor: Rect, sel_resp: &egui::Response) {
        if !self.project_menu {
            return;
        }
        let area = egui::Area::new(egui::Id::new("project_menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(anchor.left() - 4.0, anchor.bottom() + 6.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::none()
                    .fill(SEL)
                    .rounding(12.0)
                    .stroke(Stroke::new(1.0, Color32::from_gray(0x38)))
                    .inner_margin(6.0)
                    .shadow(egui::epaint::Shadow { offset: vec2(0.0, 6.0), blur: 18.0, spread: 0.0, color: Color32::from_black_alpha(120) })
                    .show(ui, |ui| {
                        ui.set_width((anchor.width() + 20.0).max(240.0));
                        ui.spacing_mut().item_spacing.y = 0.0;
                        if row(ui, "Renomear", ic_pencil) {
                            let name = self.project.as_ref().map(|p| p.name()).unwrap_or_default();
                            self.project_dialog = Some(ProjectDialog::Rename(name));
                            self.project_menu = false;
                        }
                        if row(ui, "Excluir", ic_trash) {
                            self.project_dialog = Some(ProjectDialog::Delete);
                            self.project_menu = false;
                        }
                        if row(ui, "Duplicar", ic_copy) {
                            self.project_menu = false;
                            self.duplicate_project();
                        }
                        if row(ui, "Exportar (zip)", ic_download) {
                            self.project_menu = false;
                            self.export_zip();
                        }
                        ui.add_space(4.0);
                        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
                        ui.painter().line_segment([pos2(r.left() + 10.0, r.center().y), pos2(r.right() - 10.0, r.center().y)], Stroke::new(1.0, Color32::from_gray(0x44)));
                        if row(ui, "XeLaTeX / LuaLaTeX", ic_sparkle) {
                            self.project_menu = false;
                            self.notify("Motor de compilação: XeLaTeX (Tectonic). Use fontspec para fontes do sistema.");
                        }
                    });
            });
        if sel_resp.clicked_elsewhere() && area.response.clicked_elsewhere() {
            self.project_menu = false;
        }
    }

    fn duplicate_project(&mut self) {
        self.save();
        let Some(p) = &self.project else { return };
        let ws = self.cfg.workspace();
        let base = format!("{} (cópia)", p.name());
        let mut name = base.clone();
        let mut i = 2;
        while ws.join(&name).exists() {
            name = format!("{base} {i}");
            i += 1;
        }
        let dest = ws.join(&name);
        match copy_dir(&p.root, &dest) {
            Ok(()) => {
                self.notify(format!("Projeto duplicado: {name}"));
                self.start_open(dest);
            }
            Err(e) => self.notify(format!("Erro ao duplicar: {e}")),
        }
    }

    fn export_zip(&mut self) {
        self.save();
        let Some(p) = &self.project else { return };
        let root = p.root.clone();
        let file = format!("{}.zip", p.name());
        if let Some(dest) = rfd::FileDialog::new().set_file_name(file).add_filter("ZIP", &["zip"]).save_file() {
            match zip_dir(&root, &dest) {
                Ok(()) => self.notify("Projeto exportado"),
                Err(e) => self.notify(format!("Erro ao exportar: {e}")),
            }
        }
    }

    /// Janelas de confirmação (renomear / excluir).
    pub(super) fn project_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.project_dialog else { return };
        let screen = ctx.screen_rect();
        let mut close = false;
        let mut action: Option<Result<String, ()>> = None; // Ok(novo nome) = renomear, Err = excluir
        egui::Area::new(egui::Id::new("pd_dim")).order(egui::Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(150));
            if resp.clicked() {
                close = true;
            }
        });
        let size = vec2(420.0, 190.0);
        egui::Area::new(egui::Id::new("pd")).order(egui::Order::Foreground).fixed_pos(screen.center() - size / 2.0).show(ctx, |ui| {
            egui::Frame::none().fill(MODAL_BG).rounding(16.0).stroke(Stroke::new(1.0, BORDER)).inner_margin(22.0).show(ui, |ui| {
                ui.set_width(size.x - 44.0);
                match dialog {
                    ProjectDialog::Rename(name) => {
                        ui.label(egui::RichText::new("Renomear projeto").font(semibold(17.0)).color(TEXT));
                        ui.add_space(14.0);
                        let r = ui.add(egui::TextEdit::singleline(name).font(inter(14.0)).desired_width(f32::INFINITY).margin(vec2(10.0, 8.0)));
                        if !r.has_focus() && !r.lost_focus() {
                            r.request_focus();
                        }
                        let ok = valid_name(name.trim());
                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        ui.add_space(18.0);
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if (ui.add_enabled(ok, egui::Button::new(egui::RichText::new("Renomear").color(PAPER_TEXT)).fill(Color32::WHITE).rounding(16.0).min_size(vec2(96.0, 32.0))).clicked() || (enter && ok)) {
                                action = Some(Ok(name.trim().to_string()));
                            }
                            if ui.add(egui::Button::new("Cancelar").rounding(16.0).min_size(vec2(90.0, 32.0))).clicked() {
                                close = true;
                            }
                        });
                    }
                    ProjectDialog::Delete => {
                        let name = self.project.as_ref().map(|p| p.name()).unwrap_or_default();
                        ui.label(egui::RichText::new(format!("Excluir \"{name}\"?")).font(semibold(17.0)).color(TEXT));
                        ui.add_space(10.0);
                        ui.add(egui::Label::new(egui::RichText::new("A pasta do projeto vai para a Lixeira do computador. A cópia no Google Drive não é apagada.").font(inter(13.0)).color(TEXT_DIM)).wrap());
                        ui.add_space(18.0);
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(egui::Button::new(egui::RichText::new("Excluir").color(Color32::WHITE)).fill(Color32::from_rgb(0xB3, 0x26, 0x1E)).rounding(16.0).min_size(vec2(90.0, 32.0))).clicked() {
                                action = Some(Err(()));
                            }
                            if ui.add(egui::Button::new("Cancelar").rounding(16.0).min_size(vec2(90.0, 32.0))).clicked() {
                                close = true;
                            }
                        });
                    }
                }
            });
        });
        if close {
            self.project_dialog = None;
        }
        match action {
            Some(Ok(new_name)) => {
                self.project_dialog = None;
                self.rename_project(new_name);
            }
            Some(Err(())) => {
                self.project_dialog = None;
                self.delete_project();
            }
            None => {}
        }
    }

    fn rename_project(&mut self, new_name: String) {
        self.save();
        let Some(p) = &self.project else { return };
        if new_name == p.name() {
            return;
        }
        let dest = p.root.with_file_name(&new_name);
        if dest.exists() {
            self.notify("Já existe um projeto com esse nome");
            return;
        }
        let old = p.root.clone();
        let open = self.open_file.clone();
        self.close_project();
        match fs::rename(&old, &dest) {
            Ok(()) => {
                self.open_project(dest);
                if let Some(f) = open {
                    self.open_path(f);
                }
                self.notify(format!("Projeto renomeado para \"{new_name}\""));
            }
            Err(e) => {
                self.open_project(old);
                self.notify(format!("Erro ao renomear: {e}"));
            }
        }
    }

    fn delete_project(&mut self) {
        self.save();
        let Some(p) = &self.project else { return };
        let root = p.root.clone();
        let name = p.name();
        self.close_project();
        match trash::delete(&root) {
            Ok(()) => self.notify(format!("\"{name}\" foi para a Lixeira")),
            Err(e) => self.notify(format!("Erro ao excluir: {e}")),
        }
    }
}
