//! Renderer backend that converts Fyrox-UI `DrawingContext` to SDL3 GPU draw calls.

use crate::utils::{create_texture, texture_to_rgba8, update_texture};
use fyrox_ui::brush::Brush;
use fyrox_ui::core::algebra::Matrix3;
use fyrox_ui::core::color::Color;
use fyrox_ui::draw::{Command, CommandTexture, DrawingContext, Vertex};
use fyrox_ui::font::FontHeight;
use fyrox_ui::texture::TextureMagnificationFilter;
use sdl3::gpu::*;
use sdl3::video::Window;
use std::collections::HashMap;
use std::mem::offset_of;

/// Must match `MAX_GRADIENT_POINTS` in `ui.frag`.
const MAX_GRADIENT_POINTS: usize = 16;

/// Cached GPU textures that haven't been used for this many frames are released.
const TEXTURE_EVICTION_FRAMES: u64 = 600;

/// Vertex stage uniforms (std140), see `ui.vert`.
#[repr(C)]
struct VertexUniforms {
    projection: [[f32; 4]; 4],
    // mat3 columns are padded to vec4 in std140.
    world: [[f32; 4]; 3],
}

/// Fragment stage uniforms (std140), see `ui.frag`.
#[repr(C)]
struct FragmentUniforms {
    solid_color: [f32; 4],
    gradient_colors: [[f32; 4]; MAX_GRADIENT_POINTS],
    gradient_stops: [f32; MAX_GRADIENT_POINTS],
    gradient_points: [f32; 4],
    bounds: [f32; 4],
    opacity: f32,
    brush_type: i32,
    gradient_point_count: i32,
    is_font_texture: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum TextureKey {
    FontPage { font: u64, height: FontHeight, page: usize },
    Image(u64),
}

struct CachedTexture {
    texture: Texture<'static>,
    /// Font pages: unused. Images: the Fyrox texture modification count at upload time.
    revision: u64,
    nearest: bool,
    last_used: u64,
}

/// Texture and sampling parameters resolved for one draw command.
struct ResolvedTexture {
    texture: Texture<'static>,
    nearest: bool,
    is_font: bool,
}

/// GPU resources for the UI render pass.
pub struct UiRenderer {
    pub pipeline: GraphicsPipeline,
    sampler_linear: Sampler,
    sampler_nearest: Sampler,
    /// 1×1 white texture used for untextured geometry and as a fallback.
    white_tex: Texture<'static>,
    textures: HashMap<TextureKey, CachedTexture>,
    vertex_buffer: Option<Buffer>,
    index_buffer: Option<Buffer>,
    transfer_buffer: Option<TransferBuffer>,
    frame: u64,
}

impl UiRenderer {
    /// Creates the renderer for targets of the window's swapchain format.
    pub fn new(device: &Device, window: &Window) -> Result<Self, sdl3::Error> {
        Self::with_target_format(device, device.get_swapchain_texture_format(window))
    }

