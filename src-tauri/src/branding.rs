// Custom branding: user-uploadable logos shown INSIDE the app.
//
// SCOPE BOUNDARY: runtime uploads only change the logos shown inside the
// app. They CANNOT change the macOS Dock/Finder app icon or the built
// .icns/.ico — those are baked at build time. The bundled Kartel AI
// defaults in public/logos/ are never overwritten. Custom logos are user
// data stored under the app data dir (next to accounts.json); they are
// NOT synced and must never be added to any sync bundle.
//
// Store layout (under the app data dir):
//   custom-logos/icon.<ext>     — uploaded app icon (png, jpg/jpeg, svg)
//   custom-logos/primary.<ext>  — uploaded primary/wordmark logo
//   custom-logos/branding.json  — { "icon": "<filename>" | null,
//                                   "primary": "<filename>" | null }

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Maximum decoded upload size (2 MB).
pub const MAX_LOGO_BYTES: usize = 2 * 1024 * 1024;

const BRANDING_DIR: &str = "custom-logos";
const BRANDING_FILE: &str = "branding.json";
const KNOWN_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "svg"];

/// Which logo slot an upload targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrandingSlot {
  Icon,
  Primary,
}

impl BrandingSlot {
  fn file_stem(self) -> &'static str {
    match self {
      BrandingSlot::Icon => "icon",
      BrandingSlot::Primary => "primary",
    }
  }

  /// The icon must be square-ish; the primary logo may be any shape.
  fn require_square(self) -> bool {
    matches!(self, BrandingSlot::Icon)
  }
}

/// Image format, derived from the upload filename extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoFormat {
  Png,
  Jpeg,
  Svg,
}

impl LogoFormat {
  /// Canonical extension used for the stored file. The uploaded
  /// extension is preserved (`jpeg` stays `jpeg`, `jpg` stays `jpg`).
  fn stored_extension(self, uploaded_ext: &str) -> String {
    match self {
      LogoFormat::Png => "png".to_string(),
      LogoFormat::Jpeg => uploaded_ext.to_string(),
      LogoFormat::Svg => "svg".to_string(),
    }
  }
}

/// What `branding.json` stores: the custom filenames per slot, if any.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BrandingRecord {
  #[serde(default)]
  pub icon: Option<String>,
  #[serde(default)]
  pub primary: Option<String>,
}

/// One slot of the `branding_get` / upload / reset return shape.
#[derive(Debug, Clone, Serialize)]
pub struct BrandingSlotState {
  pub custom: bool,
  pub path: Option<String>,
}

/// Return shape of `branding_get`, `branding_upload_*` and
/// `branding_reset`: `{ "icon": { "custom": bool, "path": string | null },
/// "primary": { "custom": bool, "path": string | null } }`. `path` is the
/// absolute filesystem path of the custom file when one is set, else null.
/// The frontend converts it with `convertFileSrc` from
/// `@tauri-apps/api/core`.
#[derive(Debug, Clone, Serialize)]
pub struct BrandingState {
  pub icon: BrandingSlotState,
  pub primary: BrandingSlotState,
}

pub fn branding_dir(app_data_dir: &Path) -> PathBuf {
  app_data_dir.join(BRANDING_DIR)
}

fn branding_file_path(app_data_dir: &Path) -> PathBuf {
  branding_dir(app_data_dir).join(BRANDING_FILE)
}

/// Read `branding.json`. A missing or corrupt file means "no custom
/// logos" — never an error, never a crash.
fn load_record(app_data_dir: &Path) -> BrandingRecord {
  let raw = match fs::read_to_string(branding_file_path(app_data_dir)) {
    Ok(raw) => raw,
    Err(_) => return BrandingRecord::default(),
  };
  serde_json::from_str::<BrandingRecord>(&raw).unwrap_or_default()
}

