//! Captura da tela para mandar ao Claude: reduz para <= 1568 px, salva PNG em work\shots e
//! guarda só os 10 mais recentes.

use crate::win;
use eframe::egui::ColorImage;
use image::imageops::FilterType;
use std::path::{Path, PathBuf};

const MAX_SIDE: u32 = 1568;
const KEEP: usize = 10;

pub struct Shot {
    pub path: PathBuf,
    pub thumb: ColorImage,
}

pub fn take(x: i32, y: i32, work_dir: &Path) -> Result<Shot, String> {
    let img = win::capture_monitor(x, y)?;
    let (w, h) = img.dimensions();
    let scale = (MAX_SIDE as f32 / w.max(h) as f32).min(1.0);
    let img = if scale < 1.0 {
        image::imageops::resize(
            &img,
            (w as f32 * scale) as u32,
            (h as f32 * scale) as u32,
            FilterType::Triangle,
        )
    } else {
        img
    };

    let dir = work_dir.join("shots");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let path = dir.join(format!("shot-{stamp}.png"));
    img.save(&path).map_err(|e| e.to_string())?;
    prune(&dir);

    let tw = 320u32;
    let th = (img.height() as f32 * tw as f32 / img.width() as f32).max(1.0) as u32;
    let small = image::imageops::resize(&img, tw, th, FilterType::Triangle);
    let thumb = ColorImage::from_rgba_unmultiplied([tw as usize, th as usize], small.as_raw());
    Ok(Shot { path, thumb })
}

fn prune(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<_> = rd
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("shot-"))
        .map(|e| e.path())
        .collect();
    files.sort();
    if files.len() > KEEP {
        for f in &files[..files.len() - KEEP] {
            let _ = std::fs::remove_file(f);
        }
    }
}
