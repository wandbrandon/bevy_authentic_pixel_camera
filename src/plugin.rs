use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    color::palettes::css::GRAY,
    prelude::{App, Plugin, *},
    render::render_resource::{
        Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    },
    window::WindowResized,
};

/// Provides the camera system.
pub struct PixelViewportPlugin {
    pub width: u32,
    pub height: u32,
    pub stretch: PixelViewportStretchMode,
}

/// Method to determine the scaling of the viewport
#[derive(Debug, Clone, PartialEq)]
pub enum PixelViewportStretchMode {
    Disabled,
    CanvasItems,
    Viewport(ScaleMode),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScaleMode {
    Integer,
    Fractional,
}

/// Default render layers for pixel-perfect rendering.
/// You can skip adding this component, as this is the default.
const PIXEL_PERFECT_LAYERS: RenderLayers = RenderLayers::layer(0);

/// Render layers for high-resolution rendering.
const HIGH_RES_LAYERS: RenderLayers = RenderLayers::layer(1);

/// Low-resolution texture that contains the pixel-perfect world.
/// Canvas itself is rendered to the high-resolution world.
#[derive(Component)]
struct Canvas {
    width: u32,
    height: u32,
}

/// Camera that renders the pixel-perfect world to the [`Canvas`].
#[derive(Component)]
pub struct InGameCamera;

/// Camera that renders the [`Canvas`] (and other graphics on [`HIGH_RES_LAYERS`]) to the screen.
#[derive(Component)]
pub struct OuterCamera;

impl Default for PixelViewportPlugin {
    fn default() -> Self {
        PixelViewportPlugin {
            width: 320,
            height: 180,
            stretch: PixelViewportStretchMode::Viewport(ScaleMode::Integer),
        }
    }
}

impl Plugin for PixelViewportPlugin {
    fn build(&self, app: &mut App) {
        let canvas_size = Extent3d {
            width: self.width,
            height: self.height,
            ..default()
        };

        // This Image serves as a canvas representing the low-resolution game screen
        let mut canvas = Image {
            texture_descriptor: TextureDescriptor {
                label: None,
                size: canvas_size,
                dimension: TextureDimension::D2,
                format: TextureFormat::Bgra8UnormSrgb,
                mip_level_count: 1,
                sample_count: 1,
                usage: TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_DST
                    | TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            },
            ..default()
        };

        // Fill image.data with zeroes
        canvas.resize(canvas_size);

        let world = app.world_mut();

        let mut images = world.get_resource_mut::<Assets<Image>>().unwrap();

        let image_handle = images.add(canvas);

        // This camera renders whatever is on `PIXEL_PERFECT_LAYERS` to the canvas
        world.spawn((
            Camera2d,
            Camera {
                // Render before the "main pass" camera
                order: -1,
                target: RenderTarget::Image(image_handle.clone().into()),
                clear_color: ClearColorConfig::Custom(GRAY.into()),
                ..default()
            },
            Msaa::Off,
            InGameCamera,
            PIXEL_PERFECT_LAYERS,
        ));

        // Spawn the canvas
        world.spawn((
            Sprite::from_image(image_handle),
            Canvas {
                width: self.width,
                height: self.height,
            },
            HIGH_RES_LAYERS,
        ));

        // The "outer" camera renders whatever is on `HIGH_RES_LAYERS` to the screen.
        // here, the canvas and one of the sample sprites will be rendered by this camera
        world.spawn((Camera2d, Msaa::Off, OuterCamera, HIGH_RES_LAYERS));

        match &self.stretch {
            PixelViewportStretchMode::Disabled => todo!(),
            PixelViewportStretchMode::CanvasItems => todo!(),
            PixelViewportStretchMode::Viewport(scale_mode) => match scale_mode {
                ScaleMode::Integer => app.add_systems(Update, viewport_stretch),
                ScaleMode::Fractional => todo!(),
            },
        };
    }
}

/// Scales camera projection to fit the window (integer multiples only).
fn viewport_stretch(
    mut resize_messages: MessageReader<WindowResized>,
    mut projection: Single<&mut Projection, With<OuterCamera>>,
    canvas: Single<&Canvas>,
) {
    let Projection::Orthographic(projection) = &mut **projection else {
        return;
    };
    for window_resized in resize_messages.read() {
        let h_scale = window_resized.width / canvas.width as f32;
        let v_scale = window_resized.height / canvas.height as f32;
        projection.scale = 1. / h_scale.min(v_scale).round();
    }
}