/// A stored filename is only trusted when it is a plain file name inside
/// the branding dir (no separators, no `..`, known extension). Anything
/// else (e.g. a hand-edited branding.json) is treated as "not set".
fn trusted_filename(record_name: Option<&str>) -> Option<String> {
  let name = record_name?;
  if name.is_empty()
    || name.contains('/')
    || name.contains('\\')
    || name.contains("..")
    || Path::new(name).parent().is_some_and(|p| !p.as_os_str().is_empty())
  {
    return None;
  }
  let ext = Path::new(name)
    .extension()
    .and_then(|e| e.to_str())
    .map(str::to_lowercase)?;
  if !KNOWN_EXTENSIONS.contains(&ext.as_str()) {
    return None;
  }
  Some(name.to_string())
}

fn slot_state(app_data_dir: &Path, filename: Option<&str>) -> BrandingSlotState {
  match trusted_filename(filename) {
    Some(name) => {
      let path = branding_dir(app_data_dir).join(&name);
      if path.is_file() {
        BrandingSlotState {
          custom: true,
          path: Some(path.to_string_lossy().into_owned()),
        }
      } else {
        // branding.json points at a file that is gone: report the default.
        BrandingSlotState {
          custom: false,
          path: None,
        }
      }
    }
    None => BrandingSlotState {
      custom: false,
      path: None,
    },
  }
}

pub fn get_branding(app_data_dir: &Path) -> BrandingState {
  let record = load_record(app_data_dir);
  BrandingState {
    icon: slot_state(app_data_dir, record.icon.as_deref()),
    primary: slot_state(app_data_dir, record.primary.as_deref()),
  }
}

/// Validate the upload filename extension. Returns the format plus the
/// preserved (lowercased) extension for the stored file name.
pub fn validate_extension(filename: &str) -> Result<(LogoFormat, String), String> {
  let ext = Path::new(filename.trim())
    .extension()
    .and_then(|e| e.to_str())
    .map(str::to_lowercase)
    .unwrap_or_default();
  match ext.as_str() {
    "png" => Ok((LogoFormat::Png, ext)),
    "jpg" | "jpeg" => Ok((LogoFormat::Jpeg, ext)),
    "svg" => Ok((LogoFormat::Svg, ext)),
    _ => Err(
      "Unsupported image format: only PNG, JPEG and SVG files are allowed".to_string(),
    ),
  }
}

/// Parse raster/vector dimensions when they can be determined, else None.
/// The caller accepts the image when dimensions cannot be determined.
pub fn image_dimensions(format: LogoFormat, bytes: &[u8]) -> Option<(f64, f64)> {
  match format {
    LogoFormat::Png => png_dimensions(bytes),
    LogoFormat::Jpeg => jpeg_dimensions(bytes),
    LogoFormat::Svg => svg_dimensions(bytes),
  }
}

/// PNG: width/height are big-endian u32 at bytes 16..24 (IHDR chunk).
fn png_dimensions(bytes: &[u8]) -> Option<(f64, f64)> {
  if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
    return None;
  }
  let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
  let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
  if width == 0 || height == 0 {
    return None;
  }
  Some((f64::from(width), f64::from(height)))
}

/// JPEG: scan segment markers for a Start-Of-Frame marker (SOF0/1/2 and
/// the other non-differential SOF markers). The frame header holds
/// height (u16 BE) then width (u16 BE) after the precision byte.
fn jpeg_dimensions(bytes: &[u8]) -> Option<(f64, f64)> {
  if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
    return None;
  }
  let mut offset = 2usize;
  while offset + 3 < bytes.len() {
    if bytes[offset] != 0xFF {
      return None;
    }
    // Skip padding 0xFF bytes.
    let mut marker = bytes[offset + 1];
    let mut marker_pos = offset + 1;
    while marker == 0xFF && marker_pos + 1 < bytes.len() {
      marker_pos += 1;
      marker = bytes[marker_pos];
    }
    offset = marker_pos;
    // Standalone markers have no length field: SOI, EOI, RSTn, TEM.
    if marker == 0xD8 || marker == 0xD9 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
      offset += 1;
      continue;
    }
    // Start of scan: entropy data follows, no more markers to scan.
    if marker == 0xDA {
      return None;
    }
    if offset + 3 > bytes.len() {
      return None;
    }
    // Length field includes its own 2 bytes; the segment spans from
    // the 0xFF byte (offset - 1) to offset + 1 + segment_len.
    let segment_len = u16::from_be_bytes([bytes[offset + 1], bytes[offset + 2]]) as usize;
    if segment_len < 2 || offset + 1 + segment_len > bytes.len() {
      return None;
    }
    // SOF markers (excluding DHT 0xC4, JPG 0xC8, DAC 0xCC).
    let is_sof = matches!(
      marker,
      0xC0 | 0xC1 | 0xC2 | 0xC3 | 0xC5 | 0xC6 | 0xC7 | 0xC9 | 0xCA | 0xCB | 0xCD | 0xCE | 0xCF
    );
    if is_sof {
      // Frame header: precision (1 byte), height (u16), width (u16).
      if segment_len < 7 {
        return None;
      }
      let height = u16::from_be_bytes([bytes[offset + 4], bytes[offset + 5]]);
      let width = u16::from_be_bytes([bytes[offset + 6], bytes[offset + 7]]);
      if width == 0 || height == 0 {
        return None;
      }
      return Some((f64::from(width), f64::from(height)));
    }
    offset += 1 + segment_len;
  }
  None
}

