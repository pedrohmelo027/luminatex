//! Renderização do PDF dentro do app com o hayro (100% Rust).

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};
use std::path::Path;

pub struct RenderedPage {
    pub width: usize,
    pub height: usize,
    /// RGBA pré-multiplicado
    pub rgba: Vec<u8>,
    /// Tamanho da página em pontos PDF (1/72 pol.)
    pub size_pt: [f32; 2],
}

pub fn render_file(path: &Path, scale: f32) -> Result<Vec<RenderedPage>, String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let pdf = Pdf::new(data).map_err(|e| format!("PDF inválido: {e:?}"))?;
    let settings = InterpreterSettings::default();
    let cache = RenderCache::new();
    let render_settings = RenderSettings::default();
    let pixmap_settings = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: WHITE,
    };
    let mut out = vec![];
    for page in pdf.pages().iter() {
        let (w, h) = page.render_dimensions();
        let pm = render(page, &cache, &settings, &render_settings, &pixmap_settings);
        out.push(RenderedPage {
            width: pm.width() as usize,
            height: pm.height() as usize,
            rgba: pm.data_as_u8_slice().to_vec(),
            size_pt: [w, h],
        });
    }
    Ok(out)
}
