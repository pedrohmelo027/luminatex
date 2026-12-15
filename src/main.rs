#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod compile;
mod config;
mod drive;
mod pdf_view;
mod project;
mod theme;

/// Gera o arquivo .ico do logo (usado no ícone do .exe): `luminatex --export-icon assets/icon.ico`
fn export_icon(path: &str) {
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let images: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&s| {
            let rgba = theme::logo_rgba(s);
            let mut dib = Vec::new();
            for v in [40u32, s, s * 2] {
                dib.extend(v.to_le_bytes());
            }
            dib.extend(1u16.to_le_bytes());
            dib.extend(32u16.to_le_bytes());
            dib.extend([0u8; 24]);
            for y in (0..s).rev() {
                for x in 0..s {
                    let i = ((y * s + x) * 4) as usize;
                    dib.extend([rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
                }
            }
            let mask_row = ((s + 31) / 32 * 4) as usize;
            dib.extend(vec![0u8; mask_row * s as usize]);
            dib
        })
        .collect();
    let mut ico = vec![0u8, 0, 1, 0];
    ico.extend((sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (s, img) in sizes.iter().zip(&images) {
        let d = if *s >= 256 { 0 } else { *s as u8 };
        ico.extend([d, d, 0, 0]);
        ico.extend(1u16.to_le_bytes());
        ico.extend(32u16.to_le_bytes());
        ico.extend((img.len() as u32).to_le_bytes());
        ico.extend(offset.to_le_bytes());
        offset += img.len() as u32;
    }
    for img in images {
        ico.extend(img);
    }
    std::fs::write(path, ico).expect("não foi possível gravar o ícone");
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--export-icon" {
        export_icon(&args[2]);
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("LuminaTeX")
            .with_inner_size([1440.0, 1000.0])
            .with_min_inner_size([960.0, 640.0])
            .with_icon(egui::IconData { rgba: theme::logo_rgba(256), width: 256, height: 256 }),
        ..Default::default()
    };
    eframe::run_native(
        "LuminaTeX",
        options,
        Box::new(|cc| Ok(Box::new(app::LuminaApp::new(cc)))),
    )
}
