use fyrox_ui_sdl3::FyroxUiSdl;
use sdl3::{
    event::{Event, WindowEvent},
    gpu::*,
    pixels,
};

use fyrox_ui::Thickness;
use fyrox_ui::brush::GradientPoint;
use fyrox_ui::button::ButtonMessage;
use fyrox_ui::core::algebra::Vector2;
use fyrox_ui::core::pool::Handle;
use fyrox_ui::core::uuid::Uuid;
use fyrox_ui::menu::MenuItemContent;
use fyrox_ui::style::StyledProperty;
use fyrox_ui::tab_control::TabDefinition;
use fyrox_ui::{
    UserInterface,
    border::BorderBuilder,
    brush::Brush,
    button::ButtonBuilder,
    check_box::CheckBoxBuilder,
    core::color::Color,
    dropdown_list::DropdownListBuilder,
    expander::ExpanderBuilder,
    grid::{Column, GridBuilder, Row},
    image::ImageBuilder,
    list_view::ListViewBuilder,
    menu::{MenuBuilder, MenuItemBuilder},
    numeric::NumericUpDownBuilder,
    progress_bar::ProgressBarBuilder,
    range::RangeEditorBuilder,
    scroll_viewer::{ScrollViewer, ScrollViewerBuilder},
    stack_panel::StackPanelBuilder,
    tab_control::TabControlBuilder,
    text::TextBuilder,
    text_box::TextBoxBuilder,
    tree::{TreeBuilder, TreeRootBuilder},
    widget::{WidgetBuilder, WidgetMessage},
};

pub struct DemoUi;

