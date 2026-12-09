mod ray;
mod camera;
mod shape;
mod scene;
mod light;
mod material;
mod mesh;
mod transform;
mod texture;
mod atmosphere;

use glam::{Quat, Vec3};
use camera::{Camera, RGBA};
use scene::Scene;
use shape::{Sphere, Plane};

use crate::atmosphere::Atmosphere;
use crate::material::Material;
use crate::light::Light;
use crate::mesh::Mesh;
use crate::transform::Transform;
use crate::texture::Texture;

fn car_scene() -> Scene {
    let red = RGBA::new(0.75, 0.0, 0.0, 1.0);
    let green = RGBA::new(0.0, 0.75, 0.0, 1.0);
    let blue = RGBA::new(0.0, 0.0, 0.75, 1.0);
    let background = Texture::Solid(RGBA::new(0.53, 0.80, 0.92, 1.0));

    // Head-on shot: the car's nose points down -X, so sit out in front of it
    // on the -X axis, a little above hood height, looking back at the car.
    let mut camera1 = Camera::new(1920, 
                                    1080, 
                                    45.0, 
                                    Vec3::new(-40.0, 20.0, 0.0),
                                    Vec3::new(0.0, 15.0, 0.0),
                                    Vec3::new(0.0, 1.0, 0.0));
                                    

    let mut camera2 = Camera::new(1920, 
                                    1080, 
                                    45.0, 
                                    Vec3::new(-80.0, 25.0, 0.0),
                                    Vec3::new(0.0, 8.0, 0.0),
                                    Vec3::new(0.0, 1.0, 0.0));

    let mut camera3 = Camera::new(1920, 
                                    1080, 
                                    45.0, 
                                    Vec3::new(-60.0, 20.0, 60.0),
                                    Vec3::new(0.0, 15.0, 0.0),
                                    Vec3::new(0.0, 1.0, 0.0));

    let mut camera4 = Camera::new(1920, 
                                    1080, 
                                    45.0, 
                                    Vec3::new(0.0, 20.0, 60.0),
                                    Vec3::new(0.0, 15.0, 0.0),
                                    Vec3::new(0.0, 1.0, 0.0));

    let light = Light::new(Vec3::new(0.0, 100.0, 0.0), RGBA::new(0.05, 0.1, 0.95, 1.0));
    let light2 = Light::new(Vec3::new(100.0, 50.0, 0.0), RGBA::new(0.75, 0.0, 0.75, 1.0));
    let light3 = Light::new(Vec3::new(-100.0, 50.0, 50.0), RGBA::new(0.00, 0.75, 0.25, 1.0));
    let light4 = Light::new(Vec3::new(0.0, 50.0, 0.0), RGBA::new(1.0, 1.0, 1.0, 1.0));
    // Key light out in front of and above the car so the nose and wing catch
    // highlights in the head-on view instead of reading as a black silhouette.
    let light5 = Light::new(Vec3::new(-70.0, 45.0, 35.0), RGBA::new(0.9, 0.9, 0.9, 1.0));

    let mut sr17 = Mesh::from_obj("assets/SR17.obj", Material::carbon_fiber());

  
    sr17.transform = Transform::from_position(Vec3::new(-56.19136, -0.0045016, 0.0))
        .with_uniform_scale(23.81807);

    let mut vase = Mesh::from_obj("assets/vase.obj", Material::ceramic());
    vase.transform = Transform::from_position(Vec3::new(5.7356186, 7.58, -0.0134946))
        .with_uniform_scale(71.97085);

    // SJSU brand colors: blue #0055A2, gold #E5A823.
    let sjsu_blue = RGBA::new(0.0, 85.0 / 255.0, 162.0 / 255.0, 1.0);
    let sjsu_gold = RGBA::new(229.0 / 255.0, 168.0 / 255.0, 35.0 / 255.0, 1.0);

    let plane = Plane::new(Vec3::new(0.0, 0.0, 0.0),
                           Vec3::new(0.0, 1.0, 0.0),
                           Material::polished(sjsu_gold));


    let backdrop = Plane::new(Vec3::new(50.0, 0.0, -50.0),
                              Vec3::new(-1.0, 0.0, 1.0),
                              Material::matte(sjsu_blue));

    let mut scene = Scene::new(RGBA::new(0.15, 0.15, 0.15, 1.0), background);

    scene.add_light(light4);
    scene.add_light(light5);

    scene.add(plane);
    scene.add(backdrop);

    scene.add(sr17);
    scene.add(vase);

    camera1.render(&scene);
    camera1.save_png("./img/camera-1.png");

    camera3.render(&scene);
    camera3.save_png("./img/camera-3.png");

    camera4.render(&scene);
    camera4.save_png("./img/camera-4.png");

    scene
}

