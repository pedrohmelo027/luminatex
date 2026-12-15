//! Telas principais (lista de projetos e editor), desenhadas conforme as imagens
//! de inspiração (`prototipo/inspiração 1.png` e `inspiração 2.png`).

use super::*;
use egui::Pos2;

const ACCOUNT_H: f32 = 62.0;
const SPLIT_MIN_EDITOR: f32 = 280.0;
const SPLIT_MIN_PDF: f32 = 320.0;

// ---------- pequenos desenhos ----------

/// Ícone de "recolher/abrir barra lateral" (retângulo com divisão).
fn sidebar_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let r = Rect::from_center_size(c, vec2(15.0, 12.0));
    p.rect_stroke(r, 2.5, Stroke::new(1.3, color));
    p.line_segment([pos2(r.left() + 5.0, r.top()), pos2(r.left() + 5.0, r.bottom())], Stroke::new(1.3, color));
}

fn chevron_up(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let st = Stroke::new(1.2, color);
    p.line_segment([c + vec2(-s, s * 0.5), c + vec2(0.0, -s * 0.5)], st);
    p.line_segment([c + vec2(0.0, -s * 0.5), c + vec2(s, s * 0.5)], st);
}

fn chevron_down(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let st = Stroke::new(1.2, color);
    p.line_segment([c + vec2(-s, -s * 0.5), c + vec2(0.0, s * 0.5)], st);
    p.line_segment([c + vec2(0.0, s * 0.5), c + vec2(s, -s * 0.5)], st);
}

fn chevron_side(p: &egui::Painter, c: Pos2, s: f32, right: bool, color: Color32) {
    let d = if right { 1.0 } else { -1.0 };
    let st = Stroke::new(1.4, color);
    p.line_segment([c + vec2(-s * 0.5 * d, -s), c + vec2(s * 0.5 * d, 0.0)], st);
    p.line_segment([c + vec2(s * 0.5 * d, 0.0), c + vec2(-s * 0.5 * d, s)], st);
}

fn person_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let st = Stroke::new(1.1, color);
    p.circle_stroke(c + vec2(0.0, -s * 0.35), s * 0.28, st);
    p.add(egui::epaint::PathShape::line(
        (0..=12)
            .map(|i| {
                let a = std::f32::consts::PI * (1.0 + i as f32 / 12.0);
                c + vec2(a.cos() * s * 0.55, s * 0.6 + a.sin() * s * 0.45)
            })
            .collect(),
        st,
    ));
}

fn file_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let r = Rect::from_center_size(c, vec2(10.0, 13.0));
    p.rect_stroke(r, 2.0, Stroke::new(1.2, color));
    p.line_segment([pos2(r.left() + 2.5, c.y), pos2(r.right() - 2.5, c.y)], Stroke::new(1.0, color));
    p.line_segment([pos2(r.left() + 2.5, c.y + 2.8), pos2(r.right() - 3.5, c.y + 2.8)], Stroke::new(1.0, color));
}

fn icon_button(ui: &mut Ui, rect: Rect, id: &str, hover_bg: Color32) -> egui::Response {
    let r = ui.interact(rect, ui.id().with(id), Sense::click());
    if r.hovered() {
        ui.painter().rect_filled(rect, rect.height() / 2.0, hover_bg);
    }
    r
}

impl LuminaApp {
    // ================= barra lateral (comum) =================

    fn sidebar_width(&self, full: Rect, projects: bool) -> f32 {
        if !self.cfg.sidebar_open {
            return 0.0;
        }
        if projects {
            (full.width() * 0.2).clamp(240.0, 390.0)
        } else {
            (full.width() * 0.15).clamp(230.0, 285.0)
        }
    }

    /// Logo + botão de recolher no topo da barra lateral.
    fn sidebar_top(&mut self, ui: &mut Ui, rect: Rect) {
        let p = ui.painter().clone();
        let t = self.t0.elapsed().as_secs_f32();
        theme::logo(&p, pos2(rect.left() + 24.0, rect.top() + 32.0), 10.0, t);
        let tg = Rect::from_center_size(pos2(rect.right() - 26.0, rect.top() + 32.0), vec2(28.0, 28.0));
        let r = icon_button(ui, tg, "sidebar_toggle", HOVER).on_hover_text("Recolher barra lateral");
        sidebar_icon(&p, tg.center(), TEXT_DIM);
        if r.clicked() {
            self.cfg.sidebar_open = false;
            self.cfg.save();
        }
    }

