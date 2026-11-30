use serde_json::{json, Value};

use crate::{Coord, Game, Board, Battlesnake};

pub fn info() -> Value {
    json!({
        "apiversion": "1",
        "author": "Solking135",
        "color": "#7f00ff",
        "head": "beluga",
        "tail": "bolt",
    })
}

const X_OFFSET: usize = 1;
const Y_OFFSET: usize = 21;
const BOARD_SIZE: usize = Y_OFFSET * Y_OFFSET;
const MOVES: [isize; 4] = [-(X_OFFSET as isize), (X_OFFSET as isize), -(Y_OFFSET as isize), (Y_OFFSET as isize)];
const CHOICES: [&str; 4] = ["left", "right", "down", "up"];
// value_old = 0; // value_new = 255;
/*fn fill(bitboard: mut [u8], seed: &Coord) -> [u8] {
    let mut x: i32 = seed.x;
    let mut y: i32 = seed.y * Y_OFFSET;
    bitboard[x + y] = 255;
    loop {

    }
}*/

pub fn get_move(turn: &u32, game: &Game, board: &Board, you: &Battlesnake) -> Value {
    let mut hazards = [1u8; BOARD_SIZE];
    for y in 1..=(board.height) as usize {
        let i: usize = y * Y_OFFSET;
        for x in 1..=(board.width) as usize {
            hazards[i + x] = 0;
        }
    }
    let snakes: &Vec<Battlesnake> = &board.snakes;
    let snake_count: usize = snakes.len();
    for i in 0..snake_count {
        let length: usize = snakes[i].length;
        let body: &Vec<Coord> = &snakes[i].body;
        for j in 0..length {
            hazards[(body[j].x as usize + 1) + (body[j].y as usize + 1) * Y_OFFSET] = 1;
        }
        let pos: usize = (body[0].x + 1 + (body[0].y + 1) * Y_OFFSET as i32) as usize;
        let head_to_head: u8 = ((snakes[i].id != you.id) && (length >= you.length)) as u8;
        hazards[pos - X_OFFSET] |= head_to_head;
        hazards[pos + X_OFFSET] |= head_to_head;
        hazards[pos - Y_OFFSET] |= head_to_head;
        hazards[pos + Y_OFFSET] |= head_to_head;
    }
    let pos: usize = (you.body[0].x + 1 + (you.body[0].y + 1) * Y_OFFSET as i32) as usize;
    let mut score_best: i32 = i32::MIN;
    let mut direction_best: usize = 0;
    let food: &Vec<Coord> = &board.food;
    for i in 0..4 {
        let next: usize = (pos as isize + MOVES[i]) as usize;
        if hazards[next] == 0 {
            let mobility_imm: i32 = (hazards[next - X_OFFSET] == 0) as i32 + (hazards[next + X_OFFSET] == 0) as i32 + (hazards[next - Y_OFFSET] == 0) as i32 + (hazards[next + Y_OFFSET] == 0) as i32;
            let mut dist_food: i32 = i32::MAX;
            let x: i32 = (next % Y_OFFSET) as i32 - 1;
            let y: i32 = (next / Y_OFFSET) as i32 - 1;
            for f in food {
                let dist = (x - f.x).abs() + (y - f.y).abs();
                dist_food = dist_food.min(dist);
            }
            dist_food *= (dist_food != i32::MAX) as i32;
            // mobility_imm * k + mobility * n - dist_food * m;
            let score: i32 = mobility_imm * 3 - (dist_food << 1);
            let mask: usize = 0usize.wrapping_sub((score > score_best) as usize);
            score_best = (score & mask as i32) | (score_best & !mask as i32);
            direction_best = (i & mask) | (direction_best & !mask);
        }
    }
    json!({ "move": CHOICES[direction_best] })
}