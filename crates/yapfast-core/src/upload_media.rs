//! Upload preparation: lossless container metadata stripping and optional
//! oversized-image resizing/compression before sending to Discord or Matrix.

use std::{io::Cursor, path::Path};

use image::{
    DynamicImage, ImageEncoder,
    codecs::{
        jpeg::JpegEncoder,
        png::{CompressionType, FilterType, PngEncoder},
    },
    imageops,
};

use crate::chat::{OutgoingFile, file_size};

/// Maximum file size eligible for automatic image compression before staging rejects it.
pub const MAX_COMPRESSIBLE_IMAGE: u64 = 50 * 1024 * 1024;

const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
const COMPRESSIBLE_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
const RESIZE_CAPS: [u32; 6] = [2560, 1920, 1440, 1080, 800, 600];
const JPEG_QUALITIES: [u8; 4] = [85, 72, 58, 45];

/// Whether `path` has a static-capable raster extension we know how to compress.
pub fn is_compressible_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| COMPRESSIBLE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

/// Reads an `OutgoingFile`, strips EXIF/XMP/comment metadata when requested,
/// and shrinks static images over `compress_to` so they fit the room limit.
pub async fn prepare_upload(file: &OutgoingFile) -> Result<(String, Vec<u8>), String> {
    let file = file.clone();
    tokio::task::spawn_blocking(move || prepare_upload_blocking(&file))
        .await
        .map_err(|_| "Yap Energy could not prepare that file.".to_owned())?
}

/// Synchronous worker for [`prepare_upload`].
pub fn prepare_upload_blocking(file: &OutgoingFile) -> Result<(String, Vec<u8>), String> {
    let mut name = if file.name.is_empty() {
        file.path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        file.name.clone()
    };
    let mut bytes =
        std::fs::read(&file.path).map_err(|_| format!("Yap Energy could not read {name}."))?;
    let ext = Path::new(&name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if file.strip_metadata {
        bytes = strip_metadata(&ext, bytes);
    }
    if let Some(limit) = file.compress_to
        && bytes.len() as u64 > limit
    {
        if !is_compressible_image(&file.path) || is_animated(&bytes) {
            return Err(format!(
                "{name} is {}; files here can be up to {}.",
                file_size(bytes.len() as u64),
                file_size(limit)
            ));
        }
        (name, bytes) = compress_to_limit(&name, &bytes, limit)?;
    }
    Ok((name, bytes))
}

/// Removes EXIF, XMP, IPTC, comments and text metadata from JPEG, PNG and WebP
/// byte streams losslessly without re-encoding image pixels.
pub fn strip_metadata(extension_hint: &str, bytes: Vec<u8>) -> Vec<u8> {
    if bytes.starts_with(&PNG_SIGNATURE) {
        return strip_png(bytes);
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        return strip_jpeg(bytes);
    }
    if is_webp(&bytes) {
        return strip_webp(bytes);
    }
    let _ = extension_hint;
    bytes
}

fn is_webp(bytes: &[u8]) -> bool {
    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP"
}

fn is_animated(bytes: &[u8]) -> bool {
    if bytes.starts_with(&PNG_SIGNATURE) {
        let mut cursor = 8;
        while cursor + 12 <= bytes.len() {
            let len = u32::from_be_bytes(bytes[cursor..cursor + 4].try_into().unwrap()) as usize;
            let kind = &bytes[cursor + 4..cursor + 8];
            if kind == b"acTL" {
                return true;
            }
            let Some(next) = cursor.checked_add(12).and_then(|n| n.checked_add(len)) else {
                break;
            };
            if next > bytes.len() {
                break;
            }
            cursor = next;
        }
        return false;
    }
    if is_webp(bytes) {
        let mut cursor = 12;
        while cursor + 8 <= bytes.len() {
            let kind = &bytes[cursor..cursor + 4];
            let size = u32::from_le_bytes(bytes[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
            if kind == b"ANIM" {
                return true;
            }
            let padded = size.saturating_add(size & 1);
            let Some(next) = cursor.checked_add(8).and_then(|n| n.checked_add(padded)) else {
                break;
            };
            cursor = next;
        }
        return false;
    }
    bytes.starts_with(b"GIF8")
}

fn strip_png(bytes: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&PNG_SIGNATURE);
    let mut cursor = 8;
    let mut saw_ihdr = false;
    let mut saw_iend = false;
    while cursor + 12 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[cursor..cursor + 4].try_into().unwrap()) as usize;
        let Some(end) = cursor.checked_add(12).and_then(|n| n.checked_add(len)) else {
            return bytes;
        };
        if end > bytes.len() {
            return bytes;
        }
        let kind = &bytes[cursor + 4..cursor + 8];
        if kind == b"IHDR" {
            saw_ihdr = true;
        }
        if kind == b"IEND" {
            saw_iend = true;
        }
        let drop_chunk = matches!(kind, b"eXIf" | b"tEXt" | b"zTXt" | b"iTXt" | b"tIME");
        if !drop_chunk {
            out.extend_from_slice(&bytes[cursor..end]);
        }
        cursor = end;
        if saw_iend {
            break;
        }
    }
    if !saw_ihdr || !saw_iend || cursor != bytes.len() {
        return bytes;
    }
    out
}

