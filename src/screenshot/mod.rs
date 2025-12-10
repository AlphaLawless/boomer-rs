use anyhow::Result;

#[cfg(feature = "x11")]
pub mod x11;

#[cfg(feature = "wayland")]
pub mod wayland;

/// Raw image data from screen capture
#[derive(Debug, Clone)]
pub struct CaptureImage {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
    pub format: PixelFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Rgb reserved for future backends
pub enum PixelFormat {
    Bgra,
    Rgba,
    Rgb,
}

impl CaptureImage {
    pub fn new(width: u32, height: u32, data: Vec<u8>, format: PixelFormat) -> Self {
        Self {
            width,
            height,
            data,
            format,
        }
    }

    /// Convert to RGBA format if needed
    #[allow(dead_code)] // Reserved for image export feature
    pub fn to_rgba(&self) -> Vec<u8> {
        match self.format {
            PixelFormat::Rgba => self.data.clone(),
            PixelFormat::Bgra => {
                let mut rgba = self.data.clone();
                for chunk in rgba.chunks_exact_mut(4) {
                    chunk.swap(0, 2); // Swap B and R
                }
                rgba
            }
            PixelFormat::Rgb => {
                let mut rgba = Vec::with_capacity(self.data.len() / 3 * 4);
                for chunk in self.data.chunks_exact(3) {
                    rgba.push(chunk[0]);
                    rgba.push(chunk[1]);
                    rgba.push(chunk[2]);
                    rgba.push(255);
                }
                rgba
            }
        }
    }
}

/// Trait for screen capture backends
pub trait ScreenCapture {
    /// Capture the current screen
    fn capture(&mut self) -> Result<CaptureImage>;

    /// Refresh/update the capture (for live mode)
    #[allow(dead_code)] // Reserved for live refresh feature
    fn refresh(&mut self) -> Result<CaptureImage>;
}

/// Detect the current display server and create appropriate capture backend
pub fn create_capture() -> Result<Box<dyn ScreenCapture>> {
    // Check for Wayland first
    if std::env::var("WAYLAND_DISPLAY").is_ok() {
        #[cfg(feature = "wayland")]
        {
            log::info!("Detected Wayland display, using portal capture");
            return Ok(Box::new(wayland::WaylandCapture::new()?));
        }
        #[cfg(not(feature = "wayland"))]
        {
            anyhow::bail!("Wayland detected but wayland feature is not enabled");
        }
    }

    // Fall back to X11
    #[cfg(feature = "x11")]
    {
        log::info!("Using X11 capture");
        Ok(Box::new(x11::X11Capture::new()?))
    }

    #[cfg(not(feature = "x11"))]
    {
        anyhow::bail!("No display server detected or no capture backend available")
    }
}
