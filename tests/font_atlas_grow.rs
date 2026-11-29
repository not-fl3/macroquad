use macroquad::prelude::*;

// Text queued before a font atlas grows, in the same frame, must still be
// drawn from the old atlas texture: growing used to delete that texture at
// once, so the queued glyphs were drawn from a deleted texture ("glBindTexture
// called with an already deleted texture" on WebGL, wrong glyphs elsewhere).

// A glyph taller than the default font's first atlas (512 x 512) cannot fit in
// it, so drawing it makes the atlas grow.
const BIG: f32 = 1200.0;

fn draw_frame() -> Vec<u8> {
    clear_background(BLACK);
    draw_text("HELLO", 10.0, 45.0, 48.0, WHITE);
    // new glyph sizes, as an app showing new text would cache them
    for size in (40..=160).step_by(8) {
        draw_text(
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
            0.0,
            280.0,
            size as f32,
            GRAY,
        );
    }
    draw_text("M", 300.0, 600.0, BIG, GRAY);
    let image = get_screen_data();
    // the HELLO area, 200 x 60 at the top left (the image is bottom-up)
    let mut area = vec![];
    for y in 0..60 {
        for x in 0..200 {
            area.push(image.get_pixel(x, image.height as u32 - 1 - y).r);
        }
    }
    area.iter().map(|r| (r * 255.0) as u8).collect()
}

#[macroquad::test]
async fn text_queued_before_atlas_growth() {
    next_frame().await;
    let growing = draw_frame(); // the atlas grows during this frame
    next_frame().await;
    let grown = draw_frame(); // nothing left to cache: the reference
    next_frame().await;

    // The atlas really grew in the first frame: the big glyph is taller
    // than the atlas it started with.
    assert!(
        measure_text("M", None, BIG as u16, 1.0).height > 512.0,
        "the big glyph fits the first atlas, so nothing grew"
    );

    let differ = growing
        .iter()
        .zip(&grown)
        .filter(|(a, b)| a.abs_diff(**b) > 32)
        .count();
    assert_eq!(
        differ, 0,
        "HELLO drawn differently in the frame the atlas grew"
    );
}