fn strip_jpeg(bytes: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&[0xFF, 0xD8]);
    let mut cursor = 2;
    while cursor < bytes.len() {
        if bytes[cursor] != 0xFF {
            return bytes;
        }
        while cursor < bytes.len() && bytes[cursor] == 0xFF {
            cursor += 1;
        }
        if cursor >= bytes.len() {
            return bytes;
        }
        let marker = bytes[cursor];
        cursor += 1;
        if marker == 0xD9 {
            out.extend_from_slice(&[0xFF, 0xD9]);
            break;
        }
        if marker == 0x00 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            out.extend_from_slice(&[0xFF, marker]);
            continue;
        }
        if marker == 0xDA {
            out.extend_from_slice(&[0xFF, marker]);
            out.extend_from_slice(&bytes[cursor..]);
            return out;
        }
        if cursor + 2 > bytes.len() {
            return bytes;
        }
        let seg_len = u16::from_be_bytes([bytes[cursor], bytes[cursor + 1]]) as usize;
        if seg_len < 2 || cursor + seg_len > bytes.len() {
            return bytes;
        }
        let strip = matches!(marker, 0xE1 | 0xEC | 0xED | 0xFE);
        if !strip {
            out.extend_from_slice(&[0xFF, marker]);
            out.extend_from_slice(&bytes[cursor..cursor + seg_len]);
        }
        cursor += seg_len;
    }
    out
}

