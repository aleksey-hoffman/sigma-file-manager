// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::cmp::Reverse;
use std::fs;
use std::fs::File;
use std::future::Future;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use image::codecs::gif::GifDecoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::metadata::Orientation;
use image::{imageops::FilterType, DynamicImage, ImageDecoder, ImageReader, Limits};
use once_cell::sync::Lazy;
use sha2::{Digest, Sha256};
use tokio::sync::Semaphore;

use crate::raw_image_preview::{decode_raw_image_preview, is_raw_image_path, JpegPreviews};
use crate::utils::{is_online_only_file, is_online_only_from_metadata};

const IMAGE_THUMBNAIL_CACHE_DIR: &str = "image-thumbnails";
const IMAGE_VIEW_CACHE_DIR: &str = "image-views";
const MAX_IMAGE_VIEW_CACHE_SIZE_BYTES: u64 = 512 * 1024 * 1024;
const THUMBNAIL_MAX_DIMENSION: u32 = 384;
const MAX_THUMBNAIL_CACHE_ITEM_COUNT: usize = 5000;
const MAX_THUMBNAIL_CACHE_SIZE_BYTES: u64 = 1024 * 1024 * 1024;
const THUMBNAIL_CACHE_ITEM_COUNT_AFTER_CLEANUP: usize = MAX_THUMBNAIL_CACHE_ITEM_COUNT / 5 * 4;
const THUMBNAIL_CACHE_SIZE_BYTES_AFTER_CLEANUP: u64 = MAX_THUMBNAIL_CACHE_SIZE_BYTES / 5 * 4;
const THUMBNAIL_USED_AGAIN_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const THUMBNAIL_CACHE_LIMIT_CHECK_INTERVAL: usize = 100;
const MAX_THUMBNAIL_SOURCE_FILE_SIZE_BYTES: u64 = 128 * 1024 * 1024;
const MAX_THUMBNAIL_SOURCE_DIMENSION: u32 = 32_768;
const MAX_THUMBNAIL_SOURCE_PIXELS: u64 = 50_000_000;
const MAX_THUMBNAIL_DECODE_ALLOCATION_BYTES: u64 = 192 * 1024 * 1024;
const MAX_ORIGINAL_IMAGE_THUMBNAIL_SOURCE_SIZE_BYTES: u64 = 512 * 1024;
const MAX_VIDEO_THUMBNAIL_CACHE_BYTES: usize = 2 * 1024 * 1024;
const IMAGE_THUMBNAIL_RESIZE_FILTER: FilterType = FilterType::Triangle;
const IMAGE_THUMBNAIL_PNG_COMPRESSION: CompressionType = CompressionType::Fast;
const IMAGE_THUMBNAIL_PNG_FILTER: PngFilterType = PngFilterType::Adaptive;
const RAW_IMAGE_VIEW_MAX_DIMENSION: u32 = 2560;
const RAW_IMAGE_VIEW_JPEG_QUALITY: u8 = 90;
const ONLINE_ONLY_SOURCE_ERROR: &str = "The file is not stored on this device";

static IMAGE_THUMBNAIL_CACHE_FILE_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));
static IMAGE_THUMBNAIL_CACHE_MAINTENANCE: Lazy<Mutex<ThumbnailCacheMaintenanceState>> =
    Lazy::new(|| Mutex::new(ThumbnailCacheMaintenanceState::default()));
static TEMPORARY_THUMBNAIL_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedVideoThumbnail {
    path: Option<String>,
    is_source_online_only: bool,
}

#[derive(Default)]
struct ThumbnailCacheMaintenanceState {
    checked_once: bool,
    generated_since_check: usize,
}

fn normalize_thumbnail_max_dimension(max_dimension: Option<u32>) -> u32 {
    match max_dimension {
        Some(dimension) if dimension > 0 => dimension.min(THUMBNAIL_MAX_DIMENSION),
        _ => THUMBNAIL_MAX_DIMENSION,
    }
}

fn hash_to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

fn thumbnail_cache_key(path: &str, modified_time: u64, size: u64, max_dimension: u32) -> String {
    let mut hasher = Sha256::new();
    hasher.update(path.as_bytes());
    hasher.update([0]);
    hasher.update(modified_time.to_le_bytes());
    hasher.update(size.to_le_bytes());
    hasher.update(max_dimension.to_le_bytes());
    hash_to_hex(&hasher.finalize())
}

fn video_thumbnail_cache_key(
    path: &str,
    modified_time: u64,
    size: u64,
    width: u32,
    height: u32,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"video");
    hasher.update([0]);
    hasher.update(path.as_bytes());
    hasher.update([0]);
    hasher.update(modified_time.to_le_bytes());
    hasher.update(size.to_le_bytes());
    hasher.update(width.to_le_bytes());
    hasher.update(height.to_le_bytes());
    hash_to_hex(&hasher.finalize())
}

fn thumbnail_cache_path(
    cache_dir: &Path,
    path: &str,
    modified_time: u64,
    size: u64,
    max_dimension: u32,
) -> PathBuf {
    cache_dir.join(format!(
        "{}.png",
        thumbnail_cache_key(path, modified_time, size, max_dimension)
    ))
}

fn raw_image_view_cache_path(
    cache_dir: &Path,
    path: &str,
    modified_time: u64,
    size: u64,
) -> PathBuf {
    cache_dir.join(format!(
        "{}.jpg",
        thumbnail_cache_key(path, modified_time, size, RAW_IMAGE_VIEW_MAX_DIMENSION)
    ))
}

fn tiff_image_view_cache_path(
    cache_dir: &Path,
    path: &str,
    modified_time: u64,
    size: u64,
) -> PathBuf {
    thumbnail_cache_path(
        cache_dir,
        path,
        modified_time,
        size,
        MAX_THUMBNAIL_SOURCE_DIMENSION,
    )
}

fn video_thumbnail_cache_path(
    cache_dir: &Path,
    path: &str,
    modified_time: u64,
    size: u64,
    width: u32,
    height: u32,
) -> PathBuf {
    cache_dir.join(format!(
        "{}.jpg",
        video_thumbnail_cache_key(path, modified_time, size, width, height)
    ))
}

fn app_data_subdirectory(app: &tauri::AppHandle, name: &str) -> Result<PathBuf, String> {
    Ok(crate::app_dirs::app_data_dir(app)
        .map_err(|error| format!("Failed to resolve app data directory: {error}"))?
        .join(name))
}

fn thumbnail_cache_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app_data_subdirectory(app, IMAGE_THUMBNAIL_CACHE_DIR)
}

fn path_is_same_or_descendant(path: &Path, parent: &Path) -> bool {
    path == parent || path.starts_with(parent)
}

