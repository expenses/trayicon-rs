use crate::{Error, IconBase};

/// Purpose of this struct is to keep hicon handle, and drop it when the struct
/// is dropped
#[derive(Debug, Clone)]
pub struct KdeIcon {
    pub width: u32,
    pub height: u32,
    pub argb_pixels: Option<Vec<u8>>,
}

impl IconBase for KdeIcon {
    fn from_buffer(
        buffer: std::borrow::Cow<'static, [u8]>,
        width: Option<u32>,
        height: Option<u32>,
    ) -> Result<KdeIcon, Error> {
        if let (Some(width), Some(height)) = (width, height) {
            Ok(KdeIcon {
                width,
                height,
                argb_pixels: Some(buffer.to_vec()),
            })
        } else {
            Ok(KdeIcon {
                width: 0,
                height: 0,
                argb_pixels: None,
            })
        }
    }
}

unsafe impl Send for KdeIcon {}
unsafe impl Sync for KdeIcon {}