fn strip_webp(bytes: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&bytes[0..12]);
    let mut cursor = 12;
    while cursor + 8 <= bytes.len() {
        let kind = &bytes[cursor..cursor + 4];
        let size = u32::from_le_bytes(bytes[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
        let padded = size.saturating_add(size & 1);
        let Some(end) = cursor.checked_add(8).and_then(|n| n.checked_add(padded)) else {
            return bytes;
        };
        if end > bytes.len() {
            return bytes;
        }
        let drop_chunk = matches!(kind, b"EXIF" | b"XMP ");
        if !drop_chunk {
            let start = out.len();
            out.extend_from_slice(&bytes[cursor..end]);
            if kind == b"VP8X" && size >= 1 {
                // Clear EXIF (bit 3) and XMP (bit 2) flags so decoders do not expect removed chunks.
                out[start + 8] &= !(0x08 | 0x04);
            }
        }
        cursor = end;
    }
    if cursor != bytes.len() {
        return bytes;
    }
    let riff_size = (out.len().saturating_sub(8)) as u32;
    out[4..8].copy_from_slice(&riff_size.to_le_bytes());
    out
}

fn compress_to_limit(name: &str, bytes: &[u8], limit: u64) -> Result<(String, Vec<u8>), String> {
    let img = image::load_from_memory(bytes)
        .map_err(|_| format!("Yap Energy could not decode {name} for compression."))?;
    let alpha = image_has_alpha(&img);
    let max_side = img.width().max(img.height());

    let mut caps = Vec::with_capacity(RESIZE_CAPS.len() + 1);
    caps.push(max_side);
    for cap in RESIZE_CAPS {
        if cap < max_side {
            caps.push(cap);
        }
    }

    for cap in caps {
        let scaled = if cap < max_side {
            resize_max_side(&img, cap)
        } else {
            img.clone()
        };
        if alpha {
            if let Some(png) = encode_png(&scaled)
                && png.len() as u64 <= limit
            {
                return Ok((replace_extension(name, "png"), png));
            }
        } else {
            let rgb = scaled.to_rgb8();
            for quality in JPEG_QUALITIES {
                if let Some(jpg) = encode_jpeg(&rgb, quality)
                    && jpg.len() as u64 <= limit
                {
                    return Ok((replace_extension(name, "jpg"), jpg));
                }
            }
        }
    }

    // Last resort for oversized transparent PNGs: flatten onto RGB JPEG at smallest cap.
    if alpha {
        let tiny = resize_max_side(&img, *RESIZE_CAPS.last().unwrap_or(&600)).to_rgb8();
        for quality in JPEG_QUALITIES {
            if let Some(jpg) = encode_jpeg(&tiny, quality)
                && jpg.len() as u64 <= limit
            {
                return Ok((replace_extension(name, "jpg"), jpg));
            }
        }
    }

    Err(format!(
        "Could not compress {name} under {}.",
        file_size(limit)
    ))
}

fn image_has_alpha(img: &DynamicImage) -> bool {
    img.color().has_alpha() && img.to_rgba8().pixels().any(|pixel| pixel[3] < 255)
}

fn resize_max_side(img: &DynamicImage, cap: u32) -> DynamicImage {
    let (w, h) = (img.width(), img.height());
    let max_side = w.max(h).max(1);
    if max_side <= cap {
        return img.clone();
    }
    let new_w = ((u64::from(w) * u64::from(cap)) / u64::from(max_side)).max(1) as u32;
    let new_h = ((u64::from(h) * u64::from(cap)) / u64::from(max_side)).max(1) as u32;
    DynamicImage::ImageRgba8(imageops::resize(
        &img.to_rgba8(),
        new_w,
        new_h,
        imageops::FilterType::Lanczos3,
    ))
}

fn encode_jpeg(rgb: &image::RgbImage, quality: u8) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality)
        .encode_image(rgb)
        .ok()?;
    Some(out)
}

fn encode_png(img: &DynamicImage) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let rgba = img.to_rgba8();
    PngEncoder::new_with_quality(
        Cursor::new(&mut out),
        CompressionType::Best,
        FilterType::Adaptive,
    )
    .write_image(
        rgba.as_raw(),
        rgba.width(),
        rgba.height(),
        image::ExtendedColorType::Rgba8,
    )
    .ok()?;
    Some(out)
}