/// Makes room for new thumbnails by removing the ones that were not used for the longest time.
fn enforce_thumbnail_cache_limits(cache_dir: &Path) -> Result<(), String> {
    let mut cached_files: Vec<_> = fs::read_dir(cache_dir)
        .map_err(|error| format!("Failed to read thumbnail cache directory: {error}"))?
        .flatten()
        .filter_map(|entry| {
            let metadata = entry
                .metadata()
                .ok()
                .filter(|metadata| metadata.is_file())?;
            let used_at = metadata.modified().unwrap_or(UNIX_EPOCH);
            Some((entry.path(), used_at, metadata.len()))
        })
        .collect();
    let total_size_bytes: u64 = cached_files.iter().map(|(_, _, size)| size).sum();

    if cached_files.len() < MAX_THUMBNAIL_CACHE_ITEM_COUNT
        && total_size_bytes <= MAX_THUMBNAIL_CACHE_SIZE_BYTES
    {
        return Ok(());
    }

    cached_files.sort_by_key(|(_, used_at, _)| Reverse(*used_at));
    let mut kept_size_bytes = 0;

    for (index, (cached_path, _, size_bytes)) in cached_files.iter().enumerate() {
        kept_size_bytes += size_bytes;

        if index >= THUMBNAIL_CACHE_ITEM_COUNT_AFTER_CLEANUP
            || kept_size_bytes > THUMBNAIL_CACHE_SIZE_BYTES_AFTER_CLEANUP
        {
            let _ = fs::remove_file(cached_path);
        }
    }

    Ok(())
}

fn should_enforce_thumbnail_cache_limits() -> Result<bool, String> {
    let mut state = IMAGE_THUMBNAIL_CACHE_MAINTENANCE
        .lock()
        .map_err(|error| format!("Failed to lock thumbnail cache maintenance: {error}"))?;

    if !state.checked_once {
        state.checked_once = true;
        state.generated_since_check = 0;
        return Ok(true);
    }

    if state.generated_since_check >= THUMBNAIL_CACHE_LIMIT_CHECK_INTERVAL {
        state.generated_since_check = 0;
        return Ok(true);
    }

    Ok(false)
}

fn record_generated_thumbnail() -> Result<(), String> {
    let mut state = IMAGE_THUMBNAIL_CACHE_MAINTENANCE
        .lock()
        .map_err(|error| format!("Failed to lock thumbnail cache maintenance: {error}"))?;

    state.generated_since_check += 1;

    Ok(())
}

fn temporary_thumbnail_path(thumbnail_path: &Path) -> PathBuf {
    let temporary_id = TEMPORARY_THUMBNAIL_COUNTER.fetch_add(1, Ordering::Relaxed);
    thumbnail_path.with_extension(format!("tmp-{temporary_id}"))
}

fn thumbnail_decode_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_THUMBNAIL_SOURCE_DIMENSION);
    limits.max_image_height = Some(MAX_THUMBNAIL_SOURCE_DIMENSION);
    limits.max_alloc = Some(MAX_THUMBNAIL_DECODE_ALLOCATION_BYTES);
    limits
}

fn validate_image_thumbnail_source(
    source_size: u64,
    width: u32,
    height: u32,
) -> Result<(), String> {
    if source_size > MAX_THUMBNAIL_SOURCE_FILE_SIZE_BYTES {
        return Err("Image is too large to thumbnail".to_string());
    }

    let pixel_count = u64::from(width).saturating_mul(u64::from(height));

    if width == 0 || height == 0 || pixel_count > MAX_THUMBNAIL_SOURCE_PIXELS {
        return Err("Image dimensions are too large to thumbnail".to_string());
    }

    Ok(())
}

fn is_browser_renderable_image_path(source_path: &Path) -> bool {
    let Some(extension) = source_path
        .extension()
        .and_then(|extension| extension.to_str())
    else {
        return false;
    };

    matches!(
        extension.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "ico"
    )
}

fn is_gif_path(source_path: &Path) -> bool {
    source_path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("gif"))
}

fn is_tiff_path(source_path: &Path) -> bool {
    source_path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("tif") || extension.eq_ignore_ascii_case("tiff")
        })
}

fn should_use_original_image_thumbnail(
    source_path: &Path,
    source_size: u64,
    width: u32,
    height: u32,
    max_dimension: u32,
) -> bool {
    if is_gif_path(source_path) {
        return false;
    }

    source_size <= MAX_ORIGINAL_IMAGE_THUMBNAIL_SOURCE_SIZE_BYTES
        && width <= max_dimension
        && height <= max_dimension
        && is_browser_renderable_image_path(source_path)
}

fn open_image_reader(source_path: &Path) -> Result<ImageReader<BufReader<File>>, String> {
    let mut reader = ImageReader::open(source_path)
        .map_err(|error| format!("Failed to open image thumbnail source: {error}"))?
        .with_guessed_format()
        .map_err(|error| format!("Failed to detect image thumbnail format: {error}"))?;
    reader.limits(thumbnail_decode_limits());

    Ok(reader)
}

fn image_dimensions(source_path: &Path) -> Result<(u32, u32), String> {
    open_image_reader(source_path)?
        .into_dimensions()
        .map_err(|error| format!("Failed to read image thumbnail dimensions: {error}"))
}

fn decode_gif_first_frame(source_path: &Path) -> Result<image::DynamicImage, String> {
    let file = File::open(source_path)
        .map_err(|error| format!("Failed to open GIF thumbnail source: {error}"))?;
    let mut decoder = GifDecoder::new(BufReader::new(file))
        .map_err(|error| format!("Failed to read GIF thumbnail source: {error}"))?;

    decoder
        .set_limits(thumbnail_decode_limits())
        .map_err(|error| format!("Failed to set GIF thumbnail limits: {error}"))?;

    let (screen_width, screen_height) = decoder.dimensions();

    if screen_width == 0 || screen_height == 0 {
        return Err("GIF dimensions are invalid".to_string());
    }

    let mut buffer = vec![0u8; decoder.total_bytes() as usize];

    decoder
        .read_image(&mut buffer)
        .map_err(|error| format!("Failed to decode GIF thumbnail frame: {error}"))?;

    let rgba_image = image::RgbaImage::from_raw(screen_width, screen_height, buffer)
        .ok_or_else(|| "GIF frame canvas size is invalid".to_string())?;

    Ok(image::DynamicImage::ImageRgba8(rgba_image))
}

