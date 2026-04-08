use crate::board::{Board, Stone, BOARD_SIZE};
use std::collections::VecDeque;

const KOMI: f64 = 6.5;

pub struct ScoreResult {
    pub black_territory: u32,
    pub white_territory: u32,
    pub black_stones: u32,
    pub white_stones: u32,
    pub black_captures: u32,
    pub white_captures: u32,
    pub komi: f64,
    pub black_total: f64,
    pub white_total: f64,
    pub winner: String,
}

pub fn calculate_score(board: &Board, dead_stones: &[(usize, usize)]) -> ScoreResult {
    let mut grid = board.grid;
    let mut black_captures = board.captures_black;
    let mut white_captures = board.captures_white;

    for &(row, col) in dead_stones {
        if row < BOARD_SIZE && col < BOARD_SIZE {
            match grid[row][col] {
                Some(Stone::Black) => white_captures += 1,
                Some(Stone::White) => black_captures += 1,
                None => {}
            }
            grid[row][col] = None;
        }
    }

    let (black_stones, white_stones) = count_stones(&grid);
    let (black_territory, white_territory) = flood_fill_territory(&grid);

    let black_total = (black_territory + black_captures) as f64;
    let white_total = (white_territory + white_captures) as f64 + KOMI;
    let winner = if black_total > white_total {
        format!("B+{:.1}", black_total - white_total)
    } else {
        format!("W+{:.1}", white_total - black_total)
    };

    ScoreResult {
        black_territory,
        white_territory,
        black_stones,
        white_stones,
        black_captures,
        white_captures,
        komi: KOMI,
        black_total,
        white_total,
        winner,
    }
}

pub fn estimate_territory(board: &Board) -> (u32, u32) {
    flood_fill_territory(&board.grid)
}

pub fn format_score(result: &ScoreResult) -> String {
    format!(
        "=== 최종 결과 ===\n흑: 집 {} + 잡은 돌 {} = {:.1}\n백: 집 {} + 잡은 돌 {} + 덤 {:.1} = {:.1}\n결과: {}",
        result.black_territory,
        result.black_captures,
        result.black_total,
        result.white_territory,
        result.white_captures,
        result.komi,
        result.white_total,
        result.winner,
    )
}

pub fn format_estimate(board: &Board) -> String {
    let (black_territory, white_territory) = estimate_territory(board);
    format!("=== 형세 판단 ===\n흑 예상 집: {black_territory}\n백 예상 집: {white_territory} (+ 덤 {KOMI:.1})")
}

fn count_stones(grid: &[[Option<Stone>; BOARD_SIZE]; BOARD_SIZE]) -> (u32, u32) {
    let mut black = 0;
    let mut white = 0;

    for row in grid {
        for cell in row {
            match cell {
                Some(Stone::Black) => black += 1,
                Some(Stone::White) => white += 1,
                None => {}
            }
        }
    }

    (black, white)
}

fn flood_fill_territory(grid: &[[Option<Stone>; BOARD_SIZE]; BOARD_SIZE]) -> (u32, u32) {
    let mut visited = [[false; BOARD_SIZE]; BOARD_SIZE];
    let mut black_territory = 0;
    let mut white_territory = 0;

    for row in 0..BOARD_SIZE {
        for col in 0..BOARD_SIZE {
            if visited[row][col] || grid[row][col].is_some() {
                continue;
            }

            let mut queue = VecDeque::from([(row, col)]);
            let mut region_size = 0;
            let mut borders_black = false;
            let mut borders_white = false;
            visited[row][col] = true;

            while let Some((current_row, current_col)) = queue.pop_front() {
                region_size += 1;

                for (next_row, next_col) in neighbors(current_row, current_col) {
                    match grid[next_row][next_col] {
                        Some(Stone::Black) => borders_black = true,
                        Some(Stone::White) => borders_white = true,
                        None if !visited[next_row][next_col] => {
                            visited[next_row][next_col] = true;
                            queue.push_back((next_row, next_col));
                        }
                        None => {}
                    }
                }
            }

            match (borders_black, borders_white) {
                (true, false) => black_territory += region_size,
                (false, true) => white_territory += region_size,
                _ => {}
            }
        }
    }

    (black_territory, white_territory)
}

