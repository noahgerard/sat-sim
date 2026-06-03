use bevy::{
    asset::RenderAssetUsages,
    camera_controller::free_camera::{FreeCamera, FreeCameraPlugin},
    prelude::*,
    render::{
        render_asset::RenderAsset,
        render_resource::{Extent3d, TextureFormat},
    },
};
use bevy_obj::ObjPlugin;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, ObjPlugin))
        .add_plugins(CameraPlugin)
        .add_plugins(FreeCameraPlugin)
        .add_systems(Startup, setup_world)
        .add_systems(Update, spin_sphere)
        .run();
}

#[derive(Component)]
struct Planet;

#[derive(Component)]
#[require(Camera3d, FreeCamera)]
struct MainCamera;

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        MainCamera,
        Transform::from_xyz(0.0, 5.0, 0.0).looking_at(Vec3::ZERO, Vec3::Y),
        PointLight {
            shadows_enabled: true,
            intensity: 10_000_000.0,
            range: 100.0,
            shadow_depth_bias: 0.2,
            ..default()
        },
    ));
}

pub struct CameraPlugin;
impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera);
    }
}

fn setup_world(
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let debug_material = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(uv_debug_texture())),
        ..default()
    });
    // let mesh_handle = asset_server.load("street.obj");

    // commands.spawn((
    //     Planet,
    //     Mesh3d(mesh_handle),
    //     MeshMaterial3d(materials.add(Color::WHITE)),
    //     Transform::default(),
    // ));

    let sphere = meshes.add(Sphere::default().mesh().ico(5).unwrap());

    commands.spawn((
        Mesh3d(sphere),
        MeshMaterial3d(debug_material),
        Transform::default(),
        Planet,
    ));
}

// Snippet from: https://bevy.org/examples/3d-rendering/3d-shapes/
// Creates a colorful test pattern
fn uv_debug_texture() -> Image {
    const TEXTURE_SIZE: usize = 8;

    let mut palette: [u8; 32] = [
        255, 102, 159, 255, 255, 159, 102, 255, 236, 255, 102, 255, 121, 255, 102, 255, 102, 255,
        198, 255, 102, 198, 255, 255, 121, 102, 255, 255, 236, 102, 255, 255,
    ];

    let mut texture_data = [0; TEXTURE_SIZE * TEXTURE_SIZE * 4];
    for y in 0..TEXTURE_SIZE {
        let offset = TEXTURE_SIZE * y * 4;
        texture_data[offset..(offset + TEXTURE_SIZE * 4)].copy_from_slice(&palette);
        palette.rotate_right(4);
    }

    Image::new_fill(
        Extent3d {
            width: TEXTURE_SIZE as u32,
            height: TEXTURE_SIZE as u32,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &texture_data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn spin_sphere(mut query: Query<&mut Transform, With<Planet>>) {
    for mut transform in &mut query {
        transform.rotate_z(0.05);
    }
}