/// SVG: width/height attributes of the opening `<svg>` tag when present,
/// else the width/height of its `viewBox`. Relative (`%`) or unparsable
/// values yield None (accept the image).
fn svg_dimensions(bytes: &[u8]) -> Option<(f64, f64)> {
  let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).to_lowercase();
  let svg_start = head.find("<svg")?;
  let tag_end = head[svg_start..].find('>')? + svg_start;
  let tag = &head[svg_start..tag_end];

  fn attr_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut search_from = 0usize;
    while let Some(pos) = tag[search_from..].find(name) {
      let start = search_from + pos;
      // The attribute name must start at a boundary (space or start of
      // tag) so `data-width=` does not match `width=`.
      let boundary_ok = start == 0
        || matches!(tag.as_bytes()[start - 1], b' ' | b'\t' | b'\n' | b'\r');
      let after = &tag[start + name.len()..];
      let after = after.trim_start();
      if boundary_ok && after.starts_with('=') {
        let value = after[1..].trim_start();
        let quote = value.chars().next()?;
        if quote != '"' && quote != '\'' {
          return None;
        }
        let rest = &value[1..];
        return rest.find(quote).map(|end| &rest[..end]);
      }
      search_from = start + name.len();
    }
    None
  }

  /// Parse a leading number; trailing units (px, pt, ...) are ignored.
  /// A `%` value is relative and cannot be compared, so it yields None.
  fn parse_length(raw: &str) -> Option<f64> {
    let raw = raw.trim();
    if raw.is_empty() || raw.contains('%') {
      return None;
    }
    let mut end = 0usize;
    for (i, c) in raw.char_indices() {
      if c.is_ascii_digit() || c == '.' {
        end = i + c.len_utf8();
      } else {
        break;
      }
    }
    if end == 0 {
      return None;
    }
    raw[..end].parse::<f64>().ok().filter(|v| *v > 0.0)
  }

  if let (Some(w), Some(h)) = (
    attr_value(tag, "width").and_then(parse_length),
    attr_value(tag, "height").and_then(parse_length),
  ) {
    return Some((w, h));
  }
  if let Some(view_box) = attr_value(tag, "viewbox") {
    let parts: Vec<&str> = view_box
      .split(|c: char| c.is_whitespace() || c == ',')
      .filter(|p| !p.is_empty())
      .collect();
    if parts.len() == 4 {
      if let (Ok(w), Ok(h)) = (parts[2].parse::<f64>(), parts[3].parse::<f64>()) {
        if w > 0.0 && h > 0.0 {
          return Some((w, h));
        }
      }
    }
  }
  None
}

/// Square-ish check for the icon slot: reject when width and height
/// differ by more than 10% of the larger side. Images whose dimensions
/// cannot be determined are accepted.
pub fn check_square(format: LogoFormat, bytes: &[u8]) -> Result<(), String> {
  if let Some((width, height)) = image_dimensions(format, bytes) {
    let larger = width.max(height);
    if larger > 0.0 && (width - height).abs() / larger > 0.10 {
      return Err(
        "Icon image must be square: width and height differ by more than 10%".to_string(),
      );
    }
  }
  Ok(())
}

