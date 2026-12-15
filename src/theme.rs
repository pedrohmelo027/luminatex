//! Cores, fontes e pequenos desenhos do LuminaTeX (fiel ao protótipo "TELA PADRÃO").

use egui::{
    epaint::PathShape, pos2, vec2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter,
    Pos2, Rect, Rounding, Stroke,
};

// ---------- paleta (medida nas imagens de inspiração) ----------
/// Fundo da janela e da barra lateral
pub const WINDOW_BG: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);
pub const PANEL: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);
/// Painel principal da lista de projetos
pub const MAIN: Color32 = Color32::from_rgb(0x1F, 0x1F, 0x20);
/// Fundo do editor de código
pub const EDITOR_BG: Color32 = Color32::BLACK;
/// Item selecionado, botões e chips
pub const SEL: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x2A);
pub const BORDER: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);
pub const DIVIDER: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
pub const TEXT: Color32 = Color32::WHITE;
pub const TEXT_DIM: Color32 = Color32::from_rgb(0xA8, 0xA8, 0xA8);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x6E, 0x6E, 0x6E);
pub const HOVER: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);
pub const PAPER: Color32 = Color32::WHITE;
pub const PAPER_BG: Color32 = Color32::from_rgb(0xF5, 0xF5, 0xF5);
pub const PAPER_TEXT: Color32 = Color32::from_rgb(25, 25, 25);
pub const PAPER_DIM: Color32 = Color32::from_rgb(140, 140, 140);
pub const PAPER_LINE: Color32 = Color32::from_rgb(222, 222, 222);
pub const MODAL_BG: Color32 = Color32::from_rgb(0x1F, 0x1F, 0x20);
pub const PILL: Color32 = SEL;
pub const ERROR: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x6B);
pub const ERROR_BG: Color32 = Color32::from_rgb(0x44, 0x0A, 0x0A);

// Realce de sintaxe do editor
pub const SYN_TEXT: Color32 = Color32::from_rgb(0xE6, 0xE6, 0xE6);
pub const SYN_CMD: Color32 = Color32::from_rgb(0x98, 0xB0, 0x73);
pub const SYN_BRACE: Color32 = Color32::from_rgb(0xE5, 0xB8, 0x5C);
pub const SYN_COMMENT: Color32 = Color32::from_rgb(0x85, 0x85, 0x85);
pub const SYN_MATH: Color32 = Color32::from_rgb(0x98, 0xC3, 0x79);

// Logo (orbe de luz)
const LOGO_A: Color32 = Color32::from_rgb(86, 120, 240);
const LOGO_B: Color32 = Color32::from_rgb(70, 185, 235);
const LOGO_C: Color32 = Color32::from_rgb(120, 235, 215);
pub const ACCENT: Color32 = Color32::from_rgb(150, 230, 245);

// ---------- fontes ----------
pub fn franklin(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("franklin".into()))
}
pub fn franklin_italic(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("franklin_italic".into()))
}
pub fn inter(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}
pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

fn system_font(file: &str) -> Option<Vec<u8>> {
    let mut dirs = vec![];
    if cfg!(windows) {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        dirs.push(std::path::PathBuf::from(windir).join("Fonts"));
        if let Some(l) = dirs::data_local_dir() {
            dirs.push(l.join("Microsoft").join("Windows").join("Fonts"));
        }
    } else {
        dirs.push("/Library/Fonts".into());
        dirs.push("/usr/share/fonts".into());
        if let Some(h) = dirs::home_dir() {
            dirs.push(h.join("Library/Fonts"));
            dirs.push(h.join(".local/share/fonts"));
        }
    }
    dirs.iter().find_map(|d| std::fs::read(d.join(file)).ok())
}

