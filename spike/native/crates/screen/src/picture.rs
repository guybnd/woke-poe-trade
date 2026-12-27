//! Pictures from the page and icons from the web, as the screen's are.
use crate::image::Image;
use base64::Engine;

#[derive(Debug, PartialEq)]
pub enum Bad { Format, TooBig }

/// A PNG or JPEG in a data: URL. 8K by 4K is plenty for any screen.
pub fn data_url(url: &str) -> Result<Image, Bad> {
    let code = ["png", "jpeg"].iter().find_map(|k| url.strip_prefix(&format!("data:image/{k};base64,"))).ok_or(Bad::Format)?;
    decode(&base64::engine::general_purpose::STANDARD.decode(code.trim_end()).map_err(|_| Bad::Format)?, 7680 * 4320)
}

/// `most`: how many pixels it may have.
pub fn decode(bytes: &[u8], most: u64) -> Result<Image, Bad> {
    let open = || image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|_| Bad::Format);
    // Its size is at the front: a huge one isn't unpacked to find out.
    let (w, h) = open()?.into_dimensions().map_err(|_| Bad::Format)?;
    if w == 0 || h == 0 { return Err(Bad::Format) }
    if w as u64 * h as u64 > most { return Err(Bad::TooBig) }
    let mut data = open()?.decode().map_err(|_| Bad::Format)?.into_rgba8().into_raw();
    for p in data.as_chunks_mut::<4>().0 { p.swap(0, 2) }
    Ok(Image { w: w as i32, h: h as i32, data: data.into() })
}
