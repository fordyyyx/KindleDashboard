use ab_glyph::{FontRef, PxScale};
use image::{GrayImage, Luma};
use imageproc::{drawing::{draw_filled_rect_mut, draw_text_mut}};
use imageproc::rect::Rect;
mod render;
use render::{WIDTH, HEIGHT};

static FONT_BYTES: &[u8] = include_bytes!("../assets/font.ttf");


fn main() -> anyhow::Result<()> {
    /*
    let preview = std::env::args().any(|a| a == "--preview");
    let weather = if preview { sample_weather() } else { fetch_weather(50.37, -4.14)? };
    render(&weather).save("dashboard.png")?;
    Ok(())
    */

    let mut img = GrayImage::from_pixel(WIDTH, HEIGHT, Luma([255]));

    let font = FontRef::try_from_slice(FONT_BYTES)?;

    draw_text_mut(
        &mut img,
        Luma([0]),
        30,
        50,
        PxScale::from(75.0),
        &font,
        "12 December 2026",
    );

    draw_text_mut(
        &mut img,
        Luma([0]),
        200,
        150,
        PxScale::from(125.0),
        &font,
        "12°C",
    );

    draw_text_mut(
        &mut img,
        Luma([0]),
        40,
        300,
        PxScale::from(60.0),
        &font,
        "Cloudy · Wind 18 km/h"
    );

    draw_filled_rect_mut(
        &mut img,
        Rect::at(30, 400).of_size(WIDTH - 60, 4),
        Luma([0]),
    );

    img.save("dashboard.png");

    Ok(())

}