/// Inter vem embutida; Franklin Gothic Medium é lida do sistema (vem com o Windows).
/// Se não existir (macOS/Linux), os títulos usam Inter.
pub fn install(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    let fallback = f.families[&FontFamily::Proportional].clone();

    f.font_data.insert(
        "inter".into(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
    );
    f.font_data.insert(
        "inter_italic".into(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter-Italic.ttf")),
    );
    f.font_data.insert(
        "inter_semibold".into(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter-SemiBold.ttf")),
    );
    f.font_data.insert(
        "jetbrains".into(),
        FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")),
    );
    let franklin = match system_font("framd.ttf") {
        Some(b) => {
            f.font_data.insert("franklin".into(), FontData::from_owned(b));
            "franklin"
        }
        None => "inter",
    };
    let franklin_it = match system_font("framdit.ttf") {
        Some(b) => {
            f.font_data.insert("franklin_it".into(), FontData::from_owned(b));
            "franklin_it"
        }
        None => "inter_italic",
    };

    let with = |first: &str| {
        let mut v = vec![first.to_string(), "inter".to_string()];
        v.extend(fallback.iter().cloned());
        v
    };
    f.families.insert(FontFamily::Proportional, with("inter"));
    f.families.insert(FontFamily::Monospace, with("jetbrains"));
    f.families.insert(FontFamily::Name("semibold".into()), with("inter_semibold"));
    f.families.insert(FontFamily::Name("franklin".into()), with(franklin));
    f.families.insert(FontFamily::Name("franklin_italic".into()), with(franklin_it));
    ctx.set_fonts(f);
}

pub fn install_style(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = WINDOW_BG;
    v.window_fill = PANEL;
    v.window_rounding = Rounding::same(14.0);
    v.window_stroke = Stroke::new(1.0, Color32::from_gray(70));
    v.menu_rounding = Rounding::same(12.0);
    v.extreme_bg_color = Color32::from_rgb(40, 40, 40);
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(120, 170, 255, 90);
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.text_cursor.stroke = Stroke::new(2.0, Color32::WHITE);
    v.override_text_color = Some(TEXT);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = Rounding::same(14.0);
    }
    v.widgets.inactive.weak_bg_fill = PILL;
    v.widgets.inactive.bg_fill = PILL;
    v.widgets.hovered.weak_bg_fill = Color32::from_gray(75);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_gray(60));
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.item_spacing = vec2(8.0, 6.0);
    });
}

// ---------- desenhos ----------

/// Triângulo cheio. `down = true` aponta para baixo.
pub fn triangle(p: &Painter, center: Pos2, size: f32, down: bool, color: Color32) {
    let h = size * 0.5;
    let pts = if down {
        vec![
            pos2(center.x - h, center.y - h * 0.8),
            pos2(center.x + h, center.y - h * 0.8),
            pos2(center.x, center.y + h * 0.8),
        ]
    } else {
        vec![
            pos2(center.x - h, center.y + h * 0.8),
            pos2(center.x + h, center.y + h * 0.8),
            pos2(center.x, center.y - h * 0.8),
        ]
    };
    p.add(PathShape::convex_polygon(pts, color, Stroke::NONE));
}

/// Triângulo apontando para a direita (seção recolhida).
pub fn triangle_right(p: &Painter, center: Pos2, size: f32, color: Color32) {
    let h = size * 0.5;
    p.add(PathShape::convex_polygon(
        vec![
            pos2(center.x - h * 0.8, center.y - h),
            pos2(center.x - h * 0.8, center.y + h),
            pos2(center.x + h * 0.8, center.y),
        ],
        color,
        Stroke::NONE,
    ));
}

/// Chevron fino (⌄) para menus suspensos.
pub fn chevron(p: &Painter, center: Pos2, size: f32, color: Color32) {
    let h = size * 0.5;
    p.add(PathShape::line(
        vec![
            pos2(center.x - h, center.y - h * 0.45),
            pos2(center.x, center.y + h * 0.45),
            pos2(center.x + h, center.y - h * 0.45),
        ],
        Stroke::new(1.5, color),
    ));
}

/// Logo do LuminaTeX: um orbe de luz em camadas.
pub fn logo(p: &Painter, center: Pos2, radius: f32, t: f32) {
    let pulse = 1.0 + 0.04 * (t * 2.2).sin();
    let r = radius * pulse;
    for i in (1..=6).rev() {
        let a = (10 * i) as u8;
        p.circle_filled(center, r * (1.0 + i as f32 * 0.07), Color32::from_rgba_unmultiplied(90, 170, 240, a / 4));
    }
    p.circle_filled(center, r, LOGO_A);
    p.circle_filled(center + vec2(r * 0.08, r * 0.1), r * 0.74, LOGO_B);
    p.circle_filled(center + vec2(r * 0.14, r * 0.18), r * 0.46, LOGO_C);
    // brilho em losango
    let s = r * 0.22;
    let c = center + vec2(-r * 0.05, -r * 0.05);
    p.add(PathShape::convex_polygon(
        vec![pos2(c.x, c.y - s), pos2(c.x + s * 0.7, c.y), pos2(c.x, c.y + s), pos2(c.x - s * 0.7, c.y)],
        Color32::from_rgba_unmultiplied(255, 255, 255, 200),
        Stroke::NONE,
    ));
}