/// Event-handler attributes that must never appear in an uploaded SVG.
/// Checked against the content with whitespace removed, so `onload =`
/// is caught as well as `onload=`.
const SVG_FORBIDDEN_HANDLERS: [&str; 57] = [
  "onabort", "onactivate", "onafterprint", "onbeforeprint", "onbeforeunload", "onbegin",
  "onblur", "onclick", "onclose", "oncontextmenu", "ondblclick", "ondrag", "ondragend",
  "ondragenter", "ondragleave", "ondragover", "ondragstart", "ondrop", "onend", "onerror",
  "onfocus", "onfocusin", "onfocusout", "onhashchange", "oninput", "oninvalid", "onkeydown",
  "onkeypress", "onkeyup", "onload", "onloadeddata", "onloadedmetadata", "onloadstart",
  "onmessage", "onmousedown", "onmouseenter", "onmouseleave", "onmousemove", "onmouseout",
  "onmouseover", "onmouseup", "onmousewheel", "onoffline", "ononline", "onpagehide",
  "onpageshow", "onpause", "onplay", "onplaying", "onpopstate", "onprogress", "onratechange",
  "onrepeat", "onreset", "onresize", "onscroll", "onseeked",
];

/// Validate decoded image bytes for the given format. Pure logic, covered
/// by the unit tests below.
pub fn validate_image_bytes(
  format: LogoFormat,
  bytes: &[u8],
  require_square: bool,
) -> Result<(), String> {
  if bytes.len() > MAX_LOGO_BYTES {
    return Err("Image is too large: maximum size is 2 MB".to_string());
  }
  match format {
    LogoFormat::Png => {
      if bytes.len() < 4 || bytes[..4] != [0x89, 0x50, 0x4E, 0x47] {
        return Err("File content does not match its PNG extension".to_string());
      }
    }
    LogoFormat::Jpeg => {
      if bytes.len() < 3 || bytes[..3] != [0xFF, 0xD8, 0xFF] {
        return Err("File content does not match its JPEG extension".to_string());
      }
    }
    LogoFormat::Svg => {
      let text = std::str::from_utf8(bytes)
        .map_err(|_| "SVG file must be valid UTF-8 text".to_string())?;
      let lower = text.to_lowercase();
      // The `<svg` root must appear near the start: allow a leading
      // byte-order mark, whitespace, one XML declaration, one DOCTYPE
      // and any leading XML comments before it.
      let mut head = lower.trim_start_matches(['\u{feff}', ' ', '\t', '\n', '\r']);
      if let Some(rest) = head.strip_prefix("<?xml") {
        if let Some(end) = rest.find("?>") {
          head = rest[end + 2..].trim_start_matches([' ', '\t', '\n', '\r']);
        }
      }
      if let Some(rest) = head.strip_prefix("<!doctype") {
        if let Some(end) = rest.find('>') {
          head = rest[end + 1..].trim_start_matches([' ', '\t', '\n', '\r']);
        }
      }
      while let Some(rest) = head.strip_prefix("<!--") {
        match rest.find("-->") {
          Some(end) => {
            head = rest[end + 3..].trim_start_matches([' ', '\t', '\n', '\r']);
          }
          None => break,
        }
      }
      if !head.starts_with("<svg") {
        return Err("SVG file must contain an <svg> root element".to_string());
      }
      if lower.contains("<script") {
        return Err("SVG file must not contain <script> elements".to_string());
      }
      if lower.contains("javascript:") {
        return Err("SVG file must not contain javascript: URLs".to_string());
      }
      let squashed: String = lower.chars().filter(|c| !c.is_whitespace()).collect();
      for handler in SVG_FORBIDDEN_HANDLERS {
        if squashed.contains(&format!("{handler}=")) {
          return Err(format!(
            "SVG file must not contain event-handler attributes (found {handler})"
          ));
        }
      }
    }
  }
  if require_square {
    check_square(format, bytes)?;
  }
  Ok(())
}