fn decode_image_thumbnail_source(source_path: &Path) -> Result<image::DynamicImage, String> {
    if is_gif_path(source_path) {
        return decode_gif_first_frame(source_path);
    }

    open_image_reader(source_path)?
        .decode()
        .map_err(|error| format!("Failed to decode image thumbnail source: {error}"))
}

fn is_jpeg_path(source_path: &Path) -> bool {
    source_path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ["jpg", "jpeg", "jpe", "jfif"]
                .iter()
                .any(|jpeg_extension| extension.eq_ignore_ascii_case(jpeg_extension))
        })
}

/// Rebuilds only as many pixels as the thumbnail needs. Returns `None` when that saves nothing or
/// the color format is not supported.
fn decode_scaled_jpeg(
    source_path: &Path,
    photo_dimensions: (u32, u32),
    max_dimension: u32,
) -> Option<DynamicImage> {
    let file = File::open(source_path).ok()?;
    let mut decoder = jpeg_decoder::Decoder::new(BufReader::new(file));
    decoder.set_max_decoding_buffer_size(MAX_THUMBNAIL_DECODE_ALLOCATION_BYTES as usize);
    let requested_dimension = u16::try_from(max_dimension).ok()?;
    let (width, height) = decoder
        .scale(requested_dimension, requested_dimension)
        .ok()?;
    let (width, height) = (u32::from(width), u32::from(height));

    let pixel_format = decoder.info()?.pixel_format;
    let is_supported = matches!(
        pixel_format,
        jpeg_decoder::PixelFormat::RGB24 | jpeg_decoder::PixelFormat::L8
    );

    if !is_supported || (width, height) == photo_dimensions {
        return None;
    }

    let pixels = decoder.decode().ok()?;

    if pixel_format == jpeg_decoder::PixelFormat::L8 {
        image::GrayImage::from_raw(width, height, pixels).map(DynamicImage::ImageLuma8)
    } else {
        image::RgbImage::from_raw(width, height, pixels).map(DynamicImage::ImageRgb8)
    }
}

fn decode_jpeg_thumbnail(
    source_path: &Path,
    mut previews: JpegPreviews,
    source_size: u64,
    photo_dimensions: (u32, u32),
    max_dimension: u32,
) -> Result<DynamicImage, String> {
    let preview = previews.decode(photo_dimensions, max_dimension, &thumbnail_decode_limits());
    let decoded = match preview {
        Some(preview) => preview,
        None => {
            validate_image_thumbnail_source(source_size, photo_dimensions.0, photo_dimensions.1)?;

            match decode_scaled_jpeg(source_path, photo_dimensions, max_dimension) {
                Some(scaled) => scaled,
                None => decode_image_thumbnail_source(source_path)?,
            }
        }
    };
    let mut thumbnail = fit_within(decoded, max_dimension);
    thumbnail.apply_orientation(previews.orientation);

    Ok(thumbnail)
}

fn write_image_thumbnail(
    thumbnail: &image::DynamicImage,
    thumbnail_path: &Path,
) -> Result<(), String> {
    let file = File::create(thumbnail_path)
        .map_err(|error| format!("Failed to create image thumbnail: {error}"))?;
    let writer = BufWriter::new(file);
    let encoder = PngEncoder::new_with_quality(
        writer,
        IMAGE_THUMBNAIL_PNG_COMPRESSION,
        IMAGE_THUMBNAIL_PNG_FILTER,
    );

    thumbnail
        .write_with_encoder(encoder)
        .map_err(|error| format!("Failed to write image thumbnail: {error}"))
}

fn validate_video_thumbnail_size(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("Video thumbnail dimensions are invalid".to_string());
    }

    if width > THUMBNAIL_MAX_DIMENSION || height > THUMBNAIL_MAX_DIMENSION {
        return Err("Video thumbnail dimensions are too large".to_string());
    }

    Ok(())
}

fn decode_video_thumbnail_data_url(thumbnail_data_url: &str) -> Result<Vec<u8>, String> {
    let (metadata, encoded_thumbnail) = thumbnail_data_url
        .split_once(',')
        .ok_or_else(|| "Video thumbnail data URL is invalid".to_string())?;

    if metadata != "data:image/jpeg;base64" {
        return Err("Video thumbnail format is unsupported".to_string());
    }

    let thumbnail = BASE64_STANDARD
        .decode(encoded_thumbnail)
        .map_err(|error| format!("Failed to decode video thumbnail: {error}"))?;

    if thumbnail.is_empty() {
        return Err("Video thumbnail is empty".to_string());
    }

    if thumbnail.len() > MAX_VIDEO_THUMBNAIL_CACHE_BYTES {
        return Err("Video thumbnail is too large".to_string());
    }

    Ok(thumbnail)
}

fn get_cached_video_thumbnail_file(
    cache_dir: PathBuf,
    path: String,
    modified_time: u64,
    size: u64,
    width: u32,
    height: u32,
) -> Result<CachedVideoThumbnail, String> {
    validate_video_thumbnail_size(width, height)?;

    let thumbnail_path =
        video_thumbnail_cache_path(&cache_dir, &path, modified_time, size, width, height);

    Ok(CachedVideoThumbnail {
        path: use_cached_file(&thumbnail_path),
        is_source_online_only: is_online_only_file(Path::new(&path)),
    })
}

fn cache_video_thumbnail_file(
    cache_dir: PathBuf,
    path: String,
    modified_time: u64,
    size: u64,
    width: u32,
    height: u32,
    thumbnail_data_url: String,
) -> Result<String, String> {
    validate_video_thumbnail_size(width, height)?;

    let source_metadata = fs::metadata(Path::new(&path))
        .map_err(|error| format!("Failed to read video metadata: {error}"))?;

    if !source_metadata.is_file() {
        return Err("Video thumbnail source is not a file".to_string());
    }

    fs::create_dir_all(&cache_dir)
        .map_err(|error| format!("Failed to create thumbnail cache directory: {error}"))?;

    let thumbnail_path =
        video_thumbnail_cache_path(&cache_dir, &path, modified_time, size, width, height);

    if let Some(cached_path) = find_cached_file(&cache_dir, &thumbnail_path)? {
        return Ok(cached_path);
    }

    let thumbnail = decode_video_thumbnail_data_url(&thumbnail_data_url)?;

    store_cached_file(&thumbnail_path, |temporary_path| {
        fs::write(temporary_path, &thumbnail)
            .map_err(|error| format!("Failed to write video thumbnail: {error}"))
    })
}

fn find_cached_file(cache_dir: &Path, cached_path: &Path) -> Result<Option<String>, String> {
    let _cache_file_lock = IMAGE_THUMBNAIL_CACHE_FILE_LOCK
        .lock()
        .map_err(|error| format!("Failed to lock thumbnail cache files: {error}"))?;

    if should_enforce_thumbnail_cache_limits()? {
        enforce_thumbnail_cache_limits(cache_dir)?;
    }

    Ok(use_cached_file(cached_path))
}

