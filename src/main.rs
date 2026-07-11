use raylib::prelude::*;

fn main() {
    let image_width = 500;
    let image_height = 500;

    let mut new_image = Image::gen_image_color(
        image_width,
        image_height,
        Color::BLACK,
    );

    let vertex_1 = Vector2::new(250.0, 100.0);
    let vertex_2 = Vector2::new(150.0, 350.0);
    let vertex_3 = Vector2::new(350.0, 350.0);

    new_image.draw_triangle(
        vertex_1,
        vertex_2,
        vertex_3,
        Color::GREEN,
    );

    let output_file_name = "green_triangle.png";

    new_image.export_image(output_file_name);

    println!(
        "Imagen guardada correctamente como '{}'",
        output_file_name
    );
}