impl DemoUi {
    /// Builds the demo widgets and returns the root, which should be resized with the window.
    pub fn build(ui: &mut UserInterface) -> Handle<ScrollViewer> {
        let mut ctx = ui.build_ctx();

        // Root container
        let content = StackPanelBuilder::new(
            WidgetBuilder::new()
                .with_uniform_margin(25.0)
                .with_background(StyledProperty::from(Brush::Solid(Color::opaque(30, 30, 30))))
                // Text
                .with_child(
                    TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_text("Demo: Text")
                        .build(&mut ctx),
                )
                // Button
                .with_child(
                    ButtonBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_text("Click Me")
                        .build(&mut ctx),
                )
                // CheckBox
                .with_child(
                    CheckBoxBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_content(
                            TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Check Me")
                                .build(&mut ctx),
                        )
                        .build(&mut ctx),
                )
                // TextBox
                .with_child(
                    TextBoxBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_text("Editable text")
                        .build(&mut ctx),
                )
                // ProgressBar
                .with_child(
                    ProgressBarBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_progress(0.5)
                        .build(&mut ctx),
                )
                // NumericUpDown
                .with_child(
                    NumericUpDownBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_min_value(0.0)
                        .with_max_value(10.0)
                        .with_step(1.0)
                        .with_value(5.0)
                        .build(&mut ctx),
                )
                // RangeEditor
                .with_child(
                    RangeEditorBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_value(2.0..8.0)
                        .build(&mut ctx),
                )
                // ListView
                .with_child(
                    ListViewBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_items(vec![
                            TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Item 1")
                                .build(&mut ctx)
                                .to_base(),
                            TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Item 2")
                                .build(&mut ctx)
                                .to_base(),
                        ])
                        .build(&mut ctx),
                )
                // DropdownList
                .with_child(
                    DropdownListBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_items(vec![
                            TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Choice A")
                                .build(&mut ctx)
                                .to_base(),
                            TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Choice B")
                                .build(&mut ctx)
                                .to_base(),
                        ])
                        .with_selected(0)
                        .build(&mut ctx),
                )
                // Grid (2x2 example)
                .with_child(
                    GridBuilder::new(
                        WidgetBuilder::new()
                            .with_uniform_margin(5.0)
                            .with_child(
                                TextBuilder::new(WidgetBuilder::new().on_row(0).on_column(0))
                                    .with_text("Cell 0,0")
                                    .build(&mut ctx),
                            )
                            .with_child(
                                TextBuilder::new(WidgetBuilder::new().on_row(1).on_column(1))
                                    .with_text("Cell 1,1")
                                    .build(&mut ctx),
                            ),
                    )
                    .add_column(Column::stretch())
                    .add_column(Column::stretch())
                    .add_row(Row::stretch())
                    .add_row(Row::stretch())
                    .build(&mut ctx),
                )
                // Expander
                .with_child(
                    ExpanderBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_header(
                            TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Expander")
                                .build(&mut ctx),
                        )
                        .with_content(
                            TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Hidden content")
                                .build(&mut ctx),
                        )
                        .build(&mut ctx),
                )
                // TabControl
                .with_child(
                    TabControlBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_tab(TabDefinition {
                            uuid: Uuid::new_v4(),
                            header: TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("First")
                                .build(&mut ctx)
                                .to_base(),
                            content: TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("First tab's contents!")
                                .build(&mut ctx)
                                .to_base(),
                            can_be_closed: true,
                            user_data: None,
                        })
                        .with_tab(TabDefinition {
                            uuid: Uuid::new_v4(),
                            header: TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Second")
                                .build(&mut ctx)
                                .to_base(),
                            content: TextBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_text("Second tab's contents!")
                                .build(&mut ctx)
                                .to_base(),
                            can_be_closed: true,
                            user_data: None,
                        })
                        .build(&mut ctx),
                )
                // Tree
                .with_child({
                    let node = |ctx: &mut fyrox_ui::BuildContext, text: &str| {
                        TreeBuilder::new(WidgetBuilder::new()).with_content(
                            TextBuilder::new(WidgetBuilder::new().with_uniform_margin(2.0))
                                .with_text(text)
                                .build(ctx),
                        )
                    };
                    let child = node(&mut ctx, "Child").build(&mut ctx);
                    let a = node(&mut ctx, "Node A").with_items(vec![child]).build(&mut ctx);
                    let b = node(&mut ctx, "Node B").build(&mut ctx);
                    TreeRootBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_items(vec![a, b])
                        .build(&mut ctx)
                })
                // Menu
                .with_child(
                    MenuBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                        .with_items(vec![
                            MenuItemBuilder::new(WidgetBuilder::new().with_uniform_margin(5.0))
                                .with_content(MenuItemContent::text("File"))
                                .with_items(vec![
                                    MenuItemBuilder::new(WidgetBuilder::new())
                                        .with_content(MenuItemContent::text("Open"))
                                        .build(&mut ctx),
                                    MenuItemBuilder::new(WidgetBuilder::new())
                                        .with_content(MenuItemContent::text("Quit"))
                                        .build(&mut ctx),
                                ])
                                .build(&mut ctx),
                        ])
                        .build(&mut ctx),
                )
                // Image (placeholder: no texture, drawn with the fallback white texture)
                .with_child(
                    ImageBuilder::new(
                        WidgetBuilder::new()
                            .with_uniform_margin(5.0)
                            .with_width(32.0)
                            .with_height(32.0),
                    )
                    .build(&mut ctx),
                )
                // Border with a linear gradient background
                .with_child(
                    BorderBuilder::new(
                        WidgetBuilder::new()
                            .with_uniform_margin(5.0)
                            .with_height(40.0)
                            .with_foreground(StyledProperty::from(Brush::Solid(Color::opaque(200, 0, 0))))
                            .with_background(StyledProperty::from(Brush::LinearGradient {
                                from: Vector2::new(0.0, 0.0),
                                to: Vector2::new(1.0, 0.0),
                                stops: vec![
                                    GradientPoint {
                                        stop: 0.0,
                                        color: Color::opaque(40, 90, 200),
                                    },
                                    GradientPoint {
                                        stop: 0.5,
                                        color: Color::opaque(160, 60, 180),
                                    },
                                    GradientPoint {
                                        stop: 1.0,
                                        color: Color::opaque(230, 120, 40),
                                    },
                                ],
                            }))
                            .with_child(
                                TextBuilder::new(WidgetBuilder::new().with_uniform_margin(10.0))
                                    .with_text("Bordered gradient")
                                    .build(&mut ctx),
                            ),
                    )
                    .with_stroke_thickness(StyledProperty::from(Thickness::uniform(2.0)))
                    .build(&mut ctx),
                ),
        )
        .build(&mut ctx);

        // ScrollViewer, so every widget stays reachable in a small window.
        ScrollViewerBuilder::new(
            WidgetBuilder::new()
                .with_width(ctx.inner().screen_size().x)
                .with_height(ctx.inner().screen_size().y),
        )
        .with_content(content)
        .build(&mut ctx)
    }
}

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
    let root = DemoUi::build(&mut fyrox_ui.ui);

    let on_message = |message: fyrox_ui::message::UiMessage| {
        if let Some(ButtonMessage::Click) = message.data::<ButtonMessage>() {
            println!("Button {:?} clicked!", message.destination());
        }
    };

    // start main loop
    let mut event_pump = sdl.event_pump()?;

    'main: loop {
        for event in event_pump.poll_iter() {
            // pass all events to the fyrox UI platform
            fyrox_ui.handle_event(&event, on_message);

            if let Event::Quit { .. } = event {
                break 'main;
            }

            // keep the root scroll viewer filling the window
            if let Event::Window {
                win_event: WindowEvent::Resized(width, height),
                ..
            } = event
            {
                fyrox_ui.ui.send(root, WidgetMessage::Width(width as f32));
                fyrox_ui.ui.send(root, WidgetMessage::Height(height as f32));
            }
        }

        fyrox_ui.update(1.0 / 60.0);
        fyrox_ui.poll_messages(on_message);

        let mut command_buffer = device.acquire_command_buffer()?;

        if let Ok(Some(swapchain)) = command_buffer.wait_and_acquire_swapchain_texture(&window) {
            let color_targets = [ColorTargetInfo::default()
                .with_texture(&swapchain)
                .with_load_op(LoadOp::CLEAR)
                .with_store_op(StoreOp::STORE)
                .with_clear_color(pixels::Color::RGB(128, 128, 128))];

            if let Err(err) = fyrox_ui.render(&device, &window, &command_buffer, &color_targets) {
                eprintln!("UI render failed: {err}");
            }

            command_buffer.submit()?;
        } else {
            // Swapchain unavailable (e.g. minimized window), cancel work
            command_buffer.cancel();
        }
    }

    Ok(())
}