/// O mesmo logo rasterizado em RGBA (ícone da janela e da barra de tarefas).
pub fn logo_rgba(size: u32) -> Vec<u8> {
    let n = size as f32;
    let r = n * 0.40;
    let c = (n / 2.0, n / 2.0);
    let layers: [((f32, f32), f32, [f32; 4]); 4] = [
        ((0.0, 0.0), r, [86.0, 120.0, 240.0, 1.0]),
        ((r * 0.08, r * 0.1), r * 0.74, [70.0, 185.0, 235.0, 1.0]),
        ((r * 0.14, r * 0.18), r * 0.46, [120.0, 235.0, 215.0, 1.0]),
        ((0.0, 0.0), 0.0, [0.0; 4]),
    ];
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut col = [0.0f32; 4];
            let dist = ((px - c.0).powi(2) + (py - c.1).powi(2)).sqrt();
            // halo
            let halo = ((r * 1.42 - dist) / (r * 0.42)).clamp(0.0, 1.0) * 0.35;
            col = blend(col, [90.0, 170.0, 240.0, halo * halo]);
            for ((ox, oy), rr, rgb) in layers.iter().take(3) {
                let d = ((px - c.0 - ox).powi(2) + (py - c.1 - oy).powi(2)).sqrt();
                let a = (rr - d + 0.5).clamp(0.0, 1.0);
                col = blend(col, [rgb[0], rgb[1], rgb[2], a]);
            }
            // brilho em losango
            let s = r * 0.22;
            let (dx, dy) = ((px - c.0 + r * 0.05).abs(), (py - c.1 + r * 0.05).abs());
            let k = dx / (s * 0.7) + dy / s;
            let a = ((1.0 - k) * s * 0.5 + 0.5).clamp(0.0, 1.0) * 0.8;
            col = blend(col, [255.0, 255.0, 255.0, a]);
            let i = ((y * size + x) * 4) as usize;
            out[i] = col[0] as u8;
            out[i + 1] = col[1] as u8;
            out[i + 2] = col[2] as u8;
            out[i + 3] = (col[3] * 255.0) as u8;
        }
    }
    out
}

fn blend(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let a = src[3] + dst[3] * (1.0 - src[3]);
    if a <= 0.0 {
        return [0.0; 4];
    }
    let m = |s: f32, d: f32| (s * src[3] + d * dst[3] * (1.0 - src[3])) / a;
    [m(src[0], dst[0]), m(src[1], dst[1]), m(src[2], dst[2]), a]
}

/// Ícone de página para a lista de projetos.
pub fn page_icon(p: &Painter, rect: Rect) {
    p.rect_filled(rect, 2.0, PAPER);
    let x0 = rect.left() + rect.width() * 0.18;
    let x1 = rect.right() - rect.width() * 0.18;
    let mut y = rect.top() + rect.height() * 0.15;
    let mut i = 0;
    while y < rect.bottom() - rect.height() * 0.12 {
        let w = if i % 4 == 3 { 0.6 } else { 1.0 };
        p.line_segment(
            [pos2(x0, y), pos2(x0 + (x1 - x0) * w, y)],
            Stroke::new(1.0, Color32::from_gray(170)),
        );
        y += rect.height() * 0.085;
        i += 1;
    }
}

/// Interruptor no estilo da tela de configurações.
pub fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = vec2(44.0, 24.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let p = ui.painter();
    if *on {
        p.rect_filled(rect, 12.0, Color32::WHITE);
    } else {
        p.rect_stroke(rect, 12.0, Stroke::new(1.0, Color32::from_gray(95)));
    }
    let x = egui::lerp(rect.left() + 12.0..=rect.right() - 12.0, t);
    let knob = if *on { Color32::from_gray(20) } else { Color32::from_gray(130) };
    p.circle_filled(pos2(x, rect.center().y), 8.0, knob);
    resp
}
