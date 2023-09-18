use std::collections::HashMap;

use macroquad::prelude::*;

use crate::board::{Board, HarborResource, Resource, SettlementType};
use crate::face::Face;
use crate::game::PlayerColor;
use crate::generation::HARBOR_LOCATIONS;

//const SQ3: f64 = 1.732_050_807_57
const SQ3: f32 = 1.732_050_8;

const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 800;

const HEX_RADIUS: f32 = 70.0;
const HEX_WIDTH: f32 = SQ3 / 2.0 * HEX_RADIUS;
const HEX_HEIGHT: f32 = 0.75 * HEX_RADIUS;
const HEX_BORDER_WIDTH: f32 = 10.0;

const OFFSET_X: f32 = SCREEN_WIDTH as f32 / 2.0 - HEX_WIDTH * 2.0;
const OFFSET_Y: f32 = SCREEN_HEIGHT as f32 / 2.0 - HEX_HEIGHT * 4.0;

const VILLAGE_WIDTH: f32 = 15.0;
const CITY_WIDTH: f32 = 15.0;

const ROAD_WIDTH: f32 = 10.0;
const BANDIT_RADIUS: f32 = 15.0;

const DICE_LOCATION_X: f32 = 50.0;
const DICE_LOCATION_Y: f32 = SCREEN_HEIGHT as f32 - 100.0;
const DICE_WIDTH: f32 = 60.0;

const HARBOR_WIDTH: f32 = 40.0;

const HARBOR_OFFSETS: [(f32, f32); 9] = [
    (-HEX_WIDTH + HARBOR_WIDTH / 2.0, -HEX_HEIGHT),
    (0.0, -HEX_HEIGHT),
    (0.0, -HEX_HEIGHT),
    (HEX_WIDTH - HARBOR_WIDTH, -HARBOR_WIDTH / 2.0),
    (0.0, 0.0),
    (0.0, HEX_HEIGHT - HARBOR_WIDTH),
    (-HEX_WIDTH + HARBOR_WIDTH / 2.0, HEX_HEIGHT - HARBOR_WIDTH),
    (-HEX_WIDTH, -HARBOR_WIDTH / 2.0),
    (-HEX_WIDTH, -HARBOR_WIDTH / 2.0),
];

pub fn conf() -> Conf {
    Conf {
        window_title: "Catan".to_owned(),
        window_width: SCREEN_WIDTH,
        window_height: SCREEN_HEIGHT,
        fullscreen: false,
        ..Default::default()
    }
}

pub struct Renderer {
    faces_pos: HashMap<(u8, u8), (f32, f32)>,
    nodes_pos: HashMap<(u8, u8), (f32, f32)>,
    font: Option<Font>,
}

impl Renderer {
    pub fn new(board: &Board) -> Self {
        let mut faces_pos = HashMap::new();
        let mut nodes_pos = HashMap::new();

        let offsets = [0.0, -HEX_WIDTH, -2.0 * HEX_WIDTH, -HEX_WIDTH, 0.0];
        let xs = [3u8, 4, 5, 4, 3];
        for y in 0u8..5 {
            for x in 0..xs[y as usize] {
                board
                    .faces
                    .get(&(x, y))
                    .expect("tried to render face outside of board");

                let xx = OFFSET_X + (x as f32 * 2.0 * HEX_WIDTH) + offsets[y as usize];
                let yy = OFFSET_Y + (y as f32 * 2.0 * HEX_HEIGHT);

                faces_pos.insert((x, y), (xx, yy));
            }
        }

        let xs = [7, 9, 11, 11, 9, 7];
        for y in 0u8..6 {
            for x in 0u8..xs[y as usize] {
                board
                    .nodes
                    .get(&(x, y))
                    .expect("tried to render node outside of board");

                let (xx, yy) = calc_node_pos((x, y));
                nodes_pos.insert((x, y), (xx, yy));
            }
        }

        Self {
            faces_pos,
            nodes_pos,
            font: None,
        }
    }