fn neighbors(row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
    let up = row.checked_sub(1).map(|r| (r, col));
    let left = col.checked_sub(1).map(|c| (row, c));
    let down = (row + 1 < BOARD_SIZE).then_some((row + 1, col));
    let right = (col + 1 < BOARD_SIZE).then_some((row, col + 1));

    [up, down, left, right].into_iter().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board_with_stones(stones: &[((usize, usize), Stone)]) -> Board {
        let mut board = Board::new();
        for &((row, col), stone) in stones {
            board.grid[row][col] = Some(stone);
        }
        board
    }

    #[test]
    fn test_empty_board_score() {
        let board = Board::new();

        let result = calculate_score(&board, &[]);

        assert_eq!(result.black_territory, 0);
        assert_eq!(result.white_territory, 0);
        assert_eq!(result.black_captures, 0);
        assert_eq!(result.white_captures, 0);
        assert_eq!(result.black_total, 0.0);
        assert_eq!(result.white_total, 6.5);
        assert_eq!(result.winner, "W+6.5");
    }

    #[test]
    fn test_simple_territory() {
        let board = board_with_stones(&[
            ((4, 5), Stone::Black),
            ((5, 4), Stone::Black),
            ((5, 6), Stone::Black),
            ((6, 5), Stone::Black),
            ((12, 13), Stone::White),
            ((13, 12), Stone::White),
            ((13, 14), Stone::White),
            ((14, 13), Stone::White),
        ]);

        let result = calculate_score(&board, &[]);

        assert_eq!(result.black_territory, 1);
        assert_eq!(result.white_territory, 1);
        assert_eq!(result.black_captures, 0);
        assert_eq!(result.white_captures, 0);
    }

    #[test]
    fn test_dead_stone_removal() {
        let board = board_with_stones(&[
            ((4, 5), Stone::Black),
            ((5, 4), Stone::Black),
            ((5, 6), Stone::Black),
            ((6, 5), Stone::Black),
            ((5, 5), Stone::White),
            ((12, 12), Stone::White),
        ]);

        let without_removal = calculate_score(&board, &[]);
        let with_removal = calculate_score(&board, &[(5, 5)]);

        assert_eq!(without_removal.black_territory, 0);
        assert_eq!(with_removal.black_territory, 1);
        assert_eq!(with_removal.black_captures, 1);
    }

    #[test]
    fn test_format_score() {
        let result = ScoreResult {
            black_territory: 40,
            white_territory: 35,
            black_stones: 20,
            white_stones: 18,
            black_captures: 5,
            white_captures: 3,
            komi: 6.5,
            black_total: 45.0,
            white_total: 44.5,
            winner: "B+0.5".to_string(),
        };

        assert_eq!(
            format_score(&result),
            "=== 최종 결과 ===\n흑: 집 40 + 잡은 돌 5 = 45.0\n백: 집 35 + 잡은 돌 3 + 덤 6.5 = 44.5\n결과: B+0.5"
        );
    }

    #[test]
    fn test_estimate_territory() {
        let board = board_with_stones(&[
            ((4, 5), Stone::Black),
            ((5, 4), Stone::Black),
            ((5, 6), Stone::Black),
            ((6, 5), Stone::Black),
            ((12, 12), Stone::White),
        ]);

        assert_eq!(estimate_territory(&board), (1, 0));
        assert_eq!(
            format_estimate(&board),
            "=== 형세 판단 ===\n흑 예상 집: 1\n백 예상 집: 0 (+ 덤 6.5)"
        );
    }

    #[test]
    fn test_neutral_territory() {
        let board = board_with_stones(&[
            ((0, 1), Stone::Black),
            ((1, 0), Stone::White),
            ((1, 2), Stone::Black),
            ((2, 1), Stone::White),
        ]);

        let result = calculate_score(&board, &[]);

        assert_eq!(result.black_territory, 0);
        assert_eq!(result.white_territory, 0);
    }
}
