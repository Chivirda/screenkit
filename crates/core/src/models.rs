use image::RgbaImage;

#[derive(Debug, Clone)]
pub enum CaptureTarget {
    FullScreen { display_id: String },
    Window { window_id: String },
    Region { x: u32, y: u32, width: u32, height: u32 },
}

#[derive(Debug, Clone)]
pub struct ImageAsset {
    pub width: u32,
    pub height: u32,
    pub pixels: RgbaImage,
}
