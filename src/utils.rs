use fyrox_ui::texture::{Texture as FyroxTexture, TexturePixelKind};
use sdl3::gpu::*;

/// Creates a 2D sampled texture and records the upload of `data` (tightly packed rows) into `copy_pass`.
pub fn create_texture(
    device: &Device,
    copy_pass: &CopyPass,
    format: TextureFormat,
    data: &[u8],
    width: u32,
    height: u32,
) -> Result<Texture<'static>, sdl3::Error> {
    let texture = device.create_texture(
        TextureCreateInfo::new()
            .with_format(format)
            .with_type(TextureType::_2D)
            .with_width(width)
            .with_height(height)
            .with_layer_count_or_depth(1)
            .with_num_levels(1)
            .with_usage(TextureUsage::SAMPLER),
    )?;

    update_texture(device, copy_pass, &texture, data, width, height)?;

    Ok(texture)
}

/// Records the upload of `data` (tightly packed rows) into the whole `texture`.
pub fn update_texture(
    device: &Device,
    copy_pass: &CopyPass,
    texture: &Texture,
    data: &[u8],
    width: u32,
    height: u32,
) -> Result<(), sdl3::Error> {
    // SDL releases the transfer buffer once the pending upload has completed.
    let transfer_buffer = device
        .create_transfer_buffer()
        .with_size(data.len() as u32)
        .with_usage(TransferBufferUsage::UPLOAD)
        .build()?;

    let mut map = transfer_buffer.map::<u8>(device, false);
    map.mem_mut()[..data.len()].copy_from_slice(data);
    map.unmap();

    copy_pass.upload_to_gpu_texture(
        TextureTransferInfo::new()
            .with_transfer_buffer(&transfer_buffer)
            .with_offset(0),
        TextureRegion::new()
            .with_texture(texture)
            .with_layer(0)
            .with_width(width)
            .with_height(height)
            .with_depth(1),
        // Cycle so that re-uploading a texture used by an in-flight frame doesn't stall or race.
        true,
    );

    Ok(())
}

/// Converts the first mip level of a 2D Fyrox texture into tightly packed RGBA8 pixels.
///
/// Returns `None` for non-2D textures and unsupported (compressed / high precision) pixel formats.
pub fn texture_to_rgba8(texture: &FyroxTexture) -> Option<(u32, u32, Vec<u8>)> {
    let size = texture.kind().rectangle_size()?;
    let (width, height) = (size.x, size.y);
    let pixel_count = (width * height) as usize;
    let data = texture.mip_level_data(0);

    let channels = match texture.pixel_kind() {
        TexturePixelKind::R8 | TexturePixelKind::Luminance8 => 1,
        TexturePixelKind::RG8 | TexturePixelKind::LuminanceAlpha8 => 2,
        TexturePixelKind::RGB8 | TexturePixelKind::BGR8 => 3,
        TexturePixelKind::RGBA8 | TexturePixelKind::BGRA8 => 4,
        _ => return None,
    };
    if pixel_count == 0 || data.len() < pixel_count * channels {
        return None;
    }

    let mut rgba = Vec::with_capacity(pixel_count * 4);
    for px in data.chunks_exact(channels).take(pixel_count) {
        let converted = match texture.pixel_kind() {
            TexturePixelKind::R8 | TexturePixelKind::Luminance8 => [px[0], px[0], px[0], 255],
            TexturePixelKind::LuminanceAlpha8 => [px[0], px[0], px[0], px[1]],
            TexturePixelKind::RG8 => [px[0], px[1], 0, 255],
            TexturePixelKind::RGB8 => [px[0], px[1], px[2], 255],
            TexturePixelKind::BGR8 => [px[2], px[1], px[0], 255],
            TexturePixelKind::RGBA8 => [px[0], px[1], px[2], px[3]],
            TexturePixelKind::BGRA8 => [px[2], px[1], px[0], px[3]],
            _ => unreachable!(),
        };
        rgba.extend_from_slice(&converted);
    }

    Some((width, height, rgba))
}