    /// Creates the renderer for color targets of the given format (e.g. an offscreen texture).
    pub fn with_target_format(device: &Device, format: TextureFormat) -> Result<Self, sdl3::Error> {
        let vert = device
            .create_shader()
            .with_code(
                ShaderFormat::SPIRV,
                include_bytes!(concat!(env!("OUT_DIR"), "/ui.vert.spv")),
                ShaderStage::Vertex,
            )
            .with_uniform_buffers(1)
            .with_entrypoint(c"main")
            .build()?;

        let frag = device
            .create_shader()
            .with_code(
                ShaderFormat::SPIRV,
                include_bytes!(concat!(env!("OUT_DIR"), "/ui.frag.spv")),
                ShaderStage::Fragment,
            )
            .with_samplers(1)
            .with_uniform_buffers(1)
            .with_entrypoint(c"main")
            .build()?;

        let pipeline = device
            .create_graphics_pipeline()
            .with_vertex_shader(&vert)
            .with_fragment_shader(&frag)
            .with_vertex_input_state(
                VertexInputState::new()
                    .with_vertex_buffer_descriptions(&[VertexBufferDescription::new()
                        .with_slot(0)
                        .with_pitch(size_of::<Vertex>() as u32)
                        .with_input_rate(VertexInputRate::Vertex)
                        .with_instance_step_rate(0)])
                    .with_vertex_attributes(&[
                        VertexAttribute::new()
                            .with_format(VertexElementFormat::Float2)
                            .with_location(0)
                            .with_buffer_slot(0)
                            .with_offset(offset_of!(Vertex, pos) as u32),
                        VertexAttribute::new()
                            .with_format(VertexElementFormat::Float2)
                            .with_location(1)
                            .with_buffer_slot(0)
                            .with_offset(offset_of!(Vertex, tex_coord) as u32),
                        VertexAttribute::new()
                            .with_format(VertexElementFormat::Ubyte4Norm)
                            .with_location(2)
                            .with_buffer_slot(0)
                            .with_offset(offset_of!(Vertex, color) as u32),
                    ]),
            )
            .with_rasterizer_state(
                // No culling: UI geometry winding is not consistent.
                RasterizerState::new()
                    .with_fill_mode(FillMode::Fill)
                    .with_cull_mode(CullMode::None),
            )
            .with_primitive_type(PrimitiveType::TriangleList)
            .with_target_info(
                GraphicsPipelineTargetInfo::new().with_color_target_descriptions(&[ColorTargetDescription::new()
                    .with_format(format)
                    .with_blend_state(
                        ColorTargetBlendState::new()
                            .with_color_blend_op(BlendOp::Add)
                            .with_src_color_blendfactor(BlendFactor::SrcAlpha)
                            .with_dst_color_blendfactor(BlendFactor::OneMinusSrcAlpha)
                            .with_alpha_blend_op(BlendOp::Add)
                            .with_src_alpha_blendfactor(BlendFactor::One)
                            .with_dst_alpha_blendfactor(BlendFactor::OneMinusSrcAlpha)
                            .with_enable_blend(true),
                    )]),
            )
            .build()?;

        let create_sampler = |filter: Filter, mipmap_mode: SamplerMipmapMode| {
            device.create_sampler(
                SamplerCreateInfo::new()
                    .with_min_filter(filter)
                    .with_mag_filter(filter)
                    .with_mipmap_mode(mipmap_mode)
                    .with_address_mode_u(SamplerAddressMode::ClampToEdge)
                    .with_address_mode_v(SamplerAddressMode::ClampToEdge)
                    .with_address_mode_w(SamplerAddressMode::ClampToEdge),
            )
        };
        let sampler_linear = create_sampler(Filter::Linear, SamplerMipmapMode::Linear)?;
        let sampler_nearest = create_sampler(Filter::Nearest, SamplerMipmapMode::Nearest)?;

        let white_tex = {
            let copy_cmds = device.acquire_command_buffer()?;
            let copy_pass = device.begin_copy_pass(&copy_cmds)?;
            let tex = create_texture(
                device,
                &copy_pass,
                TextureFormat::R8g8b8a8Unorm,
                &[255, 255, 255, 255],
                1,
                1,
            )?;
            device.end_copy_pass(copy_pass);
            copy_cmds.submit()?;
            tex
        };

        Ok(Self {
            pipeline,
            sampler_linear,
            sampler_nearest,
            white_tex,
            textures: HashMap::new(),
            vertex_buffer: None,
            index_buffer: None,
            transfer_buffer: None,
            frame: 0,
        })
    }

