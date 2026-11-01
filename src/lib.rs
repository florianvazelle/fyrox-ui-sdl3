pub mod platform;
pub mod renderer;
pub mod utils;

use crate::platform::Platform;
use crate::renderer::UiRenderer;
use fyrox_ui::UiUpdateSwitches;
use fyrox_ui::{UserInterface, core::algebra::Vector2, message::UiMessage};
use sdl3::event::{Event, WindowEvent};
use sdl3::gpu::*;

pub struct FyroxUiSdl {
    pub ui: UserInterface,
    pub renderer: UiRenderer,
    pub platform: Platform,

    pub width: f32,
    pub height: f32,

    window_id: u32,
    elapsed_time: f32,
}

impl FyroxUiSdl {
    /// Creates the UI, its renderer (targeting `window`'s swapchain format) and enables text input.
    pub fn new(device: &Device, window: &sdl3::video::Window) -> Result<Self, sdl3::Error> {
        let (width, height) = window.size();
        let ui = UserInterface::new(Vector2::new(width as f32, height as f32));

        let renderer = UiRenderer::new(device, window)?;
        let platform = Platform::new();
        platform.start_text_input(window);

        Ok(Self {
            ui,
            renderer,
            platform,
            width: width as f32,
            height: height as f32,
            window_id: window.id(),
            elapsed_time: 0.0,
        })
    }

    /// Forwards an SDL event to the UI, then dispatches the resulting UI messages to `event_callback`.
    ///
    /// Events belonging to other windows are ignored. Window resizes are handled automatically.
    pub fn handle_event<T>(&mut self, event: &Event, event_callback: T)
    where
        T: FnMut(UiMessage),
    {
        if event.get_window_id().is_some_and(|id| id != self.window_id) {
            return;
        }

        if let Event::Window {
            win_event: WindowEvent::Resized(width, height),
            ..
        } = *event
        {
            self.resize(width as f32, height as f32);
        }

        self.platform.handle_event(&mut self.ui, event);
        self.poll_messages(event_callback);
    }

    /// Dispatches pending UI messages to the widgets, then hands each one to `event_callback`.
    ///
    /// [`handle_event`](Self::handle_event) does this automatically; call it after
    /// [`update`](Self::update) to also process messages produced during the update.
    pub fn poll_messages<T>(&mut self, mut event_callback: T)
    where
        T: FnMut(UiMessage),
    {
        while let Some(message) = self.ui.poll_message() {
            event_callback(message);
        }
    }

    /// Resize UI when window size changes.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
        self.ui.set_screen_size(Vector2::new(width, height));
    }

    /// Pump a frame of UI logic (animations, layout, drawing) and update the mouse cursor.
    pub fn update(&mut self, dt: f32) {
        self.elapsed_time += dt;
        self.ui.set_time(self.elapsed_time);
        self.ui.update(
            Vector2::new(self.width, self.height),
            dt,
            &UiUpdateSwitches { node_overrides: None },
        );
        self.platform.update_cursor(&self.ui);
    }

    /// Send a generic UI message (you usually route input events to this).
    pub fn send_message(&mut self, message: UiMessage) {
        self.ui.send_message(message);
    }

    /// Records the UI drawn by the last [`update`](Self::update) into `command_buffer`.
    ///
    /// See [`UiRenderer::render`] for requirements on the command buffer and targets.
    pub fn render(
        &mut self,
        device: &Device,
        window: &sdl3::video::Window,
        command_buffer: &CommandBuffer,
        color_targets: &[ColorTargetInfo],
    ) -> Result<(), sdl3::Error> {
        self.renderer
            .render(device, window, command_buffer, color_targets, &self.ui.drawing_context)
    }
}
