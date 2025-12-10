use anyhow::{Context, Result};
use ashpd::desktop::screenshot::Screenshot;
use std::path::PathBuf;

use super::{CaptureImage, PixelFormat, ScreenCapture};

pub struct WaylandCapture {
    last_capture: Option<CaptureImage>,
}

impl WaylandCapture {
    pub fn new() -> Result<Self> {
        Ok(Self { last_capture: None })
    }

    fn capture_via_portal(&self) -> Result<CaptureImage> {
        // Use tokio runtime for async portal call
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .context("Failed to create tokio runtime")?;

        rt.block_on(async {
            let response = Screenshot::request()
                .interactive(false)
                .modal(false)
                .send()
                .await
                .context("Failed to request screenshot")?
                .response()
                .context("Screenshot request failed")?;

            // The URI is a file:// path to the screenshot
            let path = response.uri().path();
            let path = PathBuf::from(path);

            // Load the image
            let img = image::open(&path)
                .with_context(|| format!("Failed to load screenshot from {:?}", path))?
                .to_rgba8();

            // Clean up temporary file
            let _ = std::fs::remove_file(&path);

            let (width, height) = img.dimensions();
            let data = img.into_raw();

            Ok(CaptureImage::new(width, height, data, PixelFormat::Rgba))
        })
    }
}

impl ScreenCapture for WaylandCapture {
    fn capture(&mut self) -> Result<CaptureImage> {
        let capture = self.capture_via_portal()?;
        self.last_capture = Some(capture.clone());
        Ok(capture)
    }

    fn refresh(&mut self) -> Result<CaptureImage> {
        self.capture()
    }
}