fn use_cached_file(cached_path: &Path) -> Option<String> {
    let used_at = fs::metadata(cached_path).ok()?.modified().ok();

    if used_at
        .and_then(|used_at| used_at.elapsed().ok())
        .is_some_and(|age| age > THUMBNAIL_USED_AGAIN_INTERVAL)
    {
        mark_image_view_used(cached_path);
    }

    Some(cached_path.to_string_lossy().to_string())
}

fn store_cached_file(
    cached_path: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<String, String> {
    write_cached_file(cached_path, write)?;
    record_generated_thumbnail()?;

    Ok(cached_path.to_string_lossy().to_string())
}

fn write_cached_file(
    cached_path: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let temporary_path = temporary_thumbnail_path(cached_path);

    if let Err(error) = write(&temporary_path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(error);
    }

    let _cache_file_lock = IMAGE_THUMBNAIL_CACHE_FILE_LOCK
        .lock()
        .map_err(|error| format!("Failed to lock thumbnail cache files: {error}"))?;

    if cached_path.exists() {
        let _ = fs::remove_file(&temporary_path);
        return Ok(());
    }

    if let Err(error) = fs::rename(&temporary_path, cached_path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!("Failed to finalize cached thumbnail: {error}"));
    }

    Ok(())
}

fn fit_within(image: DynamicImage, max_dimension: u32) -> DynamicImage {
    if image.width() <= max_dimension && image.height() <= max_dimension {
        return image;
    }

    image.resize(max_dimension, max_dimension, IMAGE_THUMBNAIL_RESIZE_FILTER)
}

fn decode_oriented_raw_image(
    source_path: &Path,
    max_dimension: u32,
) -> Result<DynamicImage, String> {
    let preview = decode_raw_image_preview(
        source_path,
        max_dimension,
        &thumbnail_decode_limits(),
        MAX_THUMBNAIL_SOURCE_PIXELS,
    )?;
    let mut image = fit_within(preview.image, max_dimension);
    image.apply_orientation(preview.orientation);

    Ok(image)
}

fn write_raw_image_view(image: &DynamicImage, view_path: &Path) -> Result<(), String> {
    let file = File::create(view_path)
        .map_err(|error| format!("Failed to create RAW image view: {error}"))?;
    let encoder = JpegEncoder::new_with_quality(BufWriter::new(file), RAW_IMAGE_VIEW_JPEG_QUALITY);

    DynamicImage::ImageRgb8(image.to_rgb8())
        .write_with_encoder(encoder)
        .map_err(|error| format!("Failed to write RAW image view: {error}"))
}

fn decode_tiff_image_view(source_path: &Path, source_size: u64) -> Result<DynamicImage, String> {
    let decode_error = |error| format!("Failed to decode TIFF image view source: {error}");
    let mut decoder = open_image_reader(source_path)?
        .into_decoder()
        .map_err(decode_error)?;
    let (width, height) = decoder.dimensions();
    validate_image_thumbnail_source(source_size, width, height)?;

    let mut limits = thumbnail_decode_limits();
    limits
        .reserve(decoder.total_bytes())
        .map_err(decode_error)?;
    decoder.set_limits(limits).map_err(decode_error)?;

    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let decoded = DynamicImage::from_decoder(decoder).map_err(decode_error)?;
    let mut image = if decoded.color().has_alpha() {
        DynamicImage::ImageRgba8(decoded.into_rgba8())
    } else {
        DynamicImage::ImageRgb8(decoded.into_rgb8())
    };
    image.apply_orientation(orientation);

    Ok(image)
}

fn mark_image_view_used(view_path: &Path) {
    let _ = File::options()
        .write(true)
        .open(view_path)
        .and_then(|file| file.set_modified(SystemTime::now()));
}

fn remove_least_recently_used_image_views(
    cache_dir: &Path,
    kept_path: &Path,
    max_size_bytes: u64,
) -> Result<(), String> {
    let _cache_file_lock = IMAGE_THUMBNAIL_CACHE_FILE_LOCK
        .lock()
        .map_err(|error| format!("Failed to lock thumbnail cache files: {error}"))?;
    let mut views: Vec<_> = fs::read_dir(cache_dir)
        .map_err(|error| format!("Failed to read image view cache directory: {error}"))?
        .flatten()
        .filter_map(|entry| {
            let metadata = entry
                .metadata()
                .ok()
                .filter(|metadata| metadata.is_file())?;
            let used_at = metadata.modified().unwrap_or(UNIX_EPOCH);
            Some((entry.path(), used_at, metadata.len()))
        })
        .collect();
    views.sort_by_key(|(view_path, used_at, _)| (view_path != kept_path, Reverse(*used_at)));

    let mut total_size_bytes = 0;

    for (view_path, _, size_bytes) in views {
        total_size_bytes += size_bytes;

        if total_size_bytes > max_size_bytes && view_path != kept_path {
            let _ = fs::remove_file(view_path);
        }
    }

    Ok(())
}

fn generate_image_view_file(cache_dir: PathBuf, path: String) -> Result<String, String> {
    let source_path = Path::new(&path);
    let is_raw_image = is_raw_image_path(source_path);

    if !is_raw_image && !is_tiff_path(source_path) {
        return Err("Image view source does not need a conversion".to_string());
    }

    let source_metadata = fs::metadata(source_path)
        .map_err(|error| format!("Failed to read image view metadata: {error}"))?;

    if !source_metadata.is_file() {
        return Err("Image view source is not a file".to_string());
    }

    let modified_time = source_metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_millis() as u64);

    fs::create_dir_all(&cache_dir)
        .map_err(|error| format!("Failed to create image view cache directory: {error}"))?;

    let view_path = if is_raw_image {
        raw_image_view_cache_path(&cache_dir, &path, modified_time, source_metadata.len())
    } else {
        tiff_image_view_cache_path(&cache_dir, &path, modified_time, source_metadata.len())
    };

    if view_path.exists() {
        mark_image_view_used(&view_path);
        return Ok(view_path.to_string_lossy().to_string());
    }

    if is_raw_image {
        let image = decode_oriented_raw_image(source_path, RAW_IMAGE_VIEW_MAX_DIMENSION)?;
        write_cached_file(&view_path, |temporary_path| {
            write_raw_image_view(&image, temporary_path)
        })?;
    } else {
        let image = decode_tiff_image_view(source_path, source_metadata.len())?;
        write_cached_file(&view_path, |temporary_path| {
            write_image_thumbnail(&image, temporary_path)
        })?;
    }

    remove_least_recently_used_image_views(
        &cache_dir,
        &view_path,
        MAX_IMAGE_VIEW_CACHE_SIZE_BYTES,
    )?;

    Ok(view_path.to_string_lossy().to_string())
}