    /// Bloco da conta no rodapé da barra lateral.
    fn account_block(&mut self, ui: &mut Ui, rect: Rect) {
        let p = ui.painter().clone();
        p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, DIVIDER));
        let row = Rect::from_min_max(pos2(rect.left() + 8.0, rect.top() + 8.0), pos2(rect.right() - 8.0, rect.bottom() - 6.0));
        let resp = ui.interact(row, ui.id().with("account"), Sense::click());
        if resp.hovered() {
            p.rect_filled(row, 8.0, HOVER);
        }

        let name = self.cfg.account_name.clone().unwrap_or_else(|| {
            if self.cfg.refresh_token.is_some() { "Conta Google".into() } else { "Conectar conta Google".into() }
        });
        let c = pos2(rect.left() + 28.0, row.center().y);
        let t = self.t0.elapsed().as_secs_f32();
        p.circle_filled(c, 15.0, Color32::from_rgb(0x2E, 0x5C, 0xA8));
        theme::logo(&p, c, 9.0, t);
        let initial = name.chars().next().unwrap_or('L').to_uppercase().to_string();
        p.text(c, Align2::CENTER_CENTER, initial, semibold(13.0), TEXT);

        let x = rect.left() + 52.0;
        let g = p.layout_no_wrap(name, semibold(14.0), TEXT);
        let nw = g.size().x.min(row.right() - x - 24.0);
        p.with_clip_rect(Rect::from_min_max(pos2(x, row.top()), pos2(x + nw, row.bottom())))
            .galley(pos2(x, row.center().y - 17.0), g, TEXT);
        let ax = x + nw + 10.0;
        chevron_up(&p, pos2(ax, row.center().y - 11.5), 2.6, TEXT_DIM);
        chevron_down(&p, pos2(ax, row.center().y - 6.5), 2.6, TEXT_DIM);
        person_icon(&p, pos2(x + 4.0, row.center().y + 9.0), 9.0, TEXT_DIM);
        let sub = if self.drive_busy { "Sincronizando com o Drive..." } else { "Espaço de trabalho pessoal" };
        p.text(pos2(x + 13.0, row.center().y + 9.0), Align2::LEFT_CENTER, sub, inter(11.5), TEXT_DIM);

        if resp.clicked() {
            self.account_menu = !self.account_menu;
        }
        if self.account_menu {
            let area = egui::Area::new(egui::Id::new("account_menu"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos2(row.left(), row.top() - 6.0))
                .pivot(Align2::LEFT_BOTTOM)
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style()).fill(SEL).inner_margin(6.0).show(ui, |ui| {
                        ui.set_width(row.width().max(220.0) - 12.0);
                        if menu_item(ui, "Configurações") {
                            self.settings = Some(SettingsPage::Editor);
                            self.account_menu = false;
                        }
                        if self.cfg.refresh_token.is_none() {
                            if menu_item(ui, "Conectar Google Drive") {
                                self.settings = Some(SettingsPage::Drive);
                                self.account_menu = false;
                            }
                        } else {
                            if self.project.is_some() && menu_item(ui, "Sincronizar agora") {
                                self.sync();
                                self.account_menu = false;
                            }
                            if menu_item(ui, "Desconectar conta") {
                                self.cfg.refresh_token = None;
                                self.cfg.account_name = None;
                                self.cfg.save();
                                self.account_menu = false;
                            }
                        }
                    });
                });
            if resp.clicked_elsewhere() && area.response.clicked_elsewhere() && !resp.clicked() {
                self.account_menu = false;
            }
        }
    }

    /// Botão que reabre a barra lateral quando ela está recolhida.
    fn reopen_sidebar_button(&mut self, ui: &mut Ui, center: Pos2) {
        let r = Rect::from_center_size(center, vec2(28.0, 28.0));
        let resp = icon_button(ui, r, "sidebar_open", SEL).on_hover_text("Mostrar barra lateral");
        sidebar_icon(ui.painter(), r.center(), TEXT_DIM);
        if resp.clicked() {
            self.cfg.sidebar_open = true;
            self.cfg.save();
        }
    }

    // ================= tela de projetos =================

    pub(super) fn projects_screen(&mut self, ui: &mut Ui, full: Rect) {
        let sw = self.sidebar_width(full, true);
        if sw > 0.0 {
            let side = Rect::from_min_max(full.min, pos2(full.left() + sw, full.bottom()));
            self.projects_sidebar(ui, side);
        }
        let main = Rect::from_min_max(pos2(full.left() + sw.max(10.0), full.top() + 10.0), pos2(full.right() - 10.0, full.bottom() - 10.0));
        self.projects_main(ui, main);
    }

    fn projects_sidebar(&mut self, ui: &mut Ui, rect: Rect) {
        self.sidebar_top(ui, rect);
        let p = ui.painter().clone();
        let items = [(ProjectsTab::Local, "Seus projetos"), (ProjectsTab::Drive, "No Google Drive")];
        let mut y = rect.top() + 80.0;
        for (tab, label) in items {
            let r = Rect::from_min_size(pos2(rect.left() + 15.0, y), vec2(rect.width() - 30.0, 38.0));
            let resp = ui.interact(r, ui.id().with(label), Sense::click());
            let sel = self.tab == tab;
            if sel {
                p.rect_filled(r, 8.0, SEL);
            } else if resp.hovered() {
                p.rect_filled(r, 8.0, HOVER);
            }
            p.text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, label, inter(13.5), if sel { TEXT } else { TEXT_DIM });
            if resp.clicked() {
                self.tab = tab;
                if tab == ProjectsTab::Drive && self.drive_ready() && self.remote_projects.is_empty() && !self.drive_busy {
                    self.fetch_remote_projects();
                }
            }
            y += 41.0;
        }
        let acc = Rect::from_min_max(pos2(rect.left(), rect.bottom() - ACCOUNT_H), rect.max);
        self.account_block(ui, acc);
    }

    fn projects_main(&mut self, ui: &mut Ui, rect: Rect) {
        let p = ui.painter().clone();
        p.rect_filled(rect, 12.0, MAIN);
        let hy = rect.top() + 31.0;
        let mut tx = rect.left() + 20.0;
        if !self.cfg.sidebar_open {
            self.reopen_sidebar_button(ui, pos2(rect.left() + 28.0, hy));
            tx += 30.0;
        }
        let title = if self.tab == ProjectsTab::Local { "Seus projetos" } else { "No Google Drive" };
        p.text(pos2(tx, hy), Align2::LEFT_CENTER, title, semibold(16.0), TEXT);

        // ----- barra superior: pesquisar, importar, novo -----
        let h = 36.0;
        let novo = Rect::from_center_size(pos2(rect.right() - 54.0, hy), vec2(78.0, h));
        let importar = Rect::from_center_size(pos2(novo.left() - 60.0, hy), vec2(104.0, h));
        let search = Rect::from_min_max(pos2((importar.left() - 12.0 - 300.0).max(tx + 160.0), hy - h / 2.0), pos2(importar.left() - 12.0, hy + h / 2.0));

        p.rect_stroke(search, h / 2.0, Stroke::new(1.0, BORDER));
        p.circle_stroke(pos2(search.left() + 20.0, hy - 1.5), 6.0, Stroke::new(1.4, TEXT_DIM));
        p.line_segment([pos2(search.left() + 24.5, hy + 3.0), pos2(search.left() + 28.0, hy + 6.5)], Stroke::new(1.4, TEXT_DIM));
        ui.allocate_new_ui(
            UiBuilder::new().max_rect(Rect::from_min_max(pos2(search.left() + 38.0, search.top() + 9.0), pos2(search.right() - 14.0, search.bottom() - 6.0))),
            |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.search).frame(false).hint_text("Pesquisar").font(inter(13.5)).desired_width(f32::INFINITY));
            },
        );

        let ir = ui.interact(importar, ui.id().with("importar"), Sense::click());
        p.rect_filled(importar, h / 2.0, if ir.hovered() { Color32::from_gray(0x36) } else { SEL });
        p.text(pos2(importar.left() + 14.0, hy), Align2::LEFT_CENTER, "Importar", semibold(13.0), TEXT);
        chevron_down(&p, pos2(importar.right() - 16.0, hy), 4.0, TEXT);
        let imp_id = ui.id().with("imp_popup");
        if ir.clicked() {
            ui.memory_mut(|m| m.toggle_popup(imp_id));
        }
        egui::popup_below_widget(ui, imp_id, &ir, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(200.0);
            if menu_item(ui, "Abrir pasta do computador") {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    self.start_open(dir);
                }
            }
            if menu_item(ui, "Baixar do Google Drive") {
                self.tab = ProjectsTab::Drive;
                if self.drive_ready() {
                    self.fetch_remote_projects();
                } else {
                    self.settings = Some(SettingsPage::Drive);
                }
            }
        });

        let nr = ui.interact(novo, ui.id().with("novo"), Sense::click());
        p.rect_filled(novo, h / 2.0, if nr.hovered() { Color32::from_gray(225) } else { Color32::WHITE });
        let pc = pos2(novo.left() + 20.0, hy);
        p.line_segment([pc + vec2(-5.0, 0.0), pc + vec2(5.0, 0.0)], Stroke::new(1.5, PAPER_TEXT));
        p.line_segment([pc + vec2(0.0, -5.0), pc + vec2(0.0, 5.0)], Stroke::new(1.5, PAPER_TEXT));
        p.text(pos2(novo.left() + 32.0, hy), Align2::LEFT_CENTER, "Novo", semibold(13.0), PAPER_TEXT);
        let new_id = ui.id().with("new_popup");
        if nr.clicked() {
            ui.memory_mut(|m| m.toggle_popup(new_id));
        }
        let mut create = None;
        egui::popup_below_widget(ui, new_id, &nr, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
            ui.set_min_width(260.0);
            ui.label(egui::RichText::new("Nome do projeto").font(inter(13.0)).color(TEXT_DIM));
            let r = ui.add(egui::TextEdit::singleline(&mut self.new_name).hint_text("Meu documento").font(inter(14.0)).desired_width(240.0));
            r.request_focus();
            let name = self.new_name.trim().to_string();
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if (ui.add_enabled(!name.is_empty(), egui::Button::new("Criar projeto")).clicked() || enter) && !name.is_empty() {
                create = Some(name);
                ui.memory_mut(|m| m.close_popup());
            }
        });
        if let Some(n) = create {
            self.create_project(n);
        }

        // ----- cabeçalho da tabela -----
        let th = rect.top() + 76.0;
        p.line_segment([pos2(rect.left(), th - 14.0), pos2(rect.right(), th - 14.0)], Stroke::new(1.0, DIVIDER));
        p.text(pos2(rect.left() + 20.0, th), Align2::LEFT_CENTER, "Nome", inter(11.5), TEXT_DIM);
        chevron_up(&p, pos2(rect.left() + 60.0, th - 2.5), 2.4, TEXT_DIM);
        chevron_down(&p, pos2(rect.left() + 60.0, th + 2.5), 2.4, TEXT_DIM);
        let col = if self.tab == ProjectsTab::Local { "Modificado" } else { "Situação" };
        p.text(pos2(rect.right() - 54.0, th), Align2::RIGHT_CENTER, col, inter(11.5), TEXT_DIM);
        chevron_down(&p, pos2(rect.right() - 45.0, th), 3.0, TEXT_DIM);
        p.line_segment([pos2(rect.left(), th + 14.0), pos2(rect.right(), th + 14.0)], Stroke::new(1.0, DIVIDER));

        let list = Rect::from_min_max(pos2(rect.left() + 6.0, th + 15.0), pos2(rect.right() - 6.0, rect.bottom() - 10.0));
        let q = self.search.to_lowercase();
        let mut open = None;
        let mut download = None;
        ui.allocate_new_ui(UiBuilder::new().max_rect(list), |ui| {
            egui::ScrollArea::vertical().id_salt("plist").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                match self.tab {
                    ProjectsTab::Local => {
                        let mut projects: Vec<(PathBuf, Option<SystemTime>)> = project::list_projects(&self.cfg.workspace())
                            .into_iter()
                            .map(|p| {
                                let m = modified(&p);
                                (p, m)
                            })
                            .collect();
                        projects.sort_by(|a, b| b.1.cmp(&a.1));
                        if projects.is_empty() {
                            ui.add_space(30.0);
                            ui.label(egui::RichText::new("   Nenhum projeto ainda. Clique em \"+ Novo\" para começar.").font(inter(14.0)).color(TEXT_DIM));
                        }
                        for (path, m) in projects {
                            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                            if !q.is_empty() && !name.to_lowercase().contains(&q) {
                                continue;
                            }
                            if project_row(ui, &name, &relative(m), list.width()) {
                                open = Some(path);
                            }
                        }
                    }
                    ProjectsTab::Drive => {
                        if !self.drive_ready() {
                            ui.add_space(30.0);
                            ui.label(egui::RichText::new("   Conecte sua conta Google para ver seus projetos no Drive.").font(inter(14.0)).color(TEXT_DIM));
                            if ui.button("Conectar conta Google").clicked() {
                                self.settings = Some(SettingsPage::Drive);
                            }
                            return;
                        }
                        if self.drive_busy && self.remote_projects.is_empty() {
                            ui.add_space(30.0);
                            ui.spinner();
                        }
                        let local: Vec<String> = project::list_projects(&self.cfg.workspace())
                            .iter()
                            .map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned())
                            .collect();
                        for name in self.remote_projects.clone() {
                            if !q.is_empty() && !name.to_lowercase().contains(&q) {
                                continue;
                            }
                            let here = local.contains(&name);
                            let status = if here { "no computador" } else { "baixar" };
                            if project_row(ui, &name, status, list.width()) {
                                if here {
                                    open = Some(self.cfg.workspace().join(&name));
                                } else {
                                    download = Some(name);
                                }
                            }
                        }
                    }
                }
            });
        });
        if let Some(p) = open {
            self.start_open(p);
        }
        if let Some(n) = download {
            self.download_project(n);
        }
    }

    // ================= tela do editor =================

    pub(super) fn editor_screen(&mut self, ui: &mut Ui, full: Rect) {
        let sw = self.sidebar_width(full, false);
        if sw > 0.0 {
            let side = Rect::from_min_max(full.min, pos2(full.left() + sw, full.bottom()));
            self.editor_sidebar(ui, side);
            if self.project.is_none() {
                return;
            }
        }

        // painel preto que ocupa o resto da janela
        let main = Rect::from_min_max(pos2(full.left() + sw + 2.0, full.top() + 8.0), full.max);
        ui.painter().rect_filled(main, egui::Rounding { nw: 16.0, sw: 16.0, ne: 0.0, se: 0.0 }, EDITOR_BG);

        // ----- divisória arrastável entre código e PDF -----
        let usable = main.width() - 7.0;
        let min_frac = (SPLIT_MIN_EDITOR / usable).min(0.5);
        let max_frac = (1.0 - SPLIT_MIN_PDF / usable).max(0.5);
        let split_x = main.left() + usable * self.cfg.split.clamp(min_frac, max_frac);
        let handle = Rect::from_min_max(pos2(split_x - 4.0, main.top() + 10.0), pos2(split_x + 6.0, main.bottom() - 4.0));
        let hr = ui.interact(handle, ui.id().with("split"), Sense::click_and_drag());
        if hr.hovered() || hr.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            let c = handle.center();
            let col = if hr.dragged() { TEXT_DIM } else { Color32::from_gray(0x55) };
            ui.painter().rect_filled(Rect::from_center_size(c, vec2(3.0, 40.0)), 2.0, col);
        }
        if hr.dragged() {
            if let Some(pos) = hr.interact_pointer_pos() {
                self.cfg.split = ((pos.x - main.left()) / usable).clamp(min_frac, max_frac);
            }
        }
        if hr.drag_stopped() {
            self.cfg.save();
        }
        if hr.double_clicked() {
            self.cfg.split = 0.5;
            self.cfg.save();
        }

        let editor = Rect::from_min_max(main.min, pos2(split_x - 4.0, main.bottom()));
        let pdf = Rect::from_min_max(pos2(split_x + 6.0, main.top() + 10.0), pos2(main.right() - 7.0, main.bottom() - 4.0));
        self.editor_panel(ui, editor);
        self.pdf_card(ui, pdf);
    }

    fn editor_sidebar(&mut self, ui: &mut Ui, rect: Rect) {
        self.sidebar_top(ui, rect);
        let p = ui.painter().clone();
        let x0 = rect.left();

        // ----- seletor do projeto (volta à lista) + botão da conta -----
        let name = self.project.as_ref().map(|p| p.name()).unwrap_or_default();
        let sel = Rect::from_min_max(pos2(x0 + 12.0, rect.top() + 62.0), pos2(rect.right() - 50.0, rect.top() + 96.0));
        let sr = ui.interact(sel, ui.id().with("proj_sel"), Sense::click());
        p.rect_filled(sel, 10.0, if sr.hovered() || self.project_menu { HOVER } else { PANEL });
        p.rect_stroke(sel, 10.0, Stroke::new(1.0, DIVIDER));
        let g = p.layout_no_wrap(name, semibold(13.5), TEXT);
        p.with_clip_rect(Rect::from_min_max(sel.min, pos2(sel.right() - 30.0, sel.bottom())))
            .galley(pos2(sel.left() + 12.0, sel.center().y - g.size().y / 2.0), g, TEXT);
        if self.project_menu {
            chevron_up(&p, pos2(sel.right() - 18.0, sel.center().y), 4.5, TEXT);
        } else {
            chevron_down(&p, pos2(sel.right() - 18.0, sel.center().y), 4.5, TEXT);
        }
        if sr.clicked() {
            self.project_menu = !self.project_menu;
        }
        self.project_menu_popup(ui, sel, &sr);
        if self.project.is_none() {
            return;
        }

        // o logo volta para a lista de projetos
        let lr = ui
            .interact(Rect::from_center_size(pos2(x0 + 24.0, rect.top() + 32.0), vec2(30.0, 30.0)), ui.id().with("home"), Sense::click())
            .on_hover_text("Voltar aos projetos");
        if lr.clicked() {
            self.close_project();
            return;
        }
        let acc = Rect::from_center_size(pos2(rect.right() - 27.0, sel.center().y), vec2(32.0, 32.0));
        let ar = ui.interact(acc, ui.id().with("acc_btn"), Sense::click()).on_hover_text("Conta e Google Drive");
        p.circle_filled(acc.center(), 16.0, if ar.hovered() { Color32::from_gray(225) } else { Color32::WHITE });
        person_icon(&p, acc.center() + vec2(-1.5, 0.0), 11.0, PAPER_TEXT);
        p.line_segment([acc.center() + vec2(4.0, 2.5), acc.center() + vec2(9.0, 2.5)], Stroke::new(1.1, PAPER_TEXT));
        p.line_segment([acc.center() + vec2(6.5, 0.0), acc.center() + vec2(6.5, 5.0)], Stroke::new(1.1, PAPER_TEXT));
        if ar.clicked() {
            self.settings = Some(SettingsPage::Drive);
        }

        // ----- aba Arquivos + importar -----
        let ty = rect.top() + 125.0;
        p.text(pos2(x0 + 16.0, ty), Align2::LEFT_CENTER, "Arquivos", inter(14.0), TEXT);
        let tw = ui.fonts(|f| f.layout_no_wrap("Arquivos".into(), inter(14.0), TEXT).size().x);
        p.line_segment([pos2(x0 + 16.0, ty + 13.0), pos2(x0 + 16.0 + tw, ty + 13.0)], Stroke::new(1.5, TEXT));
        let plus = Rect::from_center_size(pos2(rect.right() - 24.0, ty), vec2(26.0, 26.0));
        let pr = icon_button(ui, plus, "import", HOVER).on_hover_text("Importar arquivo");
        p.line_segment([plus.center() + vec2(-5.5, 0.0), plus.center() + vec2(5.5, 0.0)], Stroke::new(1.3, TEXT_DIM));
        p.line_segment([plus.center() + vec2(0.0, -5.5), plus.center() + vec2(0.0, 5.5)], Stroke::new(1.3, TEXT_DIM));
        if pr.clicked() {
            self.import_file();
        }

        // ----- lista de arquivos -----
        let bottom = rect.bottom() - ACCOUNT_H;
        let outline_h = if self.outline_open { (36.0 + self.outline.len() as f32 * 24.0 + 12.0).clamp(48.0, rect.height() * 0.4) } else { 48.0 };
        let files_rect = Rect::from_min_max(pos2(x0 + 10.0, rect.top() + 152.0), pos2(rect.right() - 10.0, bottom - outline_h));
        let files = self.project.as_ref().map(|p| p.files.clone()).unwrap_or_default();
        let mut clicked = None;
        ui.allocate_new_ui(UiBuilder::new().max_rect(files_rect), |ui| {
            egui::ScrollArea::vertical().id_salt("files").show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for f in &files {
                    let selected = self.open_file.as_ref() == Some(f);
                    let (r, resp) = ui.allocate_exact_size(vec2(files_rect.width(), 36.0), Sense::click());
                    let fill = if selected { SEL } else if resp.hovered() { HOVER } else { Color32::TRANSPARENT };
                    ui.painter().rect_filled(r, 8.0, fill);
                    let label = f.to_string_lossy().replace('\\', "/");
                    let g = ui.painter().layout_no_wrap(label, inter(13.5), TEXT);
                    ui.painter()
                        .with_clip_rect(r.shrink(4.0))
                        .galley(pos2(r.left() + 26.0, r.center().y - g.size().y / 2.0), g, TEXT);
                    if resp.clicked() {
                        clicked = Some(f.clone());
                    }
                }
            });
        });
        if let Some(f) = clicked {
            self.open_path(f);
        }

        // ----- Estrutura -----
        let oy = bottom - outline_h;
        let ohdr = Rect::from_min_size(pos2(x0 + 8.0, oy + 6.0), vec2(rect.width() - 16.0, 30.0));
        let or = ui.interact(ohdr, ui.id().with("outline_hdr"), Sense::click());
        if or.hovered() {
            p.rect_filled(ohdr, 8.0, HOVER);
        }
        let cc = pos2(x0 + 22.0, ohdr.center().y);
        if self.outline_open {
            chevron_down(&p, cc, 4.0, TEXT);
        } else {
            chevron_side(&p, cc, 4.0, true, TEXT);
        }
        p.text(pos2(x0 + 34.0, ohdr.center().y), Align2::LEFT_CENTER, "Estrutura", inter(14.0), TEXT);
        if or.clicked() {
            self.outline_open = !self.outline_open;
        }
        if self.outline_open {
            let orect = Rect::from_min_max(pos2(x0 + 10.0, ohdr.bottom() + 4.0), pos2(rect.right() - 10.0, bottom - 6.0));
            let mut jump = None;
            ui.allocate_new_ui(UiBuilder::new().max_rect(orect), |ui| {
                egui::ScrollArea::vertical().id_salt("outline").show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for item in &self.outline {
                        let (r, resp) = ui.allocate_exact_size(vec2(orect.width(), 24.0), Sense::click());
                        if resp.hovered() {
                            ui.painter().rect_filled(r, 6.0, HOVER);
                        }
                        let col = if resp.hovered() { TEXT } else { TEXT_DIM };
                        let g = ui.painter().layout_no_wrap(item.title.clone(), inter(11.5), col);
                        ui.painter()
                            .with_clip_rect(r)
                            .galley(pos2(r.left() + 16.0 + item.level as f32 * 10.0, r.center().y - g.size().y / 2.0), g, col);
                        if resp.clicked() {
                            jump = Some(item.line);
                        }
                    }
                });
            });
            if jump.is_some() {
                self.jump_to_line = jump;
            }
        }

        let acc = Rect::from_min_max(pos2(rect.left(), bottom), rect.max);
        self.account_block(ui, acc);
    }

    /// Painel do código: barra com a aba do arquivo e o editor.
    fn editor_panel(&mut self, ui: &mut Ui, rect: Rect) {
        let p = ui.painter().clone();
        let bar_y = rect.top() + 33.0;
        let mut x = rect.left() + 18.0;

        if !self.cfg.sidebar_open {
            self.reopen_sidebar_button(ui, pos2(x + 12.0, bar_y));
            x += 32.0;
        }
        // ⊕ novo arquivo / importar
        let add = Rect::from_center_size(pos2(x + 12.0, bar_y), vec2(26.0, 26.0));
        let addr = icon_button(ui, add, "add_file", SEL).on_hover_text("Importar arquivo");
        p.circle_stroke(add.center(), 6.0, Stroke::new(1.2, TEXT_DIM));
        p.line_segment([add.center() + vec2(-3.0, 0.0), add.center() + vec2(3.0, 0.0)], Stroke::new(1.2, TEXT_DIM));
        p.line_segment([add.center() + vec2(0.0, -3.0), add.center() + vec2(0.0, 3.0)], Stroke::new(1.2, TEXT_DIM));
        if addr.clicked() {
            self.import_file();
        }
        x += 32.0;

        // aba do arquivo aberto
        if let Some(f) = &self.open_file {
            let name = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let label = if self.dirty { format!("{name} •") } else { name };
            let g = p.layout_no_wrap(label, semibold(12.5), TEXT);
            let chip = Rect::from_min_size(pos2(x, bar_y - 18.0), vec2(g.size().x + 44.0, 36.0));
            p.rect_filled(chip, 12.0, SEL);
            p.rect_stroke(chip, 12.0, Stroke::new(1.0, Color32::from_gray(0x60)));
            file_icon(&p, pos2(chip.left() + 16.0, bar_y), TEXT);
            p.galley(pos2(chip.left() + 30.0, bar_y - g.size().y / 2.0), g, TEXT);
        }

        // pílula vermelha de erros (como "Ferramentas ⚠" na inspiração)
        if self.build == BuildState::Error {
            let label = if self.show_log { "Ver PDF" } else { "Erros" };
            let g = p.layout_no_wrap(label.into(), inter(13.0), ERROR);
            let w = g.size().x + 46.0;
            let pill = Rect::from_center_size(pos2(rect.right() - 10.0 - w / 2.0, bar_y), vec2(w, 36.0));
            let r = ui.interact(pill, ui.id().with("errors"), Sense::click()).on_hover_text("Ver o log de compilação");
            p.rect_filled(pill, 10.0, if r.hovered() { Color32::from_rgb(0x55, 0x10, 0x10) } else { ERROR_BG });
            p.galley(pos2(pill.left() + 14.0, bar_y - g.size().y / 2.0), g, ERROR);
            let tc = pos2(pill.right() - 18.0, bar_y);
            let tri = vec![tc + vec2(0.0, -6.0), tc + vec2(6.5, 5.0), tc + vec2(-6.5, 5.0), tc + vec2(0.0, -6.0)];
            p.add(egui::epaint::PathShape::line(tri, Stroke::new(1.2, ERROR)));
            p.line_segment([tc + vec2(0.0, -2.0), tc + vec2(0.0, 1.5)], Stroke::new(1.2, ERROR));
            p.circle_filled(tc + vec2(0.0, 3.3), 0.7, ERROR);
            if r.clicked() {
                self.show_log = !self.show_log;
            }
        }

        let body = Rect::from_min_max(pos2(rect.left() + 4.0, rect.top() + 62.0), pos2(rect.right() - 4.0, rect.bottom() - 6.0));
        self.editor_area(ui, body);
    }

    fn editor_area(&mut self, ui: &mut Ui, rect: Rect) {
        if self.open_file.is_none() {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Escolha um arquivo à esquerda", inter(14.0), TEXT_DIM);
            return;
        }
        let id = egui::Id::new(EDITOR_ID);
        if let Some(line) = self.jump_to_line {
            let idx: usize = self.buffer.lines().take(line).map(|l| l.chars().count() + 1).sum();
            if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
                state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(idx))));
                state.store(ui.ctx(), id);
            }
            ui.ctx().memory_mut(|m| m.request_focus(id));
        }

        let font = FontId::monospace(self.cfg.font_size);
        let wrap = self.cfg.word_wrap;
        let gutter = if self.cfg.line_numbers { 58.0 } else { 14.0 };
        let cache = &mut self.hl_cache;
        let mut layouter = |ui: &Ui, text: &str, wrap_width: f32| {
            let hash = fast_hash(text);
            let size = font.size;
            let job = match cache {
                Some((h, s, job)) if *h == hash && *s == size => job.clone(),
                _ => {
                    let j = highlight(text, &font);
                    *cache = Some((hash, size, j.clone()));
                    j
                }
            };
            let mut job = job;
            job.wrap.max_width = if wrap { wrap_width } else { f32::INFINITY };
            ui.fonts(|f| f.layout_job(job))
        };

        let jump = self.jump_to_line.take();
        let mut changed = false;
        ui.allocate_new_ui(UiBuilder::new().max_rect(rect), |ui| {
            ui.set_clip_rect(rect);
            ui.style_mut().visuals.extreme_bg_color = EDITOR_BG;
            let sa = if wrap { egui::ScrollArea::vertical() } else { egui::ScrollArea::both() };
            sa.id_salt("editor_scroll").auto_shrink([false, false]).show(ui, |ui| {
                let out = egui::TextEdit::multiline(&mut self.buffer)
                    .id(id)
                    .frame(false)
                    .code_editor()
                    .lock_focus(true)
                    .desired_width(f32::INFINITY)
                    .min_size(vec2(rect.width(), rect.height()))
                    .margin(egui::Margin { left: gutter, right: 16.0, top: 2.0, bottom: rect.height() * 0.5 })
                    .layouter(&mut layouter)
                    .show(ui);
                changed = out.response.changed();

                // números de linha
                let mut line = 0usize;
                let mut new_line = true;
                let painter = ui.painter();
                for row in &out.galley.rows {
                    let y = out.galley_pos.y + row.rect.min.y;
                    if new_line {
                        line += 1;
                        if self.cfg.line_numbers {
                            painter.text(
                                pos2(out.galley_pos.x - 18.0, y + 1.0),
                                Align2::RIGHT_TOP,
                                line.to_string(),
                                FontId::monospace(self.cfg.font_size * 0.92),
                                SYN_COMMENT,
                            );
                        }
                        if jump == Some(line - 1) {
                            ui.scroll_to_rect(Rect::from_min_size(pos2(out.galley_pos.x, y), vec2(10.0, row.rect.height())), Some(Align::TOP));
                        }
                    }
                    new_line = row.ends_with_newline;
                }
            });
        });
        if changed {
            self.dirty = true;
            self.last_edit = Instant::now();
            self.outline = project::outline(&self.buffer);
        }
    }

    /// Desfaz/refaz no editor usando o histórico do próprio TextEdit.
    fn undo_redo(&mut self, ctx: &egui::Context, redo: bool) {
        let id = egui::Id::new(EDITOR_ID);
        let Some(mut state) = egui::TextEdit::load_state(ctx, id) else { return };
        let mut undoer = state.undoer();
        let cursor = state.cursor.char_range().unwrap_or(CCursorRange::one(CCursor::new(0)));
        let current = (cursor, self.buffer.clone());
        let next = if redo { undoer.redo(&current).cloned() } else { undoer.undo(&current).cloned() };
        if let Some((c, text)) = next {
            self.buffer = text;
            state.cursor.set_char_range(Some(c));
            self.dirty = true;
            self.last_edit = Instant::now();
            self.outline = project::outline(&self.buffer);
        }
        state.set_undoer(undoer);
        state.store(ctx, id);
        ctx.memory_mut(|m| m.request_focus(id));
    }

    fn pdf_card(&mut self, ui: &mut Ui, rect: Rect) {
        let p = ui.painter().clone();
        p.rect_filled(rect, 16.0, PAPER_BG);
        let bar = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 56.0));
        p.rect_filled(bar, egui::Rounding { nw: 16.0, ne: 16.0, sw: 0.0, se: 0.0 }, PAPER);
        p.line_segment([pos2(rect.left(), bar.bottom()), pos2(rect.right(), bar.bottom())], Stroke::new(1.0, PAPER_LINE));
        let cy = bar.center().y;

        // ----- botão Compilar / Compilado -----
        let (label, color) = match self.build {
            BuildState::Compiling => ("Compilando...", PAPER_DIM),
            BuildState::Ok if !self.dirty => ("Compilado", PAPER_TEXT),
            BuildState::Error => ("Erro", ERROR),
            _ => ("Compilar", PAPER_TEXT),
        };
        let lw = ui.fonts(|f| f.layout_no_wrap(label.into(), inter(14.0), color).size().x);
        let pill = Rect::from_min_size(pos2(bar.left() + 10.0, cy - 19.0), vec2(lw + 52.0 + 34.0, 38.0));
        let main_part = Rect::from_min_max(pill.min, pos2(pill.right() - 34.0, pill.bottom()));
        let arrow_part = Rect::from_min_max(pos2(pill.right() - 34.0, pill.top()), pill.max);
        let mr = ui.interact(main_part, ui.id().with("compile"), Sense::click()).on_hover_text("Compilar (Ctrl+Enter)");
        let ar = ui.interact(arrow_part, ui.id().with("compile_menu"), Sense::click());
        if mr.hovered() {
            p.rect_filled(main_part, egui::Rounding { nw: 19.0, sw: 19.0, ne: 0.0, se: 0.0 }, Color32::from_gray(244));
        }
        if ar.hovered() {
            p.rect_filled(arrow_part, egui::Rounding { nw: 0.0, sw: 0.0, ne: 19.0, se: 19.0 }, Color32::from_gray(244));
        }
        p.rect_stroke(pill, 19.0, Stroke::new(1.0, Color32::from_gray(0xD6)));
        p.line_segment([pos2(arrow_part.left(), pill.top()), pos2(arrow_part.left(), pill.bottom())], Stroke::new(1.0, Color32::from_gray(0xD6)));
        let ic = pos2(main_part.left() + 21.0, cy);
        match self.build {
            BuildState::Compiling => {
                let t = self.t0.elapsed().as_secs_f32() * 6.0;
                p.circle_stroke(ic, 5.5, Stroke::new(1.5, PAPER_LINE));
                p.line_segment([ic, ic + vec2(t.cos(), t.sin()) * 5.5], Stroke::new(1.5, PAPER_TEXT));
            }
            BuildState::Error => {
                p.line_segment([ic + vec2(-4.0, -4.0), ic + vec2(4.0, 4.0)], Stroke::new(1.6, ERROR));
                p.line_segment([ic + vec2(-4.0, 4.0), ic + vec2(4.0, -4.0)], Stroke::new(1.6, ERROR));
            }
            BuildState::Ok if !self.dirty => {
                p.add(egui::epaint::PathShape::line(
                    vec![ic + vec2(-5.5, 0.0), ic + vec2(-1.5, 4.5), ic + vec2(6.0, -5.0)],
                    Stroke::new(1.6, PAPER_TEXT),
                ));
            }
            _ => theme::triangle_right(&p, ic, 10.0, PAPER_TEXT),
        }
        p.text(pos2(ic.x + 16.0, cy), Align2::LEFT_CENTER, label, inter(14.0), color);
        chevron_down(&p, arrow_part.center() + vec2(-2.0, 0.0), 4.5, PAPER_TEXT);
        if mr.clicked() {
            self.compile();
        }
        let menu_id = ui.id().with("compile_popup");
        if ar.clicked() {
            ui.memory_mut(|m| m.toggle_popup(menu_id));
        }
        egui::popup_below_widget(ui, menu_id, &ar, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(230.0);
            if menu_item(ui, "Compilar agora      Ctrl+Enter") {
                self.compile();
            }
            let live = if self.cfg.live_compile { "✔ Compilação em tempo real" } else { "   Compilação em tempo real" };
            if menu_item(ui, live) {
                self.cfg.live_compile = !self.cfg.live_compile;
                self.cfg.save();
            }
            if menu_item(ui, if self.show_log { "Ver PDF" } else { "Ver log de compilação" }) {
                self.show_log = !self.show_log;
            }
        });

        // ----- lado direito: ⋯, baixar, zoom, página -----
        let mut rx = bar.right() - 12.0;
        let more = Rect::from_center_size(pos2(rx - 14.0, cy), vec2(30.0, 30.0));
        let more_r = icon_button(ui, more, "more", Color32::from_gray(240));
        for dx in [-5.0, 0.0, 5.0] {
            p.circle_filled(more.center() + vec2(dx, 0.0), 1.4, PAPER_TEXT);
        }
        let more_id = ui.id().with("more_popup");
        if more_r.clicked() {
            ui.memory_mut(|m| m.toggle_popup(more_id));
        }
        egui::popup_below_widget(ui, more_id, &more_r, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(230.0);
            if menu_item(ui, "Abrir no leitor de PDF") {
                if let Some(pdf) = &self.pdf_path {
                    let _ = open::that(pdf);
                }
            }
            if menu_item(ui, "Sincronizar com o Google Drive") {
                self.sync();
            }
            if menu_item(ui, "Abrir pasta do projeto") {
                if let Some(p) = &self.project {
                    let _ = open::that(&p.root);
                }
            }
        });
        rx -= 34.0;

        let dl = Rect::from_center_size(pos2(rx - 14.0, cy), vec2(30.0, 30.0));
        let dr = icon_button(ui, dl, "download", Color32::from_gray(240)).on_hover_text("Salvar PDF como...");
        let s = Stroke::new(1.3, PAPER_TEXT);
        p.circle_stroke(dl.center(), 7.5, s);
        p.line_segment([dl.center() + vec2(0.0, -3.5), dl.center() + vec2(0.0, 3.0)], s);
        p.line_segment([dl.center() + vec2(-2.8, 0.5), dl.center() + vec2(0.0, 3.2)], s);
        p.line_segment([dl.center() + vec2(2.8, 0.5), dl.center() + vec2(0.0, 3.2)], s);
        if dr.clicked() {
            self.save_pdf_as();
        }
        rx -= 40.0;

        let zl = self.cfg.pdf_zoom.label();
        let zw = ui.fonts(|f| f.layout_no_wrap(zl.clone(), inter(14.0), PAPER_TEXT).size().x) + 56.0;
        let zr = Rect::from_min_max(pos2(rx - zw, cy - 16.0), pos2(rx, cy + 16.0));
        if zr.left() > pill.right() + 10.0 {
            let zresp = icon_button(ui, zr, "zoom", Color32::from_gray(242));
            let zc = pos2(zr.left() + 14.0, cy);
            p.line_segment([zc + vec2(-4.0, 4.5), zc + vec2(-4.0, 1.0)], s);
            p.line_segment([zc + vec2(-4.0, 4.5), zc + vec2(-0.5, 4.5)], s);
            p.line_segment([zc + vec2(4.0, -4.5), zc + vec2(4.0, -1.0)], s);
            p.line_segment([zc + vec2(4.0, -4.5), zc + vec2(0.5, -4.5)], s);
            p.text(pos2(zr.left() + 28.0, cy), Align2::LEFT_CENTER, zl, inter(14.0), PAPER_TEXT);
            chevron_down(&p, pos2(zr.right() - 14.0, cy), 4.5, PAPER_TEXT);
            let zoom_id = ui.id().with("zoom_popup");
            if zresp.clicked() {
                ui.memory_mut(|m| m.toggle_popup(zoom_id));
            }
            egui::popup_below_widget(ui, zoom_id, &zresp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                ui.set_min_width(140.0);
                for z in Zoom::ALL {
                    if menu_item(ui, &z.label()) {
                        self.cfg.pdf_zoom = z;
                        self.cfg.save();
                    }
                }
            });
            rx = zr.left() - 18.0;
        }

        let n = self.pages.len().max(1);
        let total = format!("de {:02}", n);
        let tw = ui.fonts(|f| f.layout_no_wrap(total.clone(), inter(14.0), PAPER_DIM).size().x);
        let px = rx - tw - 36.0;
        if px > pill.right() + 10.0 {
            let cur = format!("{:02}", (self.current_page + 1).min(n));
            p.text(pos2(px, cy), Align2::LEFT_CENTER, cur, inter(14.0), PAPER_TEXT);
            p.line_segment([pos2(px - 3.0, cy + 15.0), pos2(px + 30.0, cy + 15.0)], Stroke::new(1.0, Color32::from_gray(0xC8)));
            p.text(pos2(rx - tw, cy), Align2::LEFT_CENTER, total, inter(14.0), PAPER_DIM);
        }

        // ----- conteúdo -----
        let body = Rect::from_min_max(pos2(rect.left() + 1.0, bar.bottom() + 1.0), pos2(rect.right() - 1.0, rect.bottom() - 1.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(body), |ui| {
            ui.set_clip_rect(body);
            if self.show_log {
                egui::ScrollArea::vertical().id_salt("log").auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        let text = if self.log.is_empty() { "Nenhum log ainda. Compile o documento." } else { &self.log };
                        ui.add(egui::Label::new(egui::RichText::new(text).font(FontId::monospace(12.0)).color(PAPER_TEXT)).wrap());
                    });
                });
                return;
            }
            if self.pages.is_empty() {
                let msg = match self.build {
                    BuildState::Compiling => "Compilando...",
                    _ => "Compile o documento para ver o PDF aqui\n(Ctrl+Enter)",
                };
                ui.painter().text(body.center(), Align2::CENTER_CENTER, msg, inter(14.0), PAPER_DIM);
                return;
            }
            let avail = body.width() - 48.0;
            let target = self.scroll_to_page.take();
            let out = egui::ScrollArea::both().id_salt("pdf_scroll").auto_shrink([false, false]).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(14.0);
                    let mut rects = vec![];
                    for (i, page) in self.pages.iter().enumerate() {
                        let size = match self.cfg.pdf_zoom {
                            Zoom::Fit => page.size_pt * (avail / page.size_pt.x),
                            Zoom::Percent(pc) => page.size_pt * (pc as f32 / 100.0) * (96.0 / 72.0),
                        };
                        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
                        let pt = ui.painter();
                        pt.add(egui::epaint::Shadow { offset: vec2(0.0, 2.0), blur: 10.0, spread: 0.0, color: Color32::from_black_alpha(28) }.as_shape(r, 4.0));
                        egui::Image::new(&page.tex).rounding(4.0).paint_at(ui, r);
                        if target == Some(i) {
                            ui.scroll_to_rect(r, Some(Align::TOP));
                        }
                        rects.push(r);
                        ui.add_space(16.0);
                    }
                    ui.add_space(60.0); // espaço para a barra flutuante
                    rects
                })
                .inner
            });
            let mid = body.center().y;
            if let Some(i) = out.inner.iter().position(|r| r.bottom() > mid) {
                self.current_page = i;
            }
        });

        // ----- barra flutuante: desfazer, refazer, páginas -----
        let fl = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 34.0), vec2(228.0, 44.0));
        if fl.width() < rect.width() - 20.0 {
            p.rect_filled(fl, 22.0, WINDOW_BG);
            let items: [(f32, &str, &str); 4] = [(24.0, "undo", "Desfazer (Ctrl+Z)"), (52.0, "redo", "Refazer (Ctrl+Y)"), (84.0, "prev", "Página anterior"), (204.0, "next", "Próxima página")];
            for (dx, id, tip) in items {
                let r = Rect::from_center_size(pos2(fl.left() + dx, fl.center().y), vec2(26.0, 26.0));
                let resp = icon_button(ui, r, id, SEL).on_hover_text(tip);
                let c = r.center();
                match id {
                    "undo" | "redo" => {
                        let d = if id == "undo" { -1.0 } else { 1.0 };
                        let pts: Vec<Pos2> = (0..=14)
                            .map(|i| {
                                let a = (-0.25 + 1.45 * i as f32 / 14.0) * std::f32::consts::PI;
                                c + vec2(-d * a.cos() * 6.0, a.sin() * 6.0)
                            })
                            .collect();
                        let start = pts[0];
                        p.add(egui::epaint::PathShape::line(pts, Stroke::new(1.3, TEXT)));
                        p.line_segment([start, start + vec2(0.0, -4.0)], Stroke::new(1.3, TEXT));
                        p.line_segment([start, start + vec2(d * 4.0, 0.5)], Stroke::new(1.3, TEXT));
                        if resp.clicked() {
                            self.undo_redo(ui.ctx(), id == "redo");
                        }
                    }
                    _ => {
                        chevron_side(&p, c, 4.5, id == "next", TEXT);
                        if resp.clicked() && !self.pages.is_empty() {
                            let n = self.pages.len();
                            let cur = self.current_page.min(n - 1);
                            let to = if id == "next" { (cur + 1).min(n - 1) } else { cur.saturating_sub(1) };
                            self.current_page = to;
                            self.scroll_to_page = Some(to);
                        }
                    }
                }
            }
            let label = if self.pages.is_empty() { "Ir para o PDF".to_string() } else { format!("Página {} de {}", (self.current_page + 1).min(self.pages.len()), self.pages.len()) };
            p.text(pos2(fl.left() + 144.0, fl.center().y), Align2::CENTER_CENTER, label, inter(11.5), TEXT);
        }
    }

    fn save_pdf_as(&mut self) {
        let Some(pdf) = self.pdf_path.clone() else {
            self.notify("Compile o documento primeiro");
            return;
        };
        let name = self.project.as_ref().map(|p| format!("{}.pdf", p.name())).unwrap_or_else(|| "documento.pdf".into());
        if let Some(dest) = rfd::FileDialog::new().set_file_name(name).add_filter("PDF", &["pdf"]).save_file() {
            match fs::copy(&pdf, &dest) {
                Ok(_) => self.notify("PDF salvo"),
                Err(e) => self.notify(format!("Erro ao salvar PDF: {e}")),
            }
        }
    }
}
