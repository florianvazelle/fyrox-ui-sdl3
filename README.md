<div align="center">

# `fyrox-ui-sdl3`

**Rust library that integrates FyroxUI with SDL3.**

[![Crates.io](https://img.shields.io/crates/v/fyrox-ui-sdl3.svg)](https://crates.io/crates/fyrox-ui-sdl3)
![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/florianvazelle/fyrox-ui-sdl3/nix.yml)
[![API Docs](https://docs.rs/fyrox-ui-sdl3/badge.svg)](https://docs.rs/fyrox-ui-sdl3)
[![dependency status](https://deps.rs/repo/github/florianvazelle/fyrox-ui-sdl3/status.svg)](https://deps.rs/repo/github/florianvazelle/fyrox-ui-sdl3)
![GitHub License](https://img.shields.io/github/license/florianvazelle/fyrox-ui-sdl3)

</div>

## Features

This crate provides an SDL3 backend platform and renderer for [fyrox-ui](https://crates.io/crates/fyrox-ui) `1.0`.

- The backend platform handles window/input device events (mouse, wheel, keyboard, text input, resize) and applies the cursor icon requested by the UI,
- The rendering backend uses the SDL3 GPU API and records its own copy and render passes into your command buffer:
  - solid, linear and radial gradient brushes,
  - font atlases and image textures, uploaded once and cached on the GPU,
  - widget transforms, clipping (scissor) and opacity,
  - high-DPI aware (UI in window units, rendered at pixel resolution).

Not supported yet: stencil clipping geometry and custom widget materials (no built-in widget uses them).

## Full demo

```rust
use fyrox_ui_sdl3::FyroxUiSdl;
use sdl3::{event::Event, gpu::*, pixels};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // initialize SDL and its video subsystem
    let sdl = sdl3::init()?;
    let video_subsystem = sdl.video()?;

    // create a new window
    let window = video_subsystem
        .window("Hello fyrox UI!", 1280, 720)
        .position_centered()
        .resizable()
        .build()?;

    let device = Device::new(&video_subsystem, ShaderFormat::SPIRV, true)?.with_window(&window)?;

    // create platform and renderer
    let mut fyrox_ui = FyroxUiSdl::new(&device, &window)?;
    // ... build your widgets with `fyrox_ui.ui.build_ctx()`

    // start main loop
    let mut event_pump = sdl.event_pump()?;

    'main: loop {
        for event in event_pump.poll_iter() {
            // pass all events to the fyrox UI, and react to the resulting UI messages
            fyrox_ui.handle_event(&event, |message| println!("{message:?}"));

            if let Event::Quit { .. } = event {
                break 'main;
            }
        }

        fyrox_ui.update(1.0 / 60.0);
        fyrox_ui.poll_messages(|message| println!("{message:?}"));

        let mut command_buffer = device.acquire_command_buffer()?;

        if let Ok(Some(swapchain)) = command_buffer.wait_and_acquire_swapchain_texture(&window) {
            let color_targets = [ColorTargetInfo::default()
                .with_texture(&swapchain)
                .with_load_op(LoadOp::CLEAR)
                .with_store_op(StoreOp::STORE)
                .with_clear_color(pixels::Color::RGB(128, 128, 128))];

            fyrox_ui.render(&device, &window, &command_buffer, &color_targets)?;

            command_buffer.submit()?;
        } else {
            command_buffer.cancel();
        }
    }

    Ok(())
}
```

A more complete showcase lives in [`examples/demo.rs`](examples/demo.rs) (`cargo run --example demo`).

## Development

The project use [`just`](https://just.systems/man/en/) as command runner.

To check all available recipes, run:
```
just
```

To run formatters:
```
just fmt
```