    /// Records the rendering of a Fyrox-UI `DrawingContext` into `command_buffer`.
    ///
    /// This records a copy pass (geometry and texture uploads) followed by a render pass on
    /// `color_targets`, so no other pass may be in progress on `command_buffer`. Use
    /// [`LoadOp::LOAD`] on the targets to draw the UI on top of previously rendered content.
    ///
    /// UI coordinates are expected in window (logical) units; they are scaled to the window's
    /// pixel size so the UI stays crisp on high-DPI displays.
    pub fn render(
        &mut self,
        device: &Device,
        window: &Window,
        command_buffer: &CommandBuffer,
        color_targets: &[ColorTargetInfo],
        drawing: &DrawingContext,
    ) -> Result<(), sdl3::Error> {
        self.frame += 1;

        let (width, height) = window.size();
        let (pixel_width, pixel_height) = window.size_in_pixels();
        let vertices = drawing.get_vertices();
        let triangles = drawing.get_triangles();
        let commands = drawing.get_commands();

        if width == 0 || height == 0 || pixel_width == 0 || pixel_height == 0 {
            return Ok(());
        }

        let mut resolved = Vec::with_capacity(commands.len());
        if !vertices.is_empty() && !triangles.is_empty() {
            let copy_pass = device.begin_copy_pass(command_buffer)?;
            self.upload_geometry(
                device,
                &copy_pass,
                bytemuck::cast_slice(vertices),
                bytemuck::cast_slice(triangles),
            )?;
            for cmd in commands {
                resolved.push(self.resolve_texture(device, &copy_pass, &cmd.texture)?);
            }
            device.end_copy_pass(copy_pass);
        }

        // Always begin the pass so that the targets' load/store ops are honored.
        let render_pass = device.begin_render_pass(command_buffer, color_targets, None)?;

        if let (Some(vertex_buffer), Some(index_buffer), false) =
            (&self.vertex_buffer, &self.index_buffer, resolved.is_empty())
        {
            render_pass.bind_graphics_pipeline(&self.pipeline);
            device.set_viewport(
                &render_pass,
                Viewport::new(0.0, 0.0, pixel_width as f32, pixel_height as f32, 0.0, 1.0),
            );
            render_pass.bind_vertex_buffers(0, &[BufferBinding::new().with_buffer(vertex_buffer).with_offset(0)]);
            render_pass.bind_index_buffer(
                &BufferBinding::new().with_buffer(index_buffer).with_offset(0),
                IndexElementSize::_32BIT,
            );

            let projection = [
                [2.0 / width as f32, 0.0, 0.0, 0.0],
                [0.0, -2.0 / height as f32, 0.0, 0.0],
                [0.0, 0.0, -1.0, 0.0],
                [-1.0, 1.0, 0.0, 1.0],
            ];
            let scale = (pixel_width as f32 / width as f32, pixel_height as f32 / height as f32);

            for (cmd, texture) in commands.iter().zip(&resolved) {
                self.draw_command(
                    &render_pass,
                    command_buffer,
                    cmd,
                    texture,
                    projection,
                    scale,
                    (pixel_width, pixel_height),
                );
            }
        }

        device.end_render_pass(render_pass);

        let frame = self.frame;
        self.textures
            .retain(|_, cached| frame - cached.last_used < TEXTURE_EVICTION_FRAMES);

        Ok(())
    }

    /// Uploads vertices and indices to persistent GPU buffers, growing them when needed.
    fn upload_geometry(
        &mut self,
        device: &Device,
        copy_pass: &CopyPass,
        vertex_bytes: &[u8],
        index_bytes: &[u8],
    ) -> Result<(), sdl3::Error> {
        let vertex_len = vertex_bytes.len() as u32;
        let index_len = index_bytes.len() as u32;

        let vertex_buffer = ensure_buffer(device, &mut self.vertex_buffer, BufferUsageFlags::VERTEX, vertex_len)?;
        let index_buffer = ensure_buffer(device, &mut self.index_buffer, BufferUsageFlags::INDEX, index_len)?;

        let total = vertex_len + index_len;
        if self.transfer_buffer.as_ref().is_none_or(|b| b.len() < total) {
            self.transfer_buffer = Some(
                device
                    .create_transfer_buffer()
                    .with_size(total.next_power_of_two())
                    .with_usage(TransferBufferUsage::UPLOAD)
                    .build()?,
            );
        }
        let transfer_buffer = self.transfer_buffer.as_ref().unwrap();

        // Cycle the transfer and GPU buffers: the previous frame may still be reading them.
        let mut map = transfer_buffer.map::<u8>(device, true);
        let mem = map.mem_mut();
        mem[..vertex_bytes.len()].copy_from_slice(vertex_bytes);
        mem[vertex_bytes.len()..total as usize].copy_from_slice(index_bytes);
        map.unmap();

        copy_pass.upload_to_gpu_buffer(
            TransferBufferLocation::new()
                .with_offset(0)
                .with_transfer_buffer(transfer_buffer),
            BufferRegion::new()
                .with_offset(0)
                .with_size(vertex_len)
                .with_buffer(&vertex_buffer),
            true,
        );
        copy_pass.upload_to_gpu_buffer(
            TransferBufferLocation::new()
                .with_offset(vertex_len)
                .with_transfer_buffer(transfer_buffer),
            BufferRegion::new()
                .with_offset(0)
                .with_size(index_len)
                .with_buffer(&index_buffer),
            true,
        );

        Ok(())
    }