/// Decode the `data_base64` argument. A `data:image/...;base64,` prefix
/// is stripped when present, and stray whitespace is ignored.
pub fn decode_upload_data(data_base64: &str) -> Result<Vec<u8>, String> {
  let mut input = data_base64.trim();
  if input.len() >= 5 && input[..5].eq_ignore_ascii_case("data:") {
    match input.find(',') {
      Some(comma) => input = &input[comma + 1..],
      None => return Err("Invalid base64 image data".to_string()),
    }
  }
  let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
  base64::engine::general_purpose::STANDARD
    .decode(cleaned)
    .map_err(|_| "Invalid base64 image data".to_string())
}

/// Atomic write (temp file + rename in the same directory), following
/// the pattern storage.rs uses for accounts.json.
fn write_file_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {e}"))?;
  }
  let tmp_name = format!(
    ".{}.tmp.{}",
    path
      .file_name()
      .map(|n| n.to_string_lossy().into_owned())
      .unwrap_or_else(|| "file".to_string()),
    Uuid::new_v4().simple()
  );
  let tmp_path = path.with_file_name(tmp_name);
  {
    let mut file =
      File::create(&tmp_path).map_err(|e| format!("Failed to create temporary file: {e}"))?;
    file
      .write_all(bytes)
      .map_err(|e| format!("Failed to write temporary file: {e}"))?;
    file
      .sync_all()
      .map_err(|e| format!("Failed to sync temporary file: {e}"))?;
  }
  fs::rename(&tmp_path, path).map_err(|e| {
    let _ = fs::remove_file(&tmp_path);
    format!("Failed to save file: {e}")
  })
}

fn save_record_atomic(app_data_dir: &Path, record: &BrandingRecord) -> Result<(), String> {
  let bytes = serde_json::to_vec_pretty(record)
    .map_err(|e| format!("Failed to serialize branding settings: {e}"))?;
  write_file_atomic(&branding_file_path(app_data_dir), &bytes)
}

/// Remove stale files for a slot (e.g. a previous `icon.png` after an
/// `icon.jpeg` upload). Only known logo extensions are ever removed.
fn remove_stale_slot_files(app_data_dir: &Path, slot: BrandingSlot, keep: &str) {
  let dir = branding_dir(app_data_dir);
  for ext in KNOWN_EXTENSIONS {
    let name = format!("{}.{}", slot.file_stem(), ext);
    if name != keep {
      let _ = fs::remove_file(dir.join(name));
    }
  }
}

/// Validate and store an uploaded logo for one slot, then return the
/// current branding state.
pub fn upload_branding(
  app_data_dir: &Path,
  slot: BrandingSlot,
  filename: &str,
  data_base64: &str,
) -> Result<BrandingState, String> {
  let (format, ext) = validate_extension(filename)?;
  let bytes = decode_upload_data(data_base64)?;
  validate_image_bytes(format, &bytes, slot.require_square())?;

  let stored_name = format!("{}.{}", slot.file_stem(), format.stored_extension(&ext));
  let dir = branding_dir(app_data_dir);
  fs::create_dir_all(&dir).map_err(|e| format!("Failed to create branding directory: {e}"))?;
  write_file_atomic(&dir.join(&stored_name), &bytes)?;
  remove_stale_slot_files(app_data_dir, slot, &stored_name);

  let mut record = load_record(app_data_dir);
  match slot {
    BrandingSlot::Icon => record.icon = Some(stored_name),
    BrandingSlot::Primary => record.primary = Some(stored_name),
  }
  save_record_atomic(app_data_dir, &record)?;
  Ok(get_branding(app_data_dir))
}