/// Runs one conversion at a time. A request that was still waiting when a newer one arrived is
/// skipped, because Quick View has already moved on to another file.
struct ImageViewQueue {
    slot: Semaphore,
    latest_request: AtomicU64,
}

impl ImageViewQueue {
    const fn new() -> Self {
        Self {
            slot: Semaphore::const_new(1),
            latest_request: AtomicU64::new(0),
        }
    }

    async fn run<T>(
        &self,
        conversion: impl Future<Output = Result<T, String>>,
    ) -> Result<T, String> {
        let request = self.latest_request.fetch_add(1, Ordering::SeqCst) + 1;
        let _slot = self
            .slot
            .acquire()
            .await
            .map_err(|error| format!("Failed to wait for an image view: {error}"))?;

        if self.latest_request.load(Ordering::SeqCst) != request {
            return Err("Image view request was replaced by a newer one".to_string());
        }

        conversion.await
    }
}

fn generate_image_thumbnail_file(
    cache_dir: PathBuf,
    path: String,
    modified_time: u64,
    size: u64,
    max_dimension: u32,
) -> Result<String, String> {
    let source_path = Path::new(&path);
    let source_metadata = fs::metadata(source_path)
        .map_err(|error| format!("Failed to read image metadata: {error}"))?;

    if !source_metadata.is_file() {
        return Err("Thumbnail source is not a file".to_string());
    }

    fs::create_dir_all(&cache_dir)
        .map_err(|error| format!("Failed to create thumbnail cache directory: {error}"))?;

    let canonical_source_path = source_path
        .canonicalize()
        .map_err(|error| format!("Failed to resolve image thumbnail source: {error}"))?;
    let canonical_cache_dir = cache_dir
        .canonicalize()
        .map_err(|error| format!("Failed to resolve thumbnail cache directory: {error}"))?;

    if path_is_same_or_descendant(&canonical_source_path, &canonical_cache_dir) {
        return Ok(canonical_source_path.to_string_lossy().to_string());
    }

    // Older versions cached JPEG thumbnails without the orientation of the photo.
    let cache_source = if is_jpeg_path(source_path) {
        format!("{path}\0oriented")
    } else {
        path.clone()
    };
    let thumbnail_path = thumbnail_cache_path(
        &cache_dir,
        &cache_source,
        modified_time,
        size,
        max_dimension,
    );

    if let Some(cached_path) = find_cached_file(&cache_dir, &thumbnail_path)? {
        return Ok(cached_path);
    }

    if is_online_only_from_metadata(&source_metadata) {
        return Err(ONLINE_ONLY_SOURCE_ERROR.to_string());
    }

    let thumbnail = if is_raw_image_path(source_path) {
        decode_oriented_raw_image(source_path, max_dimension)?
    } else {
        let (source_width, source_height) = image_dimensions(source_path)?;

        if should_use_original_image_thumbnail(
            source_path,
            source_metadata.len(),
            source_width,
            source_height,
            max_dimension,
        ) {
            return Ok(canonical_source_path.to_string_lossy().to_string());
        }

        match JpegPreviews::open(source_path) {
            Some(previews) => decode_jpeg_thumbnail(
                source_path,
                previews,
                source_metadata.len(),
                (source_width, source_height),
                max_dimension,
            )?,
            None => {
                validate_image_thumbnail_source(
                    source_metadata.len(),
                    source_width,
                    source_height,
                )?;
                fit_within(decode_image_thumbnail_source(source_path)?, max_dimension)
            }
        }
    };

    store_cached_file(&thumbnail_path, |temporary_path| {
        write_image_thumbnail(&thumbnail, temporary_path)
    })
}

#[cfg(windows)]
fn generate_shell_thumbnail_file(
    cache_dir: PathBuf,
    path: String,
    modified_time: u64,
    size: u64,
    max_dimension: u32,
) -> Result<String, String> {
    fs::create_dir_all(&cache_dir)
        .map_err(|error| format!("Failed to create thumbnail cache directory: {error}"))?;

    let thumbnail_path =
        thumbnail_cache_path(&cache_dir, &path, modified_time, size, max_dimension);

    if let Some(cached_path) = find_cached_file(&cache_dir, &thumbnail_path)? {
        return Ok(cached_path);
    }

    let thumbnail =
        crate::shell_thumbnail::shell_thumbnail(Path::new(&path), modified_time, max_dimension)?;
    let thumbnail = fit_within(thumbnail, max_dimension);

    store_cached_file(&thumbnail_path, |temporary_path| {
        write_image_thumbnail(&thumbnail, temporary_path)
    })
}

#[cfg(not(windows))]
fn generate_shell_thumbnail_file(
    _cache_dir: PathBuf,
    _path: String,
    _modified_time: u64,
    _size: u64,
    _max_dimension: u32,
) -> Result<String, String> {
    Err("Shell thumbnails are only supported on Windows".to_string())
}

#[tauri::command]
pub async fn generate_shell_thumbnail(
    app: tauri::AppHandle,
    path: String,
    modified_time: u64,
    size: u64,
    max_dimension: Option<u32>,
) -> Result<String, String> {
    let cache_dir = thumbnail_cache_dir(&app)?;
    let max_dimension = normalize_thumbnail_max_dimension(max_dimension);

    tauri::async_runtime::spawn_blocking(move || {
        generate_shell_thumbnail_file(cache_dir, path, modified_time, size, max_dimension)
    })
    .await
    .map_err(|error| format!("Failed to generate shell thumbnail: {error}"))?
}

#[tauri::command]
pub async fn has_shell_thumbnail_handler(extension: String) -> bool {
    #[cfg(windows)]
    {
        crate::shell_thumbnail::has_thumbnail_handler(&extension)
    }
    #[cfg(not(windows))]
    {
        let _ = extension;
        false
    }
}

#[tauri::command]
pub async fn get_image_dimensions(path: String) -> Result<(u32, u32), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let source_path = Path::new(&path);

        if is_online_only_file(source_path) {
            return Err(ONLINE_ONLY_SOURCE_ERROR.to_string());
        }

        image_dimensions(source_path)
    })
    .await
    .map_err(|error| format!("Failed to read image dimensions: {error}"))?
}