    pub async fn initialize_font(&mut self) {
        let mut font = load_ttf_font("/System/Library/Fonts/Supplemental/Cochin.ttc")
            .await
            .unwrap();
        font.set_filter(FilterMode::Nearest);
        self.font = Some(font);
    }

    pub async fn render(&self, board: &Board) {
        clear_background(BLUE);

        let xs = [3u8, 4, 5, 4, 3];
        for y in 0u8..5 {
            for x in 0..xs[y as usize] {
                let face = board
                    .faces
                    .get(&(x, y))
                    .expect("Rendering tile outside board?!");
                let face_color = get_tile_color(face);

                let (xx, yy) = *self
                    .faces_pos
                    .get(&(x, y))
                    .expect("Face position not pre-calculated?");
                // background/paths
                draw_hexagon(xx, yy, HEX_RADIUS, 0.0, true, BLACK, BEIGE);

                // face
                draw_hexagon(
                    xx,
                    yy,
                    HEX_RADIUS - HEX_BORDER_WIDTH,
                    0.0,
                    true,
                    BEIGE,
                    face_color,
                );

                if face.bandit {
                    draw_circle(xx, yy - 30.0, BANDIT_RADIUS, DARKGRAY);
                    draw_circle_lines(xx, yy - 30.0, BANDIT_RADIUS, 3.0, BLACK);
                }

                // Do not render dice box if we are a seven
                if face.roll == 7 {
                    continue;
                }

                // Dice box
                draw_rectangle(xx - 20.0, yy - 10.0, 40.0, 40.0, Color::from_hex(0xe8e2d1));
                draw_rectangle_lines(xx - 20.0, yy - 10.0, 40.0, 40.0, 2.0, BLACK);

                // Roll text
                let text = &face.roll.to_string();
                let text_color = if face.roll == 6 || face.roll == 8 {
                    RED
                } else {
                    BLACK
                };
                let text_params: TextParams<'_> = TextParams {
                    color: text_color,
                    font_size: 36,
                    font: Some(self.font.as_ref().unwrap()),
                    ..Default::default()
                };
                let center = get_text_center(
                    text,
                    text_params.font,
                    text_params.font_size,
                    text_params.font_scale,
                    text_params.rotation,
                );

                draw_text_ex(text, xx - center.x, yy - center.y + 5.0, text_params);

                // Roll dots
                let dots = match face.roll {
                    2 | 12 => ".",
                    3 | 11 => "..",
                    4 | 10 => "...",
                    5 | 9 => "....",
                    6 | 8 => ".....",
                    7 => "",
                    _ => unreachable!("Invalid roll count!"),
                };

                let text_params: TextParams<'_> = TextParams {
                    color: text_color,
                    font_size: 28,
                    font: Some(self.font.as_ref().unwrap()),
                    ..Default::default()
                };
                let center = get_text_center(
                    dots,
                    text_params.font,
                    text_params.font_size,
                    text_params.font_scale,
                    text_params.rotation,
                );
                draw_text_ex(dots, xx - center.x, yy - center.y + 22.0, text_params);
            }
        } // end tile render

        // road rendering
        for e in &board.edges {
            if let Some(road) = e.1.road {
                let (n1, n2) = e.0;
                let color = get_player_color(road);
                let (x1, y1) = *self
                    .nodes_pos
                    .get(n1)
                    .expect("node position not pre-calculated?");
                let (x2, y2) = *self
                    .nodes_pos
                    .get(n2)
                    .expect("node position not pre-calculated?");

                draw_line(x1, y1, x2, y2, ROAD_WIDTH, BLACK);
                draw_line(x1, y1, x2, y2, ROAD_WIDTH - 4.0, color);
            }
        }

        // harbor rendering
        for (i, e) in HARBOR_LOCATIONS.iter().enumerate() {
            let (n1, n2) = board.get_edge(e.0, e.1).expect("Harbor not on board?!");
            let resource = board
                .nodes
                .get(&n1)
                .unwrap()
                .harbor
                .expect("No resource in harbor?");

            let (x1, y1) = *self
                .nodes_pos
                .get(&n1)
                .expect("node position not pre-calculated?");
            let (x2, y2) = *self
                .nodes_pos
                .get(&n2)
                .expect("node position not pre-calculated?");

            let (offset_x, offset_y) = HARBOR_OFFSETS[i];
            let rect_pos_x = (x1 + x2) / 2.0 + offset_x;
            let rect_pos_y = (y1 + y2) / 2.0 + offset_y;
            let rect_center_x = rect_pos_x + HARBOR_WIDTH / 2.0;
            let rect_center_y = rect_pos_y + HARBOR_WIDTH / 2.0;

            draw_line(rect_center_x, rect_center_y, x1, y1, ROAD_WIDTH, BROWN);
            draw_line(rect_center_x, rect_center_y, x2, y2, ROAD_WIDTH, BROWN);

            draw_rectangle(rect_pos_x, rect_pos_y, HARBOR_WIDTH, HARBOR_WIDTH, BROWN);
            draw_rectangle_lines(
                rect_pos_x,
                rect_pos_y,
                HARBOR_WIDTH,
                HARBOR_WIDTH,
                2.0,
                BLACK,
            );

            let res_text = match resource {
                HarborResource::Resource(Resource::Wood) => "Wo",
                HarborResource::Resource(Resource::Brick) => "Br",
                HarborResource::Resource(Resource::Sheep) => "Sh",
                HarborResource::Resource(Resource::Ore) => "Or",
                HarborResource::Resource(Resource::Wheat) => "Wh",
                HarborResource::Wildcard => "?",
            };

            let num_text = match resource {
                HarborResource::Resource(_) => "2:1",
                HarborResource::Wildcard => "3:1",
            };

            let text_params: TextParams<'_> = TextParams {
                color: BLACK,
                font_size: 24,
                font: Some(self.font.as_ref().unwrap()),
                ..Default::default()
            };
            let center = get_text_center(
                res_text,
                text_params.font,
                text_params.font_size,
                text_params.font_scale,
                text_params.rotation,
            );
            draw_text_ex(
                res_text,
                rect_center_x - center.x,
                rect_center_y - center.y - 10.0,
                text_params,
            );

            let text_params: TextParams<'_> = TextParams {
                color: BLACK,
                font_size: 18,
                font: Some(self.font.as_ref().unwrap()),
                ..Default::default()
            };
            let center = get_text_center(
                num_text,
                text_params.font,
                text_params.font_size,
                text_params.font_scale,
                text_params.rotation,
            );
            draw_text_ex(
                num_text,
                rect_center_x - center.x,
                rect_center_y - center.y + 8.0,
                text_params,
            );
        }

        // settlement rendering
        let xs = [7, 9, 11, 11, 9, 7];
        for y in 0u8..6 {
            for x in 0u8..xs[y as usize] {
                let node = board
                    .nodes
                    .get(&(x, y))
                    .expect("tried to render node outside of board");
                if node.settlement.is_none() {
                    continue;
                }

                let settlement = node.settlement.as_ref().unwrap();
                let (xx, yy) = *self
                    .nodes_pos
                    .get(&(x, y))
                    .expect("node position not pre-calculated?");
                let color = get_player_color(settlement.player);

                if settlement.settlement_type == SettlementType::Village {
                    let v1 = Vec2::new(xx - VILLAGE_WIDTH, yy - VILLAGE_WIDTH);
                    let v2 = Vec2::new(xx + VILLAGE_WIDTH, yy - VILLAGE_WIDTH);
                    let v3 = Vec2::new(xx, yy + VILLAGE_WIDTH);

                    draw_triangle(v1, v2, v3, color);
                    draw_triangle_lines(v1, v2, v3, 4.0, BLACK);
                } else {
                    draw_rectangle(
                        xx - CITY_WIDTH,
                        yy - CITY_WIDTH,
                        CITY_WIDTH * 2.0,
                        CITY_WIDTH * 2.0,
                        color,
                    );
                    draw_rectangle_lines(
                        xx - CITY_WIDTH,
                        yy - CITY_WIDTH,
                        CITY_WIDTH * 2.0,
                        CITY_WIDTH * 2.0,
                        4.0,
                        BLACK,
                    );
                }
            }
        } // end settlement rendering

        // draw dice
        draw_rectangle(
            DICE_LOCATION_X,
            DICE_LOCATION_Y,
            DICE_WIDTH,
            DICE_WIDTH,
            WHITE,
        );
        draw_rectangle_lines(
            DICE_LOCATION_X,
            DICE_LOCATION_Y,
            DICE_WIDTH,
            DICE_WIDTH,
            2.0,
            BLACK,
        );
        draw_rectangle(
            DICE_LOCATION_X + DICE_WIDTH + 20.0,
            DICE_LOCATION_Y,
            DICE_WIDTH,
            DICE_WIDTH,
            WHITE,
        );
        draw_rectangle_lines(
            DICE_LOCATION_X + DICE_WIDTH + 20.0,
            DICE_LOCATION_Y,
            DICE_WIDTH,
            DICE_WIDTH,
            2.0,
            BLACK,
        );

        let (d1, d2) = board.roll;

        let text_params = TextParams {
            color: BLACK,
            font_size: 36,
            font: Some(self.font.as_ref().unwrap()),
            ..Default::default()
        };
        let text = &d1.to_string();
        let center = get_text_center(
            text,
            text_params.font,
            text_params.font_size,
            text_params.font_scale,
            text_params.rotation,
        );
        draw_text_ex(
            text,
            DICE_LOCATION_X + DICE_WIDTH / 2.0 - center.x,
            DICE_LOCATION_Y + DICE_WIDTH / 2.0 - center.y + 5.0,
            text_params,
        );

        let text_params = TextParams {
            color: BLACK,
            font_size: 36,
            font: Some(self.font.as_ref().unwrap()),
            ..Default::default()
        };
        let text = &d2.to_string();
        let center = get_text_center(
            text,
            text_params.font,
            text_params.font_size,
            text_params.font_scale,
            text_params.rotation,
        );
        draw_text_ex(
            text,
            DICE_LOCATION_X + DICE_WIDTH * 1.5 - center.x + 20.0,
            DICE_LOCATION_Y + DICE_WIDTH / 2.0 - center.y + 5.0,
            text_params,
        );

        next_frame().await;
    }
}

