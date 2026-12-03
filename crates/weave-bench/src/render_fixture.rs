use weave_eye::{Camera, DrawInstance, Light, NormalMap, TextureError};

pub fn showcase_normal_map() -> Result<NormalMap, TextureError> {
    let rgba = weave_eye::bumps_normal_rgba(256, 8, 1.0);
    NormalMap::from_rgba(256, 256, &rgba)
}

pub fn flat_normal_map() -> Result<NormalMap, TextureError> {
    let flat: Vec<u8> = [128u8, 128, 255, 255].repeat(16);
    NormalMap::from_rgba(4, 4, &flat)
}

pub fn dense_instances(count: usize) -> Vec<DrawInstance> {
    let side = (count as f32).sqrt().ceil() as usize;
    let half = side as f32 / 2.0;
    (0..count)
        .map(|i| {
            let x = ((i % side) as f32 - half) * 1.2;
            let z = ((i / side) as f32 - half) * 1.2;
            let shade = 0.3 + 0.7 * ((i % 7) as f32 / 6.0);
            let model = glam::Mat4::from_scale_rotation_translation(
                glam::Vec3::splat(0.5),
                glam::Quat::IDENTITY,
                glam::Vec3::new(x, 0.0, z),
            );
            DrawInstance::new(model, [shade, 0.5, 1.0 - shade, 1.0])
        })
        .collect()
}

pub fn dense_camera() -> Camera {
    Camera {
        eye: glam::Vec3::new(0.0, 12.0, 70.0),
        target: glam::Vec3::ZERO,
        up: glam::Vec3::Y,
        fov_y_radians: 0.8,
        near: 0.1,
        far: 400.0,
    }
}

pub fn showcase_instances(count: usize) -> Vec<DrawInstance> {
    let ground = glam::Mat4::from_scale_rotation_translation(
        glam::Vec3::new(60.0, 0.5, 60.0),
        glam::Quat::IDENTITY,
        glam::Vec3::new(0.0, -0.5, 0.0),
    );
    let mut instances = vec![
        DrawInstance::new(ground, [0.28, 0.29, 0.31, 1.0])
            .with_normal_layer(0)
            .with_normal_strength(0.35),
    ];
    let side = ((count as f32).sqrt().floor() as usize).max(1);
    let half = side as f32 / 2.0;
    for i in 0..side * side {
        let x = ((i % side) as f32 - half) * 2.0;
        let z = ((i / side) as f32 - half) * 2.0;
        let model = glam::Mat4::from_scale_rotation_translation(
            glam::Vec3::new(0.8, 1.6, 0.8),
            glam::Quat::IDENTITY,
            glam::Vec3::new(x, 0.8, z),
        );
        instances.push(
            DrawInstance::new(model, [0.62, 0.40, 0.26, 1.0])
                .with_normal_layer(0)
                .with_normal_strength(0.35),
        );
    }
    instances
}

pub fn showcase_camera() -> Camera {
    Camera {
        eye: glam::Vec3::new(0.0, 14.0, 40.0),
        target: glam::Vec3::new(0.0, 1.0, 0.0),
        up: glam::Vec3::Y,
        fov_y_radians: 0.8,
        near: 0.1,
        far: 300.0,
    }
}

pub fn gpu_lights(count: usize, showcase: bool) -> Vec<Light> {
    if showcase {
        return vec![
            Light::key(glam::Vec3::new(-0.5, -1.0, -0.4), glam::Vec3::ONE, 1.6),
            Light::flood(
                glam::Vec3::new(-12.0, 10.0, 12.0),
                glam::Vec3::ZERO,
                glam::Vec3::new(1.0, 0.85, 0.7),
                1.4,
                30.0,
            ),
            Light::flood(
                glam::Vec3::new(12.0, 10.0, -12.0),
                glam::Vec3::ZERO,
                glam::Vec3::new(0.7, 0.8, 1.0),
                1.4,
                30.0,
            ),
            Light::accent(
                glam::Vec3::new(0.0, 3.0, 0.0),
                glam::Vec3::new(1.0, 0.6, 0.3),
                1.2,
                12.0,
            ),
        ];
    }
    let mut lights = vec![Light::key(
        glam::Vec3::new(-0.5, -1.0, -0.4),
        glam::Vec3::ONE,
        2.2,
    )];
    for i in 1..count.max(1) {
        let t = i as f32;
        let position = glam::Vec3::new((t * 7.3).sin() * 40.0, 3.0, (t * 3.1).cos() * 40.0);
        lights.push(Light::accent(
            position,
            glam::Vec3::new(0.9, 0.8, 0.6),
            3.0,
            15.0,
        ));
    }
    lights
}

pub fn highlight_instances() -> Vec<DrawInstance> {
    let floor = glam::Mat4::from_scale_rotation_translation(
        glam::Vec3::new(40.0, 0.5, 40.0),
        glam::Quat::IDENTITY,
        glam::Vec3::new(0.0, -0.5, 0.0),
    );
    let mut instances = vec![DrawInstance::new(floor, [0.08, 0.08, 0.09, 1.0])];
    for i in 0..6 {
        let x = (i as f32 - 2.5) * 4.0;
        let model = glam::Mat4::from_scale_rotation_translation(
            glam::Vec3::new(1.2, 2.0, 1.2),
            glam::Quat::IDENTITY,
            glam::Vec3::new(x, 1.0, 0.0),
        );
        instances.push(DrawInstance::new(model, [0.9, 0.9, 0.9, 1.0]));
    }
    instances
}

pub fn highlight_camera() -> Camera {
    Camera {
        eye: glam::Vec3::new(0.0, 4.0, 22.0),
        target: glam::Vec3::new(0.0, 1.5, 0.0),
        up: glam::Vec3::Y,
        fov_y_radians: 0.8,
        near: 0.1,
        far: 200.0,
    }
}

pub fn highlight_lights() -> Vec<Light> {
    let mut lights = vec![Light::key(
        glam::Vec3::new(-0.3, -1.0, -0.2),
        glam::Vec3::ONE,
        0.25,
    )];
    for i in 0..6 {
        let x = (i as f32 - 2.5) * 4.0;
        lights.push(Light::accent(
            glam::Vec3::new(x, 1.6, 2.5),
            glam::Vec3::new(1.0, 0.7, 0.4),
            14.0,
            9.0,
        ));
    }
    lights
}