#[tauri::command]
pub async fn generate_image_view(app: tauri::AppHandle, path: String) -> Result<String, String> {
    static QUEUE: ImageViewQueue = ImageViewQueue::new();
    let cache_dir = app_data_subdirectory(&app, IMAGE_VIEW_CACHE_DIR)?;

    QUEUE
        .run(async move {
            tauri::async_runtime::spawn_blocking(move || generate_image_view_file(cache_dir, path))
                .await
                .map_err(|error| format!("Failed to generate image view: {error}"))?
        })
        .await
}

#[tauri::command]
pub async fn generate_image_thumbnail(
    app: tauri::AppHandle,
    path: String,
    modified_time: u64,
    size: u64,
    max_dimension: Option<u32>,
) -> Result<String, String> {
    let cache_dir = thumbnail_cache_dir(&app)?;
    let max_dimension = normalize_thumbnail_max_dimension(max_dimension);

    tauri::async_runtime::spawn_blocking(move || {
        generate_image_thumbnail_file(
            cache_dir.clone(),
            path.clone(),
            modified_time,
            size,
            max_dimension,
        )
        .or_else(|error| {
            generate_shell_thumbnail_file(cache_dir, path, modified_time, size, max_dimension)
                .map_err(|shell_error| format!("{error}; {shell_error}"))
        })
    })
    .await
    .map_err(|error| format!("Failed to generate image thumbnail: {error}"))?
}

#[tauri::command]
pub async fn get_cached_video_thumbnail(
    app: tauri::AppHandle,
    path: String,
    modified_time: u64,
    size: u64,
    width: u32,
    height: u32,
) -> Result<CachedVideoThumbnail, String> {
    let cache_dir = thumbnail_cache_dir(&app)?;

    tauri::async_runtime::spawn_blocking(move || {
        get_cached_video_thumbnail_file(cache_dir, path, modified_time, size, width, height)
    })
    .await
    .map_err(|error| format!("Failed to get cached video thumbnail: {error}"))?
}