    /// Finds (uploading if needed) the GPU texture for a command.
    fn resolve_texture(
        &mut self,
        device: &Device,
        copy_pass: &CopyPass,
        texture: &CommandTexture,
    ) -> Result<ResolvedTexture, sdl3::Error> {
        let white = ResolvedTexture {
            texture: self.white_tex.clone(),
            nearest: false,
            is_font: false,
        };
        let frame = self.frame;

        match texture {
            CommandTexture::None => Ok(white),
            CommandTexture::Font {
                font,
                height,
                page_index,
            } => {
                let key = TextureKey::FontPage {
                    font: font.key(),
                    height: *height,
                    page: *page_index,
                };

                let mut state = font.state();
                let Some(font) = state.data() else {
                    return Ok(white);
                };
                let page_size = font.page_size() as u32;
                let Some(page) = font
                    .atlases
                    .get_mut(height)
                    .and_then(|atlas| atlas.pages.get_mut(*page_index))
                else {
                    return Ok(white);
                };

                let texture = match self.textures.get_mut(&key) {
                    Some(cached) => {
                        if page.modified {
                            update_texture(device, copy_pass, &cached.texture, &page.pixels, page_size, page_size)?;
                        }
                        cached.last_used = frame;
                        cached.texture.clone()
                    }
                    None => {
                        let texture = create_texture(
                            device,
                            copy_pass,
                            TextureFormat::R8Unorm,
                            &page.pixels,
                            page_size,
                            page_size,
                        )?;
                        self.textures.insert(
                            key,
                            CachedTexture {
                                texture: texture.clone(),
                                revision: 0,
                                nearest: false,
                                last_used: frame,
                            },
                        );
                        texture
                    }
                };
                page.modified = false;

                Ok(ResolvedTexture {
                    texture,
                    nearest: false,
                    is_font: true,
                })
            }
            CommandTexture::Texture(resource) => {
                let key = TextureKey::Image(resource.key());

                let mut state = resource.state();
                // Not loaded yet (or failed): draw untextured until it becomes available.
                let Some(image) = state.data() else {
                    return Ok(white);
                };
                let revision = image.modifications_count();

                if let Some(cached) = self.textures.get_mut(&key)
                    && cached.revision == revision
                {
                    cached.last_used = frame;
                    return Ok(ResolvedTexture {
                        texture: cached.texture.clone(),
                        nearest: cached.nearest,
                        is_font: false,
                    });
                }

                let Some((width, height, pixels)) = texture_to_rgba8(image) else {
                    return Ok(white);
                };
                let nearest = matches!(image.magnification_filter(), TextureMagnificationFilter::Nearest);
                let texture = create_texture(device, copy_pass, TextureFormat::R8g8b8a8Unorm, &pixels, width, height)?;
                self.textures.insert(
                    key,
                    CachedTexture {
                        texture: texture.clone(),
                        revision,
                        nearest,
                        last_used: frame,
                    },
                );

                Ok(ResolvedTexture {
                    texture,
                    nearest,
                    is_font: false,
                })
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_command(
        &self,
        pass: &RenderPass,
        command_buffer: &CommandBuffer,
        cmd: &Command,
        texture: &ResolvedTexture,
        projection: [[f32; 4]; 4],
        (scale_x, scale_y): (f32, f32),
        (fb_w, fb_h): (u32, u32),
    ) {
        if cmd.triangles.is_empty() {
            return;
        }

        // Scissor from clip bounds (screen space, logical units) converted to framebuffer pixels.
        let clip = cmd.clip_bounds;
        let x0 = (clip.position.x * scale_x).floor().max(0.0);
        let y0 = (clip.position.y * scale_y).floor().max(0.0);
        let x1 = ((clip.position.x + clip.size.x) * scale_x).ceil().min(fb_w as f32);
        let y1 = ((clip.position.y + clip.size.y) * scale_y).ceil().min(fb_h as f32);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        pass.set_scissor(sdl3::rect::Rect::new(
            x0 as i32,
            y0 as i32,
            (x1 - x0) as u32,
            (y1 - y0) as u32,
        ));

        // NOTE: `cmd.clipping_geometry` (stencil clipping) and custom `cmd.material`s are not
        // supported; none of the built-in widgets use them.

        command_buffer.push_vertex_uniform_data(
            0,
            &VertexUniforms {
                projection,
                world: mat3_columns(&cmd.transform),
            },
        );
        command_buffer.push_fragment_uniform_data(0, &fragment_uniforms(cmd, texture.is_font));

        let sampler = if texture.nearest {
            &self.sampler_nearest
        } else {
            &self.sampler_linear
        };
        pass.bind_fragment_samplers(
            0,
            &[TextureSamplerBinding::new()
                .with_texture(&texture.texture)
                .with_sampler(sampler)],
        );

        let first_index = cmd.triangles.start as u32 * 3;
        let index_count = cmd.triangles.len() as u32 * 3;
        pass.draw_indexed_primitives(index_count, 1, first_index, 0, 0);
    }
}

/// Returns `slot`'s buffer, recreating it first when it's smaller than `size` bytes.
fn ensure_buffer(
    device: &Device,
    slot: &mut Option<Buffer>,
    usage: BufferUsageFlags,
    size: u32,
) -> Result<Buffer, sdl3::Error> {
    if let Some(buffer) = slot
        && buffer.len() >= size
    {
        return Ok(buffer.clone());
    }
    let buffer = device
        .create_buffer()
        .with_size(size.next_power_of_two())
        .with_usage(usage)
        .build()?;
    *slot = Some(buffer.clone());
    Ok(buffer)
}

fn color_to_f32(color: Color) -> [f32; 4] {
    [
        color.r as f32 / 255.0,
        color.g as f32 / 255.0,
        color.b as f32 / 255.0,
        color.a as f32 / 255.0,
    ]
}

fn mat3_columns(m: &Matrix3<f32>) -> [[f32; 4]; 3] {
    std::array::from_fn(|c| [m[(0, c)], m[(1, c)], m[(2, c)], 0.0])
}

fn fragment_uniforms(cmd: &Command, is_font: bool) -> FragmentUniforms {
    let mut uniforms = FragmentUniforms {
        solid_color: [1.0; 4],
        gradient_colors: [[0.0; 4]; MAX_GRADIENT_POINTS],
        gradient_stops: [0.0; MAX_GRADIENT_POINTS],
        gradient_points: [0.0; 4],
        bounds: [
            cmd.bounds.position.x,
            cmd.bounds.position.y,
            cmd.bounds.position.x + cmd.bounds.size.x,
            cmd.bounds.position.y + cmd.bounds.size.y,
        ],
        opacity: cmd.opacity,
        brush_type: 0,
        gradient_point_count: 0,
        is_font_texture: is_font as i32,
    };

    let stops = match &cmd.brush {
        Brush::Solid(color) => {
            uniforms.solid_color = color_to_f32(*color);
            return uniforms;
        }
        Brush::LinearGradient { from, to, stops } => {
            uniforms.brush_type = 1;
            uniforms.gradient_points = [from.x, from.y, to.x, to.y];
            stops
        }
        Brush::RadialGradient { center, stops } => {
            uniforms.brush_type = 2;
            uniforms.gradient_points = [center.x, center.y, 0.0, 0.0];
            stops
        }
    };

    let count = stops.len().min(MAX_GRADIENT_POINTS);
    uniforms.gradient_point_count = count as i32;
    for (i, point) in stops.iter().take(count).enumerate() {
        uniforms.gradient_colors[i] = color_to_f32(point.color);
        uniforms.gradient_stops[i] = point.stop;
    }

    uniforms
}
