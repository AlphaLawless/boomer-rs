use anyhow::{Context, Result};
use x11rb::connection::Connection;
use x11rb::protocol::shm::{self, ConnectionExt as ShmConnectionExt};
use x11rb::protocol::xproto::{self, ConnectionExt, ImageFormat, Screen};
use x11rb::rust_connection::RustConnection;

use super::{CaptureImage, PixelFormat, ScreenCapture};

pub struct X11Capture {
    conn: RustConnection,
    #[allow(dead_code)] // May be needed for multi-monitor support
    screen_num: usize,
    root: xproto::Window,
    width: u16,
    height: u16,
    shm_seg: Option<ShmSegment>,
}

struct ShmSegment {
    seg_id: shm::Seg,
    shm_id: i32,
    addr: *mut libc::c_void,
    size: usize,
}

impl X11Capture {
    pub fn new() -> Result<Self> {
        let (conn, screen_num) = RustConnection::connect(None)
            .context("Failed to connect to X11 display")?;

        let screen = &conn.setup().roots[screen_num];
        let root = screen.root;
        let width = screen.width_in_pixels;
        let height = screen.height_in_pixels;

        log::info!("X11 screen: {}x{}", width, height);

        // Try to setup SHM for faster capture
        let shm_seg = Self::setup_shm(&conn, width, height).ok();

        if shm_seg.is_some() {
            log::info!("Using MIT-SHM for fast screen capture");
        } else {
            log::info!("MIT-SHM not available, using standard XGetImage");
        }

        Ok(Self {
            conn,
            screen_num,
            root,
            width,
            height,
            shm_seg,
        })
    }

    fn setup_shm(conn: &RustConnection, width: u16, height: u16) -> Result<ShmSegment> {
        // Check if SHM extension is available
        conn.shm_query_version()?.reply()
            .context("SHM extension not available")?;

        let bytes_per_pixel = 4;
        let size = (width as usize) * (height as usize) * bytes_per_pixel;

        // Create shared memory segment
        let shm_id = unsafe {
            libc::shmget(
                libc::IPC_PRIVATE,
                size,
                libc::IPC_CREAT | 0o777,
            )
        };

        if shm_id < 0 {
            anyhow::bail!("Failed to create shared memory segment");
        }

        let addr = unsafe { libc::shmat(shm_id, std::ptr::null(), 0) };
        if addr == (-1isize) as *mut libc::c_void {
            unsafe { libc::shmctl(shm_id, libc::IPC_RMID, std::ptr::null_mut()) };
            anyhow::bail!("Failed to attach shared memory segment");
        }

        let seg_id = conn.generate_id()?;
        conn.shm_attach(seg_id, shm_id as u32, false)?
            .check()
            .context("Failed to attach SHM to X server")?;

        Ok(ShmSegment {
            seg_id,
            shm_id,
            addr,
            size,
        })
    }

    #[allow(dead_code)] // Reserved for multi-monitor support
    fn screen(&self) -> &Screen {
        &self.conn.setup().roots[self.screen_num]
    }

    fn capture_with_shm(&self, seg: &ShmSegment) -> Result<CaptureImage> {
        self.conn.shm_get_image(
            self.root,
            0,
            0,
            self.width,
            self.height,
            !0, // AllPlanes
            ImageFormat::Z_PIXMAP.into(),
            seg.seg_id,
            0,
        )?.reply().context("Failed to get SHM image")?;

        let data = unsafe {
            std::slice::from_raw_parts(seg.addr as *const u8, seg.size).to_vec()
        };

        Ok(CaptureImage::new(
            self.width as u32,
            self.height as u32,
            data,
            PixelFormat::Bgra,
        ))
    }

    fn capture_standard(&self) -> Result<CaptureImage> {
        let reply = self.conn.get_image(
            ImageFormat::Z_PIXMAP,
            self.root,
            0,
            0,
            self.width,
            self.height,
            !0, // AllPlanes
        )?.reply().context("Failed to get X image")?;

        Ok(CaptureImage::new(
            self.width as u32,
            self.height as u32,
            reply.data,
            PixelFormat::Bgra,
        ))
    }
}

impl ScreenCapture for X11Capture {
    fn capture(&mut self) -> Result<CaptureImage> {
        if let Some(ref seg) = self.shm_seg {
            self.capture_with_shm(seg)
        } else {
            self.capture_standard()
        }
    }

    fn refresh(&mut self) -> Result<CaptureImage> {
        // Update screen dimensions in case of resize
        let screen = &self.conn.setup().roots[self.screen_num];
        self.width = screen.width_in_pixels;
        self.height = screen.height_in_pixels;

        self.capture()
    }
}

impl Drop for X11Capture {
    fn drop(&mut self) {
        if let Some(ref seg) = self.shm_seg {
            let _ = self.conn.shm_detach(seg.seg_id);
            unsafe {
                libc::shmdt(seg.addr);
                libc::shmctl(seg.shm_id, libc::IPC_RMID, std::ptr::null_mut());
            }
        }
    }
}