/// Delete the custom files and branding.json; return the default state.
pub fn reset_branding(app_data_dir: &Path) -> Result<BrandingState, String> {
  let dir = branding_dir(app_data_dir);
  let record = load_record(app_data_dir);
  for name in [record.icon, record.primary] {
    if let Some(name) = trusted_filename(name.as_deref()) {
      if let Err(err) = fs::remove_file(dir.join(&name)) {
        if err.kind() != std::io::ErrorKind::NotFound {
          return Err(format!("Failed to delete custom logo: {err}"));
        }
      }
    }
  }
  // Also drop any stale slot files a previous upload may have left.
  for slot in [BrandingSlot::Icon, BrandingSlot::Primary] {
    remove_stale_slot_files(app_data_dir, slot, "");
  }
  if let Err(err) = fs::remove_file(branding_file_path(app_data_dir)) {
    if err.kind() != std::io::ErrorKind::NotFound {
      return Err(format!("Failed to delete branding settings: {err}"));
    }
  }
  Ok(get_branding(app_data_dir))
}

#[cfg(test)]
mod tests {
  use super::*;
  use base64::Engine as _;
  use std::fs;

  fn temp_dir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("maam-branding-{tag}-{}", Uuid::new_v4().simple()));
    fs::create_dir_all(&p).expect("create temp dir");
    p
  }

  /// Minimal PNG: 8-byte signature, IHDR with the given dimensions.
  fn png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut b = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    b.extend_from_slice(&13u32.to_be_bytes());
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&width.to_be_bytes());
    b.extend_from_slice(&height.to_be_bytes());
    b.extend_from_slice(&[8, 2, 0, 0, 0]); // bit depth, colour type, etc.
    b.extend_from_slice(&[0, 0, 0, 0]); // CRC placeholder
    b
  }

  /// Minimal JPEG: SOI, APP0, SOF0 with the given dimensions, EOI.
  fn jpeg_bytes(width: u16, height: u16) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0];
    b.extend_from_slice(&16u16.to_be_bytes());
    b.extend_from_slice(b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0\0");
    b.extend_from_slice(&[0xFF, 0xC0]);
    b.extend_from_slice(&17u16.to_be_bytes());
    b.push(8); // precision
    b.extend_from_slice(&height.to_be_bytes());
    b.extend_from_slice(&width.to_be_bytes());
    b.push(3); // components
    b.extend_from_slice(&[1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    b.extend_from_slice(&[0xFF, 0xD9]);
    b
  }

  #[test]
  fn extension_accepts_png_jpg_jpeg_svg_case_insensitively() {
    assert_eq!(
      validate_extension("logo.PNG").unwrap(),
      (LogoFormat::Png, "png".to_string())
    );
    assert_eq!(
      validate_extension("photo.Jpeg").unwrap(),
      (LogoFormat::Jpeg, "jpeg".to_string())
    );
    assert_eq!(
      validate_extension("mark.svg").unwrap(),
      (LogoFormat::Svg, "svg".to_string())
    );
    assert_eq!(
      validate_extension("a.b/c.png").unwrap(),
      (LogoFormat::Png, "png".to_string())
    );
  }

  #[test]
  fn extension_rejects_other_formats_and_missing_extension() {
    for name in ["logo.gif", "logo.webp", "logo.bmp", "logo", "logo.", ".png", ""] {
      assert!(
        validate_extension(name).is_err(),
        "{name} should be rejected"
      );
    }
  }

  #[test]
  fn size_limit_rejects_over_2mb_and_accepts_exactly_2mb() {
    let mut too_big = png_bytes(10, 10);
    too_big.resize(MAX_LOGO_BYTES + 1, 0);
    assert_eq!(
      validate_image_bytes(LogoFormat::Png, &too_big, false).unwrap_err(),
      "Image is too large: maximum size is 2 MB"
    );
    let mut exact = png_bytes(10, 10);
    exact.resize(MAX_LOGO_BYTES, 0);
    assert!(validate_image_bytes(LogoFormat::Png, &exact, false).is_ok());
  }

  #[test]
  fn magic_bytes_must_match_extension() {
    assert!(validate_image_bytes(LogoFormat::Png, &png_bytes(4, 4), false).is_ok());
    assert!(validate_image_bytes(LogoFormat::Jpeg, &jpeg_bytes(4, 4), false).is_ok());
    // JPEG bytes presented as PNG, and vice versa.
    assert!(validate_image_bytes(LogoFormat::Png, &jpeg_bytes(4, 4), false).is_err());
    assert!(validate_image_bytes(LogoFormat::Jpeg, &png_bytes(4, 4), false).is_err());
    // Random / truncated bytes.
    assert!(validate_image_bytes(LogoFormat::Png, b"not an image", false).is_err());
    assert!(validate_image_bytes(LogoFormat::Jpeg, &[], false).is_err());
  }

  #[test]
  fn square_check_uses_png_dimensions() {
    assert!(validate_image_bytes(LogoFormat::Png, &png_bytes(100, 100), true).is_ok());
    // Exactly 10% difference is accepted ("more than 10%" rejects).
    assert!(validate_image_bytes(LogoFormat::Png, &png_bytes(100, 90), true).is_ok());
    assert!(validate_image_bytes(LogoFormat::Png, &png_bytes(90, 100), true).is_ok());
    // More than 10% difference is rejected.
    assert!(validate_image_bytes(LogoFormat::Png, &png_bytes(100, 89), true).is_err());
    assert!(validate_image_bytes(LogoFormat::Png, &png_bytes(200, 100), true).is_err());
    // The primary slot has no square requirement.
    assert!(validate_image_bytes(LogoFormat::Png, &png_bytes(200, 100), false).is_ok());
  }

  #[test]
  fn square_check_uses_jpeg_sof_dimensions() {
    assert!(validate_image_bytes(LogoFormat::Jpeg, &jpeg_bytes(64, 64), true).is_ok());
    assert!(validate_image_bytes(LogoFormat::Jpeg, &jpeg_bytes(64, 50), true).is_err());
    // A JPEG with no SOF marker cannot be measured, so it is accepted.
    assert!(
      validate_image_bytes(LogoFormat::Jpeg, &[0xFF, 0xD8, 0xFF, 0xD9], true).is_ok()
    );
  }

  #[test]
  fn square_check_uses_svg_width_height_or_viewbox() {
    let square = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"120\" height=\"120\"></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, square, true).is_ok());
    let wide = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"100\"></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, wide, true).is_err());
    let viewbox = b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 50 60\"></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, viewbox, true).is_err());
    let viewbox_square =
      b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 50 50\"></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, viewbox_square, true).is_ok());
    // No dimensions at all: accepted.
    let no_dims = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, no_dims, true).is_ok());
    // Relative (%) dimensions cannot be compared: accepted.
    let percent =
      b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100%\" height=\"50%\"></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, percent, true).is_ok());
  }

  #[test]
  fn svg_rejects_missing_root_script_and_event_handlers() {
    let no_root = b"<html><body>not svg</body></html>";
    assert!(validate_image_bytes(LogoFormat::Svg, no_root, false).is_err());
    let with_script =
      b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, with_script, false).is_err());
    let with_onload =
      b"<svg xmlns=\"http://www.w3.org/2000/svg\" onload=\"alert(1)\"></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, with_onload, false).is_err());
    let with_onclick_spaced =
      b"<svg xmlns=\"http://www.w3.org/2000/svg\"><circle onclick =\"evil()\"/></svg>";
    assert!(
      validate_image_bytes(LogoFormat::Svg, with_onclick_spaced, false).is_err()
    );
    let with_onerror =
      b"<svg xmlns=\"http://www.w3.org/2000/svg\"><image onerror=\"evil()\"/></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, with_onerror, false).is_err());
    let with_js_url =
      b"<svg xmlns=\"http://www.w3.org/2000/svg\"><a href=\"javascript:evil()\"/></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, with_js_url, false).is_err());
  }

  #[test]
  fn svg_accepts_xml_declaration_and_doctype_prefix() {
    let with_decl =
      b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, with_decl, false).is_ok());
    let with_doctype = b"<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x\">\n<svg></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, with_doctype, false).is_ok());
    let with_comment = b"<!-- exported by a design tool -->\n<svg></svg>";
    assert!(validate_image_bytes(LogoFormat::Svg, with_comment, false).is_ok());
    // Non-UTF-8 bytes are rejected.
    assert!(validate_image_bytes(LogoFormat::Svg, &[0xFF, 0xFE, 0x3C], false).is_err());
  }

  #[test]
  fn base64_decode_accepts_raw_and_data_url_forms() {
    let raw = base64::engine::general_purpose::STANDARD.encode(png_bytes(8, 8));
    assert_eq!(decode_upload_data(&raw).unwrap(), png_bytes(8, 8));
    let data_url = format!("data:image/png;base64,{raw}");
    assert_eq!(decode_upload_data(&data_url).unwrap(), png_bytes(8, 8));
    assert!(decode_upload_data("not!!!base64").is_err());
    assert!(decode_upload_data("data:image/png;base64").is_err());
  }

  #[test]
  fn get_upload_reset_round_trip() {
    let dir = temp_dir("round-trip");
    let empty = get_branding(&dir);
    assert!(!empty.icon.custom && empty.icon.path.is_none());
    assert!(!empty.primary.custom && empty.primary.path.is_none());

    let icon_b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes(100, 100));
    let after_icon = upload_branding(&dir, BrandingSlot::Icon, "my icon.PNG", &icon_b64)
      .expect("icon upload should succeed");
    assert!(after_icon.icon.custom);
    let icon_path = after_icon.icon.path.clone().expect("icon path set");
    assert!(icon_path.ends_with("custom-logos/icon.png"));
    assert!(Path::new(&icon_path).is_file());
    assert!(!after_icon.primary.custom);

    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"300\" height=\"80\"></svg>";
    let svg_b64 = base64::engine::general_purpose::STANDARD.encode(svg);
    let after_primary =
      upload_branding(&dir, BrandingSlot::Primary, "wordmark.svg", &svg_b64)
        .expect("primary upload should succeed");
    assert!(after_primary.primary.custom);
    assert!(after_primary.primary.path.unwrap().ends_with("custom-logos/primary.svg"));

    // Replacing the icon with a JPEG removes the old PNG file.
    let jpeg_b64 = base64::engine::general_purpose::STANDARD.encode(jpeg_bytes(50, 50));
    let replaced = upload_branding(&dir, BrandingSlot::Icon, "new.jpeg", &jpeg_b64)
      .expect("icon replace should succeed");
    assert!(replaced.icon.path.unwrap().ends_with("custom-logos/icon.jpeg"));
    assert!(!dir.join("custom-logos/icon.png").exists());

    // Invalid uploads leave the stored state untouched.
    let bad = upload_branding(&dir, BrandingSlot::Icon, "wide.png", &{
      base64::engine::general_purpose::STANDARD.encode(png_bytes(200, 100))
    });
    assert!(bad.is_err());
    assert!(get_branding(&dir).icon.custom);

    let reset = reset_branding(&dir).expect("reset should succeed");
    assert!(!reset.icon.custom && reset.icon.path.is_none());
    assert!(!reset.primary.custom && reset.primary.path.is_none());
    assert!(!dir.join("custom-logos").join("branding.json").exists());
    assert!(!dir.join("custom-logos/icon.jpeg").exists());
    assert!(!dir.join("custom-logos/primary.svg").exists());
    let _ = fs::remove_dir_all(&dir);
  }

  #[test]
  fn get_branding_tolerates_corrupt_or_hostile_record() {
    let dir = temp_dir("corrupt-record");
    let branding = branding_dir(&dir);
    fs::create_dir_all(&branding).expect("create branding dir");
    fs::write(branding.join("branding.json"), "{ not json").expect("write corrupt record");
    let state = get_branding(&dir);
    assert!(!state.icon.custom && state.primary.custom == false);

    // A record pointing outside the branding dir is ignored.
    let hostile = r#"{"icon": "../accounts.json", "primary": "/etc/passwd"}"#;
    fs::write(branding.join("branding.json"), hostile).expect("write hostile record");
    let state = get_branding(&dir);
    assert!(!state.icon.custom && !state.primary.custom);

    // A record naming a file that does not exist reports the default.
    let dangling = r#"{"icon": "icon.png", "primary": null}"#;
    fs::write(branding.join("branding.json"), dangling).expect("write dangling record");
    assert!(!get_branding(&dir).icon.custom);
    let _ = fs::remove_dir_all(&dir);
  }
}
