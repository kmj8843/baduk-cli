use crate::error::BadukError;

pub const BOARD_SIZE: usize = 19;

type Positions = Vec<(usize, usize)>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stone {
    Black,
    White,
}

impl Stone {
    pub fn opponent(self) -> Stone {
        match self {
            Stone::Black => Stone::White,
            Stone::White => Stone::Black,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Board {
    pub grid: [[Option<Stone>; BOARD_SIZE]; BOARD_SIZE],
    pub captures_black: u32,
    pub captures_white: u32,
    pub ko_point: Option<(usize, usize)>,
    pub move_count: u32,
    pub consecutive_passes: u8,
}

impl Board {
    pub fn new() -> Self {
        Board {
            grid: [[None; BOARD_SIZE]; BOARD_SIZE],
            captures_black: 0,
            captures_white: 0,
            ko_point: None,
            move_count: 0,
            consecutive_passes: 0,
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<Stone> {
        self.grid[row][col]
    }

    pub fn place_stone(
        &mut self,
        row: usize,
        col: usize,
        stone: Stone,
    ) -> Result<Vec<(usize, usize)>, BadukError> {
        if row >= BOARD_SIZE || col >= BOARD_SIZE {
            return Err(BadukError::InvalidCoordinate(
                "좌표가 바둑판 범위를 벗어났습니다".into(),
            ));
        }

        if self.is_game_over() {
            return Err(BadukError::GameOver("이미 게임이 종료되었습니다".into()));
        }

        if self.grid[row][col].is_some() {
            return Err(BadukError::IllegalMove("이미 돌이 있는 자리입니다".into()));
        }

        if self.ko_point == Some((row, col)) {
            return Err(BadukError::IllegalMove("착수금지: 패(Ko) 규칙 위반".into()));
        }

        self.grid[row][col] = Some(stone);

        let mut checked = [[false; BOARD_SIZE]; BOARD_SIZE];
        let mut captured_groups = Vec::new();

        for (neighbor_row, neighbor_col) in Self::neighbors(row, col) {
            if self.grid[neighbor_row][neighbor_col] != Some(stone.opponent())
                || checked[neighbor_row][neighbor_col]
            {
                continue;
            }

            let (group, liberties) = self.group_and_liberties(neighbor_row, neighbor_col);
            for &(group_row, group_col) in &group {
                checked[group_row][group_col] = true;
            }

            if liberties.is_empty() {
                captured_groups.push(group);
            }
        }

        let mut captured_positions = Vec::new();
        for group in &captured_groups {
            captured_positions.extend(group.iter().copied());
        }

        self.remove_group(&captured_positions);

        if captured_positions.is_empty() {
            let (_, liberties) = self.group_and_liberties(row, col);
            if liberties.is_empty() {
                self.grid[row][col] = None;
                return Err(BadukError::IllegalMove(
                    "착수금지: 자충수(Suicide)입니다".into(),
                ));
            }
        }

        if captured_positions.len() == 1 {
            let (group, liberties) = self.group_and_liberties(row, col);
            if group.len() == 1 && liberties.len() == 1 {
                self.ko_point = Some(captured_positions[0]);
            } else {
                self.ko_point = None;
            }
        } else {
            self.ko_point = None;
        }

        match stone {
            Stone::Black => self.captures_black += captured_positions.len() as u32,
            Stone::White => self.captures_white += captured_positions.len() as u32,
        }

        self.move_count += 1;
        self.consecutive_passes = 0;

        Ok(captured_positions)
    }

    pub fn pass(&mut self, _stone: Stone) -> Result<(), BadukError> {
        if self.is_game_over() {
            return Err(BadukError::GameOver("이미 게임이 종료되었습니다".into()));
        }

        self.consecutive_passes += 1;
        self.move_count += 1;
        self.ko_point = None;

        Ok(())
    }

    pub fn is_game_over(&self) -> bool {
        self.consecutive_passes >= 2
    }

    fn neighbors(row: usize, col: usize) -> Vec<(usize, usize)> {
        let mut neighbors = Vec::with_capacity(4);

        if row > 0 {
            neighbors.push((row - 1, col));
        }
        if row + 1 < BOARD_SIZE {
            neighbors.push((row + 1, col));
        }
        if col > 0 {
            neighbors.push((row, col - 1));
        }
        if col + 1 < BOARD_SIZE {
            neighbors.push((row, col + 1));
        }

        neighbors
    }

    fn group_and_liberties(&self, row: usize, col: usize) -> (Positions, Positions) {
        let Some(color) = self.grid[row][col] else {
            return (Vec::new(), Vec::new());
        };

        let mut visited = [[false; BOARD_SIZE]; BOARD_SIZE];
        let mut liberty_seen = [[false; BOARD_SIZE]; BOARD_SIZE];
        let mut stack = vec![(row, col)];
        let mut group = Vec::new();
        let mut liberties = Vec::new();

        visited[row][col] = true;

        while let Some((current_row, current_col)) = stack.pop() {
            group.push((current_row, current_col));

            for (neighbor_row, neighbor_col) in Self::neighbors(current_row, current_col) {
                match self.grid[neighbor_row][neighbor_col] {
                    Some(stone) if stone == color => {
                        if !visited[neighbor_row][neighbor_col] {
                            visited[neighbor_row][neighbor_col] = true;
                            stack.push((neighbor_row, neighbor_col));
                        }
                    }
                    None => {
                        if !liberty_seen[neighbor_row][neighbor_col] {
                            liberty_seen[neighbor_row][neighbor_col] = true;
                            liberties.push((neighbor_row, neighbor_col));
                        }
                    }
                    _ => {}
                }
            }
        }

        (group, liberties)
    }

    fn remove_group(&mut self, group: &[(usize, usize)]) {
        for &(row, col) in group {
            self.grid[row][col] = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_illegal_move(result: Result<Vec<(usize, usize)>, BadukError>, message: &str) {
        match result {
            Err(BadukError::IllegalMove(actual)) => assert_eq!(actual, message),
            other => panic!("expected IllegalMove({message}), got {other:?}"),
        }
    }

    fn assert_invalid_coordinate(result: Result<Vec<(usize, usize)>, BadukError>, message: &str) {
        match result {
            Err(BadukError::InvalidCoordinate(actual)) => assert_eq!(actual, message),
            other => panic!("expected InvalidCoordinate({message}), got {other:?}"),
        }
    }

    fn assert_game_over_error<T>(result: Result<T, BadukError>, message: &str)
    where
        T: std::fmt::Debug,
    {
        match result {
            Err(BadukError::GameOver(actual)) => assert_eq!(actual, message),
            other => panic!("expected GameOver({message}), got {other:?}"),
        }
    }

    #[test]
    fn test_new_board_empty() {
        let board = Board::new();

        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                assert_eq!(board.grid[row][col], None);
            }
        }
    }

    #[test]
    fn test_get() {
        let mut board = Board::new();
        board.grid[3][4] = Some(Stone::Black);

        assert_eq!(board.get(3, 4), Some(Stone::Black));
        assert_eq!(board.get(0, 0), None);
    }

    #[test]
    fn test_place_stone_basic() {
        let mut board = Board::new();

        let captured = board.place_stone(15, 3, Stone::Black).unwrap();

        assert!(captured.is_empty());
        assert_eq!(board.get(15, 3), Some(Stone::Black));
    }

    #[test]
    fn test_place_stone_occupied() {
        let mut board = Board::new();
        board.place_stone(15, 3, Stone::Black).unwrap();

        assert_illegal_move(
            board.place_stone(15, 3, Stone::White),
            "이미 돌이 있는 자리입니다",
        );
    }

    #[test]
    fn test_place_stone_out_of_bounds() {
        let mut board = Board::new();

        assert_invalid_coordinate(
            board.place_stone(19, 0, Stone::Black),
            "좌표가 바둑판 범위를 벗어났습니다",
        );
        assert_invalid_coordinate(
            board.place_stone(0, 19, Stone::Black),
            "좌표가 바둑판 범위를 벗어났습니다",
        );
    }

    #[test]
    fn test_capture_single_stone() {
        let mut board = Board::new();
        board.grid[10][10] = Some(Stone::White);
        board.grid[9][10] = Some(Stone::Black);
        board.grid[11][10] = Some(Stone::Black);
        board.grid[10][9] = Some(Stone::Black);

        let captured = board.place_stone(10, 11, Stone::Black).unwrap();

        assert_eq!(captured, vec![(10, 10)]);
        assert_eq!(board.get(10, 10), None);
    }

    #[test]
    fn test_capture_group() {
        let mut board = Board::new();
        board.grid[10][10] = Some(Stone::White);
        board.grid[10][11] = Some(Stone::White);
        board.grid[9][10] = Some(Stone::Black);
        board.grid[9][11] = Some(Stone::Black);
        board.grid[11][10] = Some(Stone::Black);
        board.grid[11][11] = Some(Stone::Black);
        board.grid[10][9] = Some(Stone::Black);

        let mut captured = board.place_stone(10, 12, Stone::Black).unwrap();
        captured.sort_unstable();

        assert_eq!(captured, vec![(10, 10), (10, 11)]);
        assert_eq!(board.get(10, 10), None);
        assert_eq!(board.get(10, 11), None);
    }

    #[test]
    fn test_capture_corner() {
        let mut board = Board::new();
        board.grid[0][0] = Some(Stone::White);
        board.grid[1][0] = Some(Stone::Black);

        let captured = board.place_stone(0, 1, Stone::Black).unwrap();

        assert_eq!(captured, vec![(0, 0)]);
        assert_eq!(board.get(0, 0), None);
    }

    #[test]
    fn test_suicide_prevented() {
        let mut board = Board::new();
        board.grid[9][10] = Some(Stone::Black);
        board.grid[11][10] = Some(Stone::Black);
        board.grid[10][9] = Some(Stone::Black);
        board.grid[10][11] = Some(Stone::Black);

        assert_illegal_move(
            board.place_stone(10, 10, Stone::White),
            "착수금지: 자충수(Suicide)입니다",
        );
    }

    #[test]
    fn test_suicide_with_capture_allowed() {
        let mut board = Board::new();
        board.grid[0][0] = Some(Stone::White);
        board.grid[0][2] = Some(Stone::White);
        board.grid[0][1] = Some(Stone::Black);
        board.grid[1][0] = Some(Stone::Black);
        board.grid[1][2] = Some(Stone::Black);
        board.grid[2][1] = Some(Stone::Black);

        let captured = board.place_stone(1, 1, Stone::White).unwrap();

        assert_eq!(captured, vec![(0, 1)]);
        assert_eq!(board.get(0, 1), None);
        assert_eq!(board.get(1, 1), Some(Stone::White));
    }

    #[test]
    fn test_ko_detection() {
        let mut board = Board::new();
        board.grid[0][1] = Some(Stone::White);
        board.grid[2][1] = Some(Stone::White);
        board.grid[1][0] = Some(Stone::White);
        board.grid[1][2] = Some(Stone::White);
        board.grid[0][2] = Some(Stone::Black);
        board.grid[2][2] = Some(Stone::Black);
        board.grid[1][3] = Some(Stone::Black);

        let captured = board.place_stone(1, 1, Stone::Black).unwrap();

        assert_eq!(captured, vec![(1, 2)]);
        assert_eq!(board.ko_point, Some((1, 2)));
        assert_illegal_move(
            board.place_stone(1, 2, Stone::White),
            "착수금지: 패(Ko) 규칙 위반",
        );
    }

    #[test]
    fn test_ko_clears_on_different_move() {
        let mut board = Board::new();
        board.grid[0][1] = Some(Stone::White);
        board.grid[2][1] = Some(Stone::White);
        board.grid[1][0] = Some(Stone::White);
        board.grid[1][2] = Some(Stone::White);
        board.grid[0][2] = Some(Stone::Black);
        board.grid[2][2] = Some(Stone::Black);
        board.grid[1][3] = Some(Stone::Black);

        board.place_stone(1, 1, Stone::Black).unwrap();
        assert_eq!(board.ko_point, Some((1, 2)));

        board.place_stone(5, 5, Stone::White).unwrap();
        assert_eq!(board.ko_point, None);
    }

    #[test]
    fn test_pass() {
        let mut board = Board::new();
        board.pass(Stone::Black).unwrap();

        assert_eq!(board.consecutive_passes, 1);
        assert_eq!(board.move_count, 1);
    }

    #[test]
    fn test_game_over_after_two_passes() {
        let mut board = Board::new();
        board.pass(Stone::Black).unwrap();
        board.pass(Stone::White).unwrap();

        assert!(board.is_game_over());
    }

    #[test]
    fn test_place_after_game_over() {
        let mut board = Board::new();
        board.pass(Stone::Black).unwrap();
        board.pass(Stone::White).unwrap();

        assert_game_over_error(
            board.place_stone(3, 3, Stone::Black),
            "이미 게임이 종료되었습니다",
        );
    }
}
