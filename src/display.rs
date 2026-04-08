use crate::board::{Board, Stone, BOARD_SIZE};

const COLUMNS: [char; 19] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
];

const STAR_POINTS: [(usize, usize); 9] = [
    (3, 3),
    (3, 9),
    (3, 15),
    (9, 3),
    (9, 9),
    (9, 15),
    (15, 3),
    (15, 9),
    (15, 15),
];

fn is_star_point(row: usize, col: usize) -> bool {
    STAR_POINTS.contains(&(row, col))
}

pub fn render_board(board: &Board) -> String {
    let mut lines = Vec::with_capacity(BOARD_SIZE + 1);

    let header: String = format!(
        "   {}",
        COLUMNS
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    lines.push(header);

    for row in 0..BOARD_SIZE {
        let row_num = BOARD_SIZE - row;
        let mut cells = Vec::with_capacity(BOARD_SIZE);
        for col in 0..BOARD_SIZE {
            let cell = match board.grid[row][col] {
                Some(Stone::Black) => "●",
                Some(Stone::White) => "○",
                None if is_star_point(row, col) => "+",
                None => ".",
            };
            cells.push(cell);
        }
        lines.push(format!("{row_num:>2} {}", cells.join(" ")));
    }

    lines.join("\n")
}

pub fn format_status(board: &Board, last_color: &str, last_coord: &str, move_num: u32) -> String {
    let board_str = render_board(board);
    format!(
        "OK: {last_color} {last_coord} (수순 #{move_num})\n{board_str}\n\n흑 잡은 돌: {} / 백 잡은 돌: {}",
        board.captures_black, board.captures_white
    )
}

pub fn format_display(board: &Board) -> String {
    let board_str = render_board(board);
    format!(
        "{board_str}\n\n수순: {}\n흑 잡은 돌: {} / 백 잡은 돌: {}",
        board.move_count, board.captures_black, board.captures_white
    )
}

pub fn format_pass(board: &Board, color: &str, move_num: u32) -> String {
    let board_str = render_board(board);
    format!(
        "OK: {color} PASS (수순 #{move_num})\n{board_str}\n\n흑 잡은 돌: {} / 백 잡은 돌: {}",
        board.captures_black, board.captures_white
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_board_header() {
        let board = Board::new();
        let output = render_board(&board);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines[0], "   A B C D E F G H I J K L M N O P Q R S");
    }

    #[test]
    fn test_empty_board_row_numbers() {
        let board = Board::new();
        let output = render_board(&board);
        let lines: Vec<&str> = output.lines().collect();
        assert!(lines[1].starts_with("19 "));
        assert!(lines[19].starts_with(" 1 "));
    }

    #[test]
    fn test_star_points_on_empty_board() {
        let board = Board::new();
        let output = render_board(&board);
        let lines: Vec<&str> = output.lines().collect();

        let row_4 = lines[16]; // row 4 = grid row 15, line index 16 (1-indexed from header)
        assert!(
            row_4.contains("+"),
            "Row 4 should have star points: {row_4}"
        );
    }

    #[test]
    fn test_stone_hides_star_point() {
        let mut board = Board::new();
        // D4 = col 3, row 15 (grid) — this is a star point
        board.grid[15][3] = Some(Stone::Black);
        let output = render_board(&board);
        let lines: Vec<&str> = output.lines().collect();
        let row_4 = lines[16];
        let cells: Vec<&str> = row_4.split_whitespace().collect();
        assert_eq!(cells[4], "●", "D4 should show black stone, got: {cells:?}");
    }

    #[test]
    fn test_board_with_stones() {
        let mut board = Board::new();
        board.grid[0][0] = Some(Stone::Black);
        board.grid[18][18] = Some(Stone::White);
        let output = render_board(&board);
        assert!(output.contains("●"));
        assert!(output.contains("○"));
    }

    #[test]
    fn test_row_alignment() {
        let board = Board::new();
        let output = render_board(&board);
        let lines: Vec<&str> = output.lines().collect();
        let row_1 = lines[19];
        assert!(
            row_1.starts_with(" 1 "),
            "Row 1 should be right-aligned: '{row_1}'"
        );
        let row_19 = lines[1];
        assert!(row_19.starts_with("19 "), "Row 19 alignment: '{row_19}'");
    }

    #[test]
    fn test_format_status() {
        let mut board = Board::new();
        board.grid[15][3] = Some(Stone::Black);
        board.move_count = 1;
        let output = format_status(&board, "B", "D4", 1);
        assert!(output.starts_with("OK: B D4 (수순 #1)"));
        assert!(output.contains("흑 잡은 돌: 0 / 백 잡은 돌: 0"));
    }

    #[test]
    fn test_format_display() {
        let board = Board::new();
        let output = format_display(&board);
        assert!(output.contains("수순: 0"));
    }
}