fn replace_extension(name: &str, new_ext: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => format!("{stem}.{new_ext}"),
        _ => format!("{name}.{new_ext}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_png_chunk(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut chunk = Vec::with_capacity(12 + payload.len());
        chunk.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        chunk.extend_from_slice(kind);
        chunk.extend_from_slice(payload);
        chunk.extend_from_slice(&[0x11, 0x22, 0x33, 0x44]);
        chunk
    }

    #[test]
    fn strips_png_exif_and_text_chunks_losslessly() {
        let mut png = Vec::new();
        png.extend_from_slice(&PNG_SIGNATURE);
        png.extend_from_slice(&make_png_chunk(b"IHDR", &[0; 13]));
        png.extend_from_slice(&make_png_chunk(b"eXIf", b"Exif\0\0secret-camera"));
        png.extend_from_slice(&make_png_chunk(b"tEXt", b"Author\0alice"));
        png.extend_from_slice(&make_png_chunk(b"IDAT", &[1, 2, 3, 4]));
        png.extend_from_slice(&make_png_chunk(b"IEND", &[]));

        let cleaned = strip_metadata("png", png);
        assert!(!cleaned.windows(4).any(|w| w == b"eXIf"));
        assert!(!cleaned.windows(4).any(|w| w == b"tEXt"));
        assert!(cleaned.windows(4).any(|w| w == b"IHDR"));
        assert!(cleaned.windows(4).any(|w| w == b"IDAT"));
        assert!(cleaned.windows(4).any(|w| w == b"IEND"));
    }

    #[test]
    fn strips_jpeg_app1_exif_and_comments() {
        let mut jpeg = vec![0xFF, 0xD8];
        // APP0 JFIF (kept)
        jpeg.extend_from_slice(&[0xFF, 0xE0, 0x00, 0x04, 0x01, 0x02]);
        // APP1 EXIF (stripped)
        jpeg.extend_from_slice(&[0xFF, 0xE1, 0x00, 0x06, b'E', b'x', b'i', b'f']);
        // COM comment (stripped)
        jpeg.extend_from_slice(&[0xFF, 0xFE, 0x00, 0x05, b'h', b'i', b'!']);
        // SOS + entropy + EOI (kept)
        jpeg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x03, 0x99, 0xAA, 0xFF, 0xD9]);

        let cleaned = strip_metadata("jpg", jpeg);
        assert!(!cleaned.windows(4).any(|w| w == b"Exif"));
        assert!(!cleaned.windows(3).any(|w| w == b"hi!"));
        assert!(cleaned.windows(2).any(|w| w == [0xFF, 0xE0]));
        assert!(cleaned.ends_with(&[0xFF, 0xD9]));
    }

    #[test]
    fn strips_webp_exif_and_clears_vp8x_flags() {
        let mut webp = Vec::new();
        webp.extend_from_slice(b"RIFF");
        webp.extend_from_slice(&0u32.to_le_bytes());
        webp.extend_from_slice(b"WEBP");
        // VP8X with EXIF (0x08) and XMP (0x04) bits set
        webp.extend_from_slice(b"VP8X");
        webp.extend_from_slice(&10u32.to_le_bytes());
        webp.extend_from_slice(&[0x0C, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        // VP8 payload
        webp.extend_from_slice(b"VP8 ");
        webp.extend_from_slice(&2u32.to_le_bytes());
        webp.extend_from_slice(&[1, 2]);
        // EXIF chunk (5 bytes -> padded to 6)
        webp.extend_from_slice(b"EXIF");
        webp.extend_from_slice(&5u32.to_le_bytes());
        webp.extend_from_slice(b"12345\0");
        let riff_len = (webp.len() - 8) as u32;
        webp[4..8].copy_from_slice(&riff_len.to_le_bytes());

        let cleaned = strip_metadata("webp", webp);
        assert!(!cleaned.windows(4).any(|w| w == b"EXIF"));
        assert!(cleaned.windows(4).any(|w| w == b"VP8 "));
        // VP8X feature byte should now have bits 0x0C cleared
        assert_eq!(cleaned[20] & 0x0C, 0);
        let actual_riff_len = u32::from_le_bytes(cleaned[4..8].try_into().unwrap()) as usize;
        assert_eq!(actual_riff_len, cleaned.len() - 8);
    }

    #[test]
    fn compresses_oversized_png_to_fit_limit() {
        let img = image::RgbaImage::from_fn(900, 900, |x, y| {
            image::Rgba([
                ((x * 13 + y * 7) % 256) as u8,
                ((x * 5 + y * 19) % 256) as u8,
                ((x * 23 + y * 3) % 256) as u8,
                255,
            ])
        });
        let mut png = Vec::new();
        DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("huge.png");
        std::fs::write(&path, &png).unwrap();
        let target_limit = (png.len() / 4).max(10_000) as u64;

        let prepared = prepare_upload_blocking(&OutgoingFile {
            path,
            name: "huge.png".into(),
            spoiler: false,
            strip_metadata: true,
            compress_to: Some(target_limit),
        })
        .unwrap();
        assert!(
            prepared.1.len() as u64 <= target_limit,
            "compressed {} > {target_limit}",
            prepared.1.len()
        );
        assert!(prepared.0.ends_with(".jpg"));
    }
}