fn calc_node_pos(coordinates: (u8, u8)) -> (f32, f32) {
    let (x, y) = coordinates;

    let mut xx = OFFSET_X - HEX_WIDTH + HEX_WIDTH * x as f32;
    let mut yy = OFFSET_Y - HEX_HEIGHT / 1.5 + 2.0 * HEX_HEIGHT * y as f32;

    if y == 1 || y == 4 {
        xx -= HEX_WIDTH;
    }

    if y == 2 || y == 3 {
        xx -= HEX_WIDTH * 2.0;
    }

    if x % 2 == 1 {
        if y <= 2 {
            yy -= HEX_HEIGHT / SQ3
        } else {
            yy += HEX_HEIGHT / SQ3
        }
    }

    if y > 2 {
        yy -= HEX_HEIGHT / SQ3;
    }

    (xx, yy)
}

fn get_tile_color(face: &Face) -> Color {
    match face.resource_type {
        Some(Resource::Wood) => DARKGREEN,
        Some(Resource::Brick) => Color::from_hex(0xed705a),
        Some(Resource::Sheep) => GREEN,
        Some(Resource::Ore) => GRAY,
        Some(Resource::Wheat) => YELLOW,
        None => Color::from_hex(0xc2a042),
    }
}

fn get_player_color(player: PlayerColor) -> Color {
    match player {
        PlayerColor::Red => RED,
        PlayerColor::Black => BLACK,
        PlayerColor::Blue => DARKBLUE,
        PlayerColor::Green => GREEN,
        PlayerColor::Orange => ORANGE,
        PlayerColor::White => WHITE,
    }
}
