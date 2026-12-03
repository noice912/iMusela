//! Pictures on their way to a page.

use base64::Engine;

/// The picture in `bytes` as an address a page can show as it is. The kind of
/// picture is read from its first bytes; anything unknown is called a JPEG,
/// which a page then simply fails to show.
pub fn data_url(bytes: &[u8]) -> String {
    let kind = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "png"
    } else if bytes.starts_with(b"BM") {
        "bmp"
    } else {
        "jpeg"
    };
    let mut url = format!("data:image/{kind};base64,");
    base64::engine::general_purpose::STANDARD.encode_string(bytes, &mut url);
    url
}

/// The picture in `bytes` made at most `size` pixels on its longer side, as a
/// JPEG; `None` when the bytes are not a picture this can read.
pub fn thumbnail(bytes: &[u8], size: u32) -> Option<Vec<u8>> {
    let picture = image::load_from_memory(bytes).ok()?;
    let small = picture.thumbnail(size, size).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85).encode_image(&small).ok()?;
    Some(out)
}
