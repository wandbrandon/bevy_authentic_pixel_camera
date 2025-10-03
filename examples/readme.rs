use bevy::prelude::*;
use bevy_authentic_pixel_camera::PixelViewportPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(PixelViewportPlugin {
            width: 30,
            height: 30,
            ..Default::default()
        })
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Sprite {
        image: asset_server.load("bevy_pixel_dark.png"),
        ..Default::default()
    },));
}
