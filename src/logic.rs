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

fn fill(reachable: &[u32; 21], x_seed: u32, y_seed: usize, height: usize) -> u32 {
    let mut visited: [u32; 21] = [0u32; 21];
    visited[y_seed] |= 1 << x_seed;
    loop {
        let mut additions: [u32; 21] = [0u32; 21];
        let mut changes: bool = false;
        for y in 1..=height {
            additions[y] = (((visited[y] << 1) | (visited[y] >> 1)) | (visited[y - 1] | visited[y + 1])) & reachable[y] & !visited[y];
            changes |= additions[y] != 0;
        }
        if !changes {
            break;
        }
        for y in 1..=height {
            visited[y] |= additions[y];
        }
    }
    visited.iter().map(|row| row.count_ones()).sum()
}

const DX: [i32; 4] = [-1, 1, 0, 0];
const DY: [isize; 4] = [0, 0, -1, 1];
const CHOICES: [&str; 4] = ["left", "right", "down", "up"];
pub fn get_move(turn: &u32, game: &Game, board: &Board, you: &Battlesnake) -> Value {
    let mut reachable: [u32; 21] = [0u32; 21];
    let row_mask: u32 = (1 << (board.width as u32 + 1)) - 2;
    for y in 1..=(board.height) as usize {
        reachable[y] = row_mask;
    }
    let snakes: &Vec<Battlesnake> = &board.snakes;
    for snake in snakes {
        let body: &Vec<Coord> = &snake.body;
        for segment in body {
            reachable[segment.y as usize + 1] &= !(1 << (segment.x as u32 + 1));
        }
        let x: u32 = body[0].x as u32 + 1;
        let mask: u32 = (((snake.id != you.id) && (snake.length >= you.length)) as u32) << x;
        let y: usize = body[0].y as usize + 1;
        reachable[y] &= !((mask << 1) | (mask >> 1));
        reachable[y - 1] &= !mask;
        reachable[y + 1] &= !mask;
    }
    let x: i32 = you.body[0].x + 1;
    let y: isize = you.body[0].y as isize + 1;
    let mut score_best: i32 = i32::MIN;
    let mut direction_best: usize = 0;
    let food: &Vec<Coord> = &board.food;
    for i in 0..4 {
        let x_next: u32 = (x + DX[i]) as u32;
        let y_next: usize = (y + DY[i]) as usize;
        if (reachable[y_next] >> x_next) & 1 != 0 {
            let mobility_imm: i32 = (((reachable[y_next] >> (x_next - 1)) & 1) + ((reachable[y_next] >> (x_next + 1)) & 1) + ((reachable[y_next - 1] >> x_next) & 1) + ((reachable[y_next + 1] >> x_next) & 1)) as i32;
            let mobility: i32 = fill(&reachable, x_next, y_next, board.height as usize) as i32;
            let mut dist_food: i32 = i32::MAX;
            let x_next: i32 = x_next as i32 - 1;
            let y_next: i32 = y_next as i32 - 1;
            for f in food {
                let dist = (x_next - f.x).abs() + (y_next - f.y).abs();
                dist_food = dist_food.min(dist);
            }
            dist_food *= (dist_food != i32::MAX) as i32;
            // mobility_imm * k + mobility * n - dist_food * m;
            let score: i32 = mobility_imm * 3 + (mobility >> 1) - (dist_food << 2);
            let mask: usize = 0usize.wrapping_sub((score > score_best) as usize);
            score_best = (score & mask as i32) | (score_best & !mask as i32);
            direction_best = (i & mask) | (direction_best & !mask);
        }
    }
    json!({ "move": CHOICES[direction_best] })
}