fn earth_scene() -> Scene {
    // The scene is in kilometres so the atmosphere constants apply directly.
    // It was composed at Earth radius 20; every position below is the original
    // framing scaled by this factor, which keeps all four camera angles.
    const SCALE: f32 = 6371.0 / 20.0;

    let background = Texture::image("assets/stars_milky_way_4k.png");
    // Space is dark: only a faint ambient so the night side is not pure black.
    let mut scene = Scene::new(RGBA::new(0.03, 0.03, 0.04, 1.0), background);
    scene.exposure = Some(1.0);

    // The sun: one white point light, far enough away that its rays are nearly parallel.
    const SUN_DISTANCE: f32 = 149_600_000.0;
    const SUN_RADIUS:   f32 = 696_000.0;
    let sun_pos = Vec3::new(1000.0, 300.0, 1500.0).normalize() * SUN_DISTANCE;

    // Illumination: still a point light at the sun's centre.
    scene.add_light(Light::new(sun_pos, RGBA::new(1.0, 1.0, 1.0, 1.0)));

    // Visible disc: emits its texture, reflects nothing.
    scene.add(Sphere::new(
        sun_pos,
        SUN_RADIUS,
        Material::matte(RGBA::new(0.0, 0.0, 0.0, 1.0))
            .with_emission(Texture::image("assets/sun.png"), 50.0),
        None));

    // Earth at the origin. The map's center (0 longitude) faces local +X.
    let mut earth = Sphere::new(Vec3::ZERO, 6371.0,
                                Material::matte(Texture::image("assets/earth_daymap_4k.png")), Some(Atmosphere::earth_like()));
    // Axial tilt, then a spin so Europe and Africa face the camera.
    earth.transform.rotate_axis_angle(Vec3::Z, 23.4f32.to_radians());
    earth.transform.rotate_axis_angle(Vec3::Y, -0.3);
    scene.add(earth);


    let moon_pos = Vec3::new(-40.0, 42.0, -47.0) * SCALE;
    let mut moon = Sphere::new(moon_pos, 5.4 * SCALE, Material::matte(Texture::image("assets/moon_4k.png")), None);

    moon.transform.set_rotation(Quat::from_rotation_arc(Vec3::X, (-moon_pos).normalize()));
    scene.add(moon);

    // From orbit, slightly above the equator
    let mut orbit = Camera::new(1920,
                                1080,
                                35.0,
                                Vec3::new(75.0, 18.0, -25.0) * SCALE,
                                Vec3::ZERO,
                                Vec3::Y);

    // Looking straight down on the north pole
    let mut polar = Camera::new(1920,
                                1080,
                                35.0,
                                Vec3::new(5.0, 90.0, 5.0) * SCALE,
                                Vec3::ZERO,
                                Vec3::X);

    // From the night side
    let mut crescent = Camera::new(1920,
                                   1080,
                                   35.0,
                                   Vec3::new(-70.0, 15.0, -25.0) * SCALE,
                                   Vec3::ZERO,
                                   Vec3::Y);

    // Low orbit, wide lens, looking toward the horizon.
    let mut low_orbit = Camera::new(1920,
                                    1080,
                                    70.0,
                                    Vec3::new(30.0, 12.0, -8.0) * SCALE,
                                    Vec3::new(0.0, 16.0, -14.0) * SCALE,
                                    Vec3::Y);

    let sun_dir = sun_pos.normalize();
    let sunrise_point = sun_dir.cross(Vec3::Y).normalize();
    let day_camera = |hour_angle_deg: f32, tilt_deg: f32| -> Camera {
        let (sin_h, cos_h) = hour_angle_deg.to_radians().sin_cos();
        let up = sunrise_point * cos_h + sun_dir * sin_h;
        let eye = up * (6371.0 + 10.0);

        // Horizontal direction toward the sun. At noon the sun is overhead and
        // has no azimuth, so keep looking along the direction of travel.
        let mut toward_sun = sun_dir - up * sun_dir.dot(up);
        if toward_sun.length_squared() < 1e-6 {
            toward_sun = sun_dir * cos_h - sunrise_point * sin_h;
        }
        let toward_sun = toward_sun.normalize();

        let (sin_t, cos_t) = tilt_deg.to_radians().sin_cos();
        let look = toward_sun * cos_t + up * sin_t;
        Camera::new(1920, 1080, 60.0, eye, eye + look * 1000.0, up)
    };

    let mut sunrise   = day_camera(-1.5, 0.0);    // sun just above the horizon
    let mut morning   = day_camera(45.0, 20.0);   // 9am: sun 45 deg up, in frame
    let mut noon      = day_camera(90.0, 45.0);   // sun overhead, just out of frame
    let mut afternoon = day_camera(135.0, 20.0);  // 3pm: mirror of 9am
    let mut sunset    = day_camera(181.5, 0.0);   // sun back on the horizon

    let mut sun_cam = {
        let (sin_h, cos_h) = (-15.0f32).to_radians().sin_cos();
        let up = sunrise_point * cos_h + sun_dir * sin_h;
        let eye = up * (6371.0 + 400.0);
        Camera::new(1920, 1080, 20.0, eye, sun_pos, up)
    };

    let mut sun_orbit = Camera::new(1920,
                                    1080,
                                    35.0,
                                    sun_pos - sun_dir * (4.7 * SUN_RADIUS),
                                    sun_pos,
                                    Vec3::Y);

    orbit.render(&scene);
    orbit.save_png("./img/earth-1.png");

    polar.render(&scene);
    polar.save_png("./img/earth-2.png");

    crescent.render(&scene);
    crescent.save_png("./img/earth-3.png");

    low_orbit.render(&scene);
    low_orbit.save_png("./img/earth-4.png");

    sunrise.render(&scene);
    sunrise.save_png("./img/sunrise.png");

    morning.render(&scene);
    morning.save_png("./img/9am.png");

    noon.render(&scene);
    noon.save_png("./img/noon.png");

    afternoon.render(&scene);
    afternoon.save_png("./img/3pm.png");

    sunset.render(&scene);
    sunset.save_png("./img/sunset.png");

    sun_cam.render(&scene);
    sun_cam.save_png("./img/sun.png");

    // At the scene exposure the sun's surface clips to white. Stop this one
    // camera down so the emission texture is visible, then restore.
    let scene_exposure = scene.exposure;
    scene.exposure = Some(0.04);
    sun_orbit.render(&scene);
    sun_orbit.save_png("./img/sun-orbit.png");
    scene.exposure = scene_exposure;

    scene
}

