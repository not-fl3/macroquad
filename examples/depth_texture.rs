//! Minimal example for `RenderPass::depth_texture` (see issue #1092).
//!
//! A depth render target is rendered from a 3D camera, then its depth
//! texture — previously created but never exposed — is sampled by a
//! custom material and visualized as grayscale depth: three cubes at
//! different depths show up as three distinct gray squares on white
//! (background depth = 1.0).
//!
//! Sampling a depth texture requires WebGL2, or the
//! `WEBGL_depth_texture` extension on WebGL1.

use macroquad::prelude::*;

const DEPTH_VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying vec2 uv;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    uv = texcoord;
    gl_Position = Projection * Model * vec4(position, 1.0);
}
"#;

const DEPTH_FRAGMENT_SHADER: &str = r#"#version 100
precision mediump float;

varying vec2 uv;

uniform sampler2D Depth;

void main() {
    float d = texture2D(Depth, uv).r;
    gl_FragColor = vec4(vec3(d), 1.0);
}
"#;

#[macroquad::main("Depth texture")]
async fn main() {
    let target = render_target_ex(
        512,
        512,
        RenderTargetParams {
            depth: true,
            ..Default::default()
        },
    );

    // The whole point of #1092: this used to be always `None`.
    let depth_texture = target
        .render_pass
        .depth_texture
        .clone()
        .expect("render_target_ex(depth: true) exposes a depth texture");

    let material = load_material(
        ShaderSource::Glsl {
            vertex: DEPTH_VERTEX_SHADER,
            fragment: DEPTH_FRAGMENT_SHADER,
        },
        MaterialParams {
            pipeline_params: PipelineParams::default(),
            uniforms: vec![],
            textures: vec!["Depth".to_string()],
        },
    )
    .unwrap();
    material.set_texture("Depth", depth_texture);

    loop {
        // Pass 1: render three cubes at different depths into the target.
        // NOTE: tight z_near/z_far on purpose. The default far plane
        // (10000.0) squeezes every depth in this scene to ~0.999, which
        // visualizes as uniform white; with far = 30 the three cubes land
        // at clearly distinct depths.
        set_camera(&Camera3D {
            position: vec3(0., 2., 10.),
            target: vec3(0., 0., 0.),
            up: vec3(0., 1., 0.),
            fovy: 60.0,
            aspect: Some(1.0),
            projection: Projection::Perspective,
            render_target: Some(target.clone()),
            z_near: 1.0,
            z_far: 30.0,
            ..Default::default()
        });
        clear_background(BLACK);
        draw_cube(vec3(-2., 0., 0.), vec3(2., 2., 2.), None, RED);
        draw_cube(vec3(2., 0., -3.), vec3(2., 2., 2.), None, GREEN);
        draw_cube(vec3(0., 0., -6.), vec3(2., 2., 2.), None, BLUE);

        // Pass 2: visualize the depth texture fullscreen.
        set_default_camera();
        clear_background(WHITE);
        gl_use_material(&material);
        draw_texture_ex(
            &target.texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );
        gl_use_default_material();

        next_frame().await;
    }
}
