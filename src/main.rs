use cairo::{Context, Format, ImageSurface};
use std::fs::File;
use std::process::Command;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Cinebox library image se output nikalna
    let output = Command::new("docker")
        .args(["run", "--rm", "xdigi785/cinebox-library:latest"])
        .output()?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Cinebox library run failed: {}", err).into());
    }

    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let display_text = if text.is_empty() {
        "(empty output)".to_string()
    } else {
        text
    };

    // 2. Cairo surface (800x300) banakar text render karna
    let width = 800;
    let height = 300;
    let surface = ImageSurface::create(Format::ARgb32, width, height)?;
    let ctx = Context::new(&surface)?;

    // Dark background
    ctx.set_source_rgb(0.08, 0.09, 0.12);
    ctx.paint()?;

    // Border / header accent
    ctx.set_source_rgb(0.20, 0.70, 0.95);
    ctx.set_line_width(4.0);
    ctx.rectangle(16.0, 16.0, (width - 32) as f64, (height - 32) as f64);
    ctx.stroke()?;

    // Label
    ctx.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    ctx.set_font_size(18.0);
    ctx.set_source_rgb(0.65, 0.75, 0.85);
    ctx.move_to(40.0, 62.0);
    ctx.show_text("CineBox Library Output:")?;

    // Main output text
    ctx.set_font_size(32.0);
    ctx.set_source_rgb(1.0, 1.0, 1.0);
    ctx.move_to(40.0, 145.0);
    ctx.show_text(&display_text)?;

    // 3. PNG file mein write karna
    let mut file = File::create("output.png")?;
    surface.write_to_png(&mut file)?;

    println!("Saved output.png with text: {}", display_text);
    Ok(())
}