fn mars_scene() -> Scene {
    // Kilometres, true scale, same conventions as the Earth scene.
    const MARS_RADIUS:  f32 = 3389.5;
    const SUN_DISTANCE: f32 = 227_900_000.0;
    const SUN_RADIUS:   f32 = 696_000.0;
    // The orbit shot reuses the Earth scene's framing, which was composed at
    // planet radius 20.
    const SCALE: f32 = MARS_RADIUS / 20.0;

    let background = Texture::image("assets/stars_milky_way_4k.png");
    let mut scene = Scene::new(RGBA::new(0.03, 0.03, 0.04, 1.0), background);
    scene.exposure = Some(1.0);

    let sun_pos = Vec3::new(1000.0, 300.0, 1500.0).normalize() * SUN_DISTANCE;
    scene.add_light(Light::new(sun_pos, RGBA::new(1.0, 1.0, 1.0, 1.0)));
    scene.add(Sphere::new(
        sun_pos,
        SUN_RADIUS,
        Material::matte(RGBA::new(0.0, 0.0, 0.0, 1.0))
            .with_emission(Texture::image("assets/sun.png"), 50.0),
        None));

    let mut mars = Sphere::new(Vec3::ZERO, MARS_RADIUS,
                               Material::matte(Texture::image("assets/mars_4k.png")),
                               Some(Atmosphere::martian()));
    // Axial tilt, then a spin
    mars.transform.rotate_axis_angle(Vec3::Z, 25.2f32.to_radians());
    mars.transform.rotate_axis_angle(Vec3::Y, 1.0);
    scene.add(mars);

    // From orbit, slightly above the equator: the Earth scene's `orbit` shot.
    let mut orbit = Camera::new(1920,
                                1080,
                                35.0,
                                Vec3::new(75.0, 18.0, -25.0) * SCALE,
                                Vec3::ZERO,
                                Vec3::Y);

    let sun_dir = sun_pos.normalize();
    let sunrise_point = sun_dir.cross(Vec3::Y).normalize();
    let local_up = |hour_angle_deg: f32| -> Vec3 {
        let (sin_h, cos_h) = hour_angle_deg.to_radians().sin_cos();
        sunrise_point * cos_h + sun_dir * sin_h
    };

    let mut sunrise = {
        let up = local_up(-0.4);
        let eye = up * (MARS_RADIUS + 10.0);
        let toward_sun = (sun_dir - up * sun_dir.dot(up)).normalize();
        Camera::new(1920, 1080, 60.0, eye, eye + toward_sun * 1000.0, up)
    };

    let mut sun_cam = {
        let up = local_up(-21.8);
        let eye = up * (MARS_RADIUS + 400.0);
        Camera::new(1920, 1080, 20.0, eye, sun_pos, up)
    };

    orbit.render(&scene);
    orbit.save_png("./img/mars-orbit.png");

    sunrise.render(&scene);
    sunrise.save_png("./img/mars-sunrise.png");

    sun_cam.render(&scene);
    sun_cam.save_png("./img/mars-sun.png");

    scene
}

fn main() {
    let _car = car_scene();
    let _earth = earth_scene();
    let _mars = mars_scene();
}