#[tauri::command]
pub async fn cache_video_thumbnail(
    app: tauri::AppHandle,
    path: String,
    modified_time: u64,
    size: u64,
    width: u32,
    height: u32,
    thumbnail_data_url: String,
) -> Result<String, String> {
    let cache_dir = thumbnail_cache_dir(&app)?;

    tauri::async_runtime::spawn_blocking(move || {
        cache_video_thumbnail_file(
            cache_dir,
            path,
            modified_time,
            size,
            width,
            height,
            thumbnail_data_url,
        )
    })
    .await
    .map_err(|error| format!("Failed to cache video thumbnail: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::{
        enforce_thumbnail_cache_limits, generate_image_thumbnail_file,
        normalize_thumbnail_max_dimension, path_is_same_or_descendant, thumbnail_cache_key,
        validate_image_thumbnail_source, MAX_ORIGINAL_IMAGE_THUMBNAIL_SOURCE_SIZE_BYTES,
        MAX_THUMBNAIL_CACHE_ITEM_COUNT, MAX_THUMBNAIL_CACHE_SIZE_BYTES,
        MAX_THUMBNAIL_SOURCE_FILE_SIZE_BYTES, MAX_THUMBNAIL_SOURCE_PIXELS,
        THUMBNAIL_CACHE_ITEM_COUNT_AFTER_CLEANUP, THUMBNAIL_MAX_DIMENSION,
    };
    use super::{
        generate_image_view_file, mark_image_view_used, remove_least_recently_used_image_views,
        ImageViewQueue,
    };
    use crate::raw_image_preview::test_files::{
        dng_with_jpeg_preview, jpeg_bytes, with_exif_orientation, write_source, PREVIEW_COLOR,
    };
    use std::fs;
    use std::fs::File;
    use std::path::Path;
    use std::time::{Duration, SystemTime};

    #[test]
    fn small_raw_preview_is_oriented_but_not_upscaled() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = write_source(
            temp_dir.path(),
            "photo.dng",
            &dng_with_jpeg_preview(160, 120, 8),
        );

        let result = generate_image_thumbnail_file(
            temp_dir.path().join("cache"),
            source_path.to_string_lossy().to_string(),
            100,
            source_path.metadata().unwrap().len(),
            THUMBNAIL_MAX_DIMENSION,
        )
        .unwrap();

        assert_eq!(image::image_dimensions(&result).unwrap(), (120, 160));
    }

    #[test]
    fn jpeg_photo_without_a_preview_is_scaled_and_oriented() {
        let temp_dir = tempfile::tempdir().unwrap();
        let photo = with_exif_orientation(&jpeg_bytes(1200, 800), 6);
        let source_path = write_source(temp_dir.path(), "photo.jpg", &photo);

        let scaled = super::decode_scaled_jpeg(&source_path, (1200, 800), 180).unwrap();
        assert_eq!((scaled.width(), scaled.height()), (300, 200));

        let result = generate_image_thumbnail_file(
            temp_dir.path().join("cache"),
            source_path.to_string_lossy().to_string(),
            100,
            photo.len() as u64,
            180,
        )
        .unwrap();
        let thumbnail = image::open(&result).unwrap().to_rgb8();

        assert_eq!(thumbnail.dimensions(), (120, 180));
        assert!(thumbnail
            .get_pixel(60, 90)
            .0
            .iter()
            .zip(PREVIEW_COLOR.0)
            .all(|(channel, expected)| channel.abs_diff(expected) < 6));
    }

    #[test]
    fn raw_image_view_is_an_oriented_jpeg() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = write_source(
            temp_dir.path(),
            "photo.cr2",
            &dng_with_jpeg_preview(800, 600, 6),
        );

        let result = generate_image_view_file(
            temp_dir.path().join("cache"),
            source_path.to_string_lossy().to_string(),
        )
        .unwrap();

        let reader = image::ImageReader::open(&result)
            .unwrap()
            .with_guessed_format()
            .unwrap();
        assert_eq!(reader.format(), Some(image::ImageFormat::Jpeg));
        assert_eq!(reader.into_dimensions().unwrap(), (600, 800));
    }

    fn write_test_png(path: &Path, width: u32, height: u32) {
        let image = image::RgbaImage::from_pixel(width, height, image::Rgba([32, 64, 96, 255]));
        image
            .save_with_format(path, image::ImageFormat::Png)
            .unwrap();
    }

    fn write_test_bmp(path: &Path, width: u32, height: u32) {
        let image = image::RgbaImage::from_pixel(width, height, image::Rgba([32, 64, 96, 255]));
        image
            .save_with_format(path, image::ImageFormat::Bmp)
            .unwrap();
    }

    fn write_test_tiff(path: &Path, width: u32, height: u32) {
        let image = image::RgbaImage::from_pixel(width, height, image::Rgba([32, 64, 96, 255]));
        image
            .save_with_format(path, image::ImageFormat::Tiff)
            .unwrap();
    }

    #[test]
    fn tiff_image_view_keeps_full_size_and_transparency() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("scan.TIF");
        image::ImageBuffer::from_pixel(700, 500, image::Rgba([65535u16, 0, 0, 0]))
            .save_with_format(&source_path, image::ImageFormat::Tiff)
            .unwrap();

        let result = generate_image_view_file(
            temp_dir.path().join("cache"),
            source_path.to_string_lossy().to_string(),
        )
        .unwrap();

        let view = image::open(&result).unwrap();
        assert_eq!((view.width(), view.height()), (700, 500));
        assert_eq!(view.as_rgba8().unwrap().get_pixel(0, 0).0, [255, 0, 0, 0]);
    }

    #[test]
    fn floating_point_tiff_image_view_is_generated() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("render.tiff");
        image::DynamicImage::ImageRgb32F(image::ImageBuffer::from_pixel(
            40,
            30,
            image::Rgb([1.0f32, 0.0, 0.0]),
        ))
        .save_with_format(&source_path, image::ImageFormat::Tiff)
        .unwrap();

        let result = generate_image_view_file(
            temp_dir.path().join("cache"),
            source_path.to_string_lossy().to_string(),
        )
        .unwrap();

        assert_eq!(
            image::open(&result).unwrap().to_rgb8().get_pixel(0, 0).0,
            [255, 0, 0]
        );
    }

    #[test]
    fn tiff_image_view_follows_the_orientation_tag() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("portrait.tif");
        let pixels = [10u8, 20, 30, 40, 50, 60];
        let tags: [(u16, u16); 10] = [
            (256, 3),
            (257, 2),
            (258, 8),
            (259, 1),
            (262, 1),
            (273, 8),
            (274, 6),
            (277, 1),
            (278, 2),
            (279, 6),
        ];
        let mut file = vec![b'I', b'I', 42, 0, 14, 0, 0, 0];
        file.extend(pixels);
        file.extend((tags.len() as u16).to_le_bytes());
        for (tag, value) in tags {
            file.extend(tag.to_le_bytes());
            file.extend(3u16.to_le_bytes());
            file.extend(1u32.to_le_bytes());
            file.extend(u32::from(value).to_le_bytes());
        }
        file.extend([0; 4]);
        fs::write(&source_path, file).unwrap();

        let result = generate_image_view_file(
            temp_dir.path().join("cache"),
            source_path.to_string_lossy().to_string(),
        )
        .unwrap();

        let view = image::open(&result).unwrap().to_luma8();
        assert_eq!((view.width(), view.height()), (2, 3));
        assert_eq!(view.into_raw(), [40, 10, 50, 20, 60, 30]);
    }

    #[test]
    fn image_view_cache_drops_the_least_recently_used_views() {
        let temp_dir = tempfile::tempdir().unwrap();
        let view_path = |name: &str| temp_dir.path().join(name);

        for (age_seconds, name) in [(40, "reopened"), (30, "old"), (20, "recent"), (50, "new")] {
            let file = std::fs::File::create(view_path(name)).unwrap();
            file.set_len(100).unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(age_seconds))
                .unwrap();
        }
        mark_image_view_used(&view_path("reopened"));

        remove_least_recently_used_image_views(temp_dir.path(), &view_path("new"), 300).unwrap();

        assert!(view_path("new").exists());
        assert!(view_path("reopened").exists());
        assert!(view_path("recent").exists());
        assert!(!view_path("old").exists());
    }

    #[tokio::test]
    async fn image_view_queue_skips_requests_that_were_replaced_while_waiting() {
        let queue = ImageViewQueue::new();
        let (finish_first, first_finished) = tokio::sync::oneshot::channel::<()>();
        let has_run_second = std::cell::Cell::new(false);

        let (first, second, third, _) = tokio::join!(
            queue.run(async {
                first_finished.await.unwrap();
                Ok("first")
            }),
            queue.run(async {
                has_run_second.set(true);
                Ok("second")
            }),
            queue.run(async { Ok("third") }),
            async { finish_first.send(()).unwrap() },
        );

        assert_eq!(first, Ok("first"));
        assert!(second.is_err());
        assert!(!has_run_second.get());
        assert_eq!(third, Ok("third"));
    }

    fn write_test_animated_gif(path: &Path, width: u32, height: u32, frame_count: u16) {
        use image::codecs::gif::{GifEncoder, Repeat};
        use image::ExtendedColorType;
        use std::io::BufWriter;

        let file = File::create(path).unwrap();
        let mut encoder = GifEncoder::new(BufWriter::new(file));
        encoder.set_repeat(Repeat::Infinite).unwrap();

        for frame_index in 0..frame_count {
            let red = frame_index.saturating_mul(40).min(255) as u8;
            let pixel_count = (width as usize) * (height as usize);
            let mut pixels = Vec::with_capacity(pixel_count * 3);

            for _ in 0..pixel_count {
                pixels.extend_from_slice(&[red, 0, 0]);
            }

            encoder
                .encode(&pixels, width, height, ExtendedColorType::Rgb8)
                .unwrap();
        }
    }

    #[test]
    fn thumbnail_cache_key_changes_when_metadata_changes() {
        let first_key = thumbnail_cache_key("C:/photos/image.jpg", 100, 200, 384);
        let second_key = thumbnail_cache_key("C:/photos/image.jpg", 101, 200, 384);
        let third_key = thumbnail_cache_key("C:/photos/image.jpg", 100, 201, 384);

        assert_ne!(first_key, second_key);
        assert_ne!(first_key, third_key);
    }

    #[test]
    fn thumbnail_dimension_is_clamped_to_backend_cap() {
        assert_eq!(
            normalize_thumbnail_max_dimension(None),
            THUMBNAIL_MAX_DIMENSION
        );
        assert_eq!(normalize_thumbnail_max_dimension(Some(1)), 1);
        assert_eq!(
            normalize_thumbnail_max_dimension(Some(0)),
            THUMBNAIL_MAX_DIMENSION
        );
        assert_eq!(
            normalize_thumbnail_max_dimension(Some(10_000)),
            THUMBNAIL_MAX_DIMENSION
        );
    }

    #[test]
    fn thumbnail_cache_descendant_paths_are_detected() {
        assert!(path_is_same_or_descendant(
            Path::new("/tmp/sigma/image-thumbnails/thumb.png"),
            Path::new("/tmp/sigma/image-thumbnails")
        ));
        assert!(path_is_same_or_descendant(
            Path::new("/tmp/sigma/image-thumbnails"),
            Path::new("/tmp/sigma/image-thumbnails")
        ));
        assert!(!path_is_same_or_descendant(
            Path::new("/tmp/sigma/photo.png"),
            Path::new("/tmp/sigma/image-thumbnails")
        ));
    }

    #[test]
    fn thumbnail_cache_images_return_source_path() {
        let temp_dir = tempfile::tempdir().unwrap();
        let thumbnail_path = temp_dir.path().join("thumb.png");
        fs::write(&thumbnail_path, b"not decoded").unwrap();

        let result = generate_image_thumbnail_file(
            temp_dir.path().to_path_buf(),
            thumbnail_path.to_string_lossy().to_string(),
            100,
            11,
            384,
        )
        .unwrap();

        assert_eq!(
            result,
            thumbnail_path.canonicalize().unwrap().to_string_lossy()
        );
    }

    #[cfg(windows)]
    #[test]
    fn an_online_only_source_is_not_read() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("photo.png");
        write_test_png(&source_path, 32, 32);
        let status = std::process::Command::new("attrib")
            .arg("+O")
            .arg(&source_path)
            .status()
            .unwrap();
        assert!(status.success());
        let entry = crate::dir_reader::read_listed_entry(&source_path).unwrap();
        assert!(entry.is_online_only);

        let result = generate_image_thumbnail_file(
            temp_dir.path().join("cache"),
            source_path.to_string_lossy().to_string(),
            100,
            entry.size,
            THUMBNAIL_MAX_DIMENSION,
        );

        assert_eq!(result.unwrap_err(), super::ONLINE_ONLY_SOURCE_ERROR);
    }

    #[test]
    fn small_thumbnail_sources_return_source_path() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("source.png");
        let cache_dir = temp_dir.path().join("cache");
        write_test_png(&source_path, 128, 128);

        let result = generate_image_thumbnail_file(
            cache_dir.clone(),
            source_path.to_string_lossy().to_string(),
            100,
            source_path.metadata().unwrap().len(),
            THUMBNAIL_MAX_DIMENSION,
        )
        .unwrap();

        assert_eq!(
            result,
            source_path.canonicalize().unwrap().to_string_lossy()
        );
        assert_eq!(cached_file_count(&cache_dir), 0);
    }

    #[test]
    fn small_tiff_sources_generate_cached_png() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("source.tiff");
        let cache_dir = temp_dir.path().join("cache");
        write_test_tiff(&source_path, 128, 128);

        let result = generate_image_thumbnail_file(
            cache_dir.clone(),
            source_path.to_string_lossy().to_string(),
            100,
            source_path.metadata().unwrap().len(),
            THUMBNAIL_MAX_DIMENSION,
        )
        .unwrap();

        assert_ne!(
            result,
            source_path.canonicalize().unwrap().to_string_lossy()
        );
        assert!(result.ends_with(".png"));
        assert_eq!(cached_file_count(&cache_dir), 1);
    }

    #[test]
    fn small_dimension_large_sources_generate_cached_png() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("source.bmp");
        let cache_dir = temp_dir.path().join("cache");
        write_test_bmp(&source_path, 384, 384);
        assert!(
            source_path.metadata().unwrap().len() > MAX_ORIGINAL_IMAGE_THUMBNAIL_SOURCE_SIZE_BYTES
        );

        let result = generate_image_thumbnail_file(
            cache_dir.clone(),
            source_path.to_string_lossy().to_string(),
            100,
            source_path.metadata().unwrap().len(),
            THUMBNAIL_MAX_DIMENSION,
        )
        .unwrap();

        assert_ne!(
            result,
            source_path.canonicalize().unwrap().to_string_lossy()
        );
        assert!(result.ends_with(".png"));
        assert_eq!(cached_file_count(&cache_dir), 1);
    }

    #[test]
    fn small_gif_sources_generate_cached_png() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("source.gif");
        let cache_dir = temp_dir.path().join("cache");
        write_test_animated_gif(&source_path, 128, 128, 4);
        assert!(
            source_path.metadata().unwrap().len() <= MAX_ORIGINAL_IMAGE_THUMBNAIL_SOURCE_SIZE_BYTES
        );

        let result = generate_image_thumbnail_file(
            cache_dir.clone(),
            source_path.to_string_lossy().to_string(),
            100,
            source_path.metadata().unwrap().len(),
            THUMBNAIL_MAX_DIMENSION,
        )
        .unwrap();

        assert_ne!(
            result,
            source_path.canonicalize().unwrap().to_string_lossy()
        );
        assert!(result.ends_with(".png"));
        assert_eq!(cached_file_count(&cache_dir), 1);
    }

    #[test]
    fn thumbnail_source_size_is_limited() {
        let result =
            validate_image_thumbnail_source(MAX_THUMBNAIL_SOURCE_FILE_SIZE_BYTES + 1, 100, 100);

        assert!(result.is_err());
    }

    #[test]
    fn thumbnail_source_dimensions_are_limited() {
        let oversized_height = (MAX_THUMBNAIL_SOURCE_PIXELS / 100) + 1;
        let result = validate_image_thumbnail_source(1024, 100, oversized_height as u32);

        assert!(result.is_err());
    }

    fn cached_file_count(cache_dir: &Path) -> usize {
        fs::read_dir(cache_dir).unwrap().count()
    }

    #[test]
    fn oldest_thumbnails_are_removed_at_item_limit() {
        let temp_dir = tempfile::tempdir().unwrap();
        let now = SystemTime::now();

        for item_index in 0..MAX_THUMBNAIL_CACHE_ITEM_COUNT {
            let file = File::create(temp_dir.path().join(format!("{item_index}.png"))).unwrap();
            file.set_modified(now - Duration::from_secs(item_index as u64))
                .unwrap();
        }

        enforce_thumbnail_cache_limits(temp_dir.path()).unwrap();

        let last_kept = THUMBNAIL_CACHE_ITEM_COUNT_AFTER_CLEANUP - 1;
        assert_eq!(cached_file_count(temp_dir.path()), last_kept + 1);
        assert!(temp_dir.path().join("0.png").exists());
        assert!(temp_dir.path().join(format!("{last_kept}.png")).exists());
    }

    #[test]
    fn thumbnail_cache_shrinks_above_size_limit() {
        let temp_dir = tempfile::tempdir().unwrap();
        let file = File::create(temp_dir.path().join("large.png")).unwrap();
        file.set_len(MAX_THUMBNAIL_CACHE_SIZE_BYTES + 1).unwrap();

        enforce_thumbnail_cache_limits(temp_dir.path()).unwrap();

        assert_eq!(cached_file_count(temp_dir.path()), 0);
    }
}
