use macroquad::prelude::*;

use crate::board::{Board, Resource};

const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 800;

const OFFSET_X: f32 = SCREEN_WIDTH as f32 / 2.0 - 100.0;
const OFFSET_Y: f32 = SCREEN_HEIGHT as f32 / 2.0 - 100.0;
const RADIUS: f32 = 60.0;
const BORDER_WIDTH: f32 = 10.0;

pub fn conf() -> Conf {
    Conf {
        window_title: "Catan".to_owned(),
        window_width: SCREEN_WIDTH,
        window_height: SCREEN_HEIGHT,
        fullscreen: false,
        ..Default::default()
    }
}




pub async fn render(board: &Board) {
    let mut font = load_ttf_font("/System/Library/Fonts/Supplemental/Cochin.ttc")
        .await
        .unwrap();
    font.set_filter(FilterMode::Nearest);

    clear_background(BLUE);

    let offsets = [0.0, -0.9*RADIUS, -1.8*RADIUS, -0.9*RADIUS, 0.0];
    let xs = [3, 4, 5, 4, 3];
    for y in 0..5 {
        for x in 0..xs[y] {
            let face = board.faces.get(&(x as u8,y as u8)).expect("Rendering tile outside board?!");
            let face_color = match face.resource_type {
                Some(Resource::Wood) => DARKGREEN,
                Some(Resource::Brick) => ORANGE,
                Some(Resource::Sheep) => GREEN,
                Some(Resource::Ore) => GRAY,
                Some(Resource::Wheat) => YELLOW,
                None => Color::from_hex(0xc2a042),
            };

            let xx = OFFSET_X + x as f32* RADIUS*1.8 + offsets[y];
            let yy = OFFSET_Y + y as f32*RADIUS*1.5;
            draw_hexagon(xx, yy, 
                RADIUS+BORDER_WIDTH, 0.0, true, 
                BLACK, BEIGE);

            draw_hexagon(xx, yy, 
                         RADIUS, 0.0, true, 
                         BEIGE, face_color);

            if face.roll == 7 {
                continue;
            }

            draw_rectangle(xx - 20.0, yy - 10.0, 40.0, 40.0, Color::from_hex(0xe8e2d1));
            draw_rectangle_lines(xx - 20.0, yy - 10.0, 40.0, 40.0, 2.0, BLACK);

            let text = &face.roll.to_string();
            let text_color = if face.roll == 6 || face.roll == 8 { RED } else { BLACK };
            let text_params: TextParams<'_> = TextParams { color: text_color, font_size: 36, font: Some(&font), ..Default::default() };
            
            let center = get_text_center(text, text_params.font, text_params.font_size, text_params.font_scale, text_params.rotation);
            draw_text_ex(text, xx-center.x, yy-center.y+5.0, text_params);

            let dots = match face.roll {
                2 | 12 => ".",
                3 | 11 => "..",
                4 | 10 => "...",
                5 | 9 => "....",
                6 | 8 => ".....",
                7 => "", 
                _ => unreachable!("Invalid roll count!"),
            };

            let text_params: TextParams<'_> = TextParams { color: text_color, font_size: 28, font: Some(&font), ..Default::default() };
            let center = get_text_center(dots, text_params.font, text_params.font_size, text_params.font_scale, text_params.rotation);
            draw_text_ex(dots, xx-center.x, yy-center.y+22.0, text_params);

        }
    } // end tile render
    for e in &board.edges {
        if e.1.road.is_some() {
            
        }
    }

    next_frame().await;
}