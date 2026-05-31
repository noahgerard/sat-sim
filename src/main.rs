use bevy::{
    camera_controller::free_camera::{FreeCamera, FreeCameraPlugin},
    prelude::*,
};
use bevy_obj::ObjPlugin;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, ObjPlugin))
        .add_plugins(CameraPlugin)
        .add_plugins(FreeCameraPlugin)
        .add_systems(Startup, setup_world)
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
    mut commands: Commands,
) {
    let mesh_handle = asset_server.load("street.obj");

    commands.spawn((
        Planet,
        Mesh3d(mesh_handle),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::default(),
    ));
}
