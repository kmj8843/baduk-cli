use std::fs;
use std::path::Path;

use sgf_parse::go::{parse, Move, Point, Prop};
use sgf_parse::{SgfNode, SimpleText};

use crate::board::{Board, Stone, BOARD_SIZE};
use crate::error::BadukError;

pub fn coord_to_sgf(col: usize, row: usize) -> Result<(u8, u8), BadukError> {
    if row >= BOARD_SIZE || col >= BOARD_SIZE {
        return Err(BadukError::InvalidCoordinate(format!(
            "({row}, {col}) — 바둑판 범위를 벗어났습니다"
        )));
    }

    Ok((col as u8, row as u8))
}

pub fn sgf_to_coord(x: u8, y: u8) -> (usize, usize) {
    (y as usize, x as usize)
}

pub fn parse_user_coord(input: &str) -> Result<(usize, usize), BadukError> {
    let trimmed = input.trim();
    let err = || BadukError::InvalidCoordinate(format!("'{input}' — 올바른 형식: A1~S19"));

    if trimmed.len() < 2 {
        return Err(err());
    }

    let mut chars = trimmed.chars();
    let col_char = chars.next().ok_or_else(err)?.to_ascii_uppercase();
    if !(('A'..='S').contains(&col_char)) {
        return Err(err());
    }

    let row_value: usize = chars.as_str().parse().map_err(|_| err())?;
    if !(1..=BOARD_SIZE).contains(&row_value) {
        return Err(err());
    }

    let col = (col_char as u8 - b'A') as usize;
    let row = BOARD_SIZE - row_value;
    Ok((row, col))
}

pub fn coord_to_user(row: usize, col: usize) -> String {
    let col_char = (b'A' + col as u8) as char;
    let user_row = BOARD_SIZE - row;
    format!("{col_char}{user_row}")
}

pub fn load_game(path: &Path) -> Result<(SgfNode<Prop>, Board), BadukError> {
    if !path.exists() {
        return Ok((default_root(), Board::new()));
    }

    let sgf = fs::read_to_string(path)?;
    let mut collection = parse(&sgf)?;
    let root = collection
        .drain(..)
        .next()
        .ok_or_else(|| BadukError::SgfError("SGF에 게임 트리가 없습니다".to_string()))?;

    let mut board = Board::new();
    for node in root.main_variation() {
        match node.get_move() {
            Some(Prop::B(Move::Move(point))) => replay_move(&mut board, Stone::Black, *point)?,
            Some(Prop::W(Move::Move(point))) => replay_move(&mut board, Stone::White, *point)?,
            Some(Prop::B(Move::Pass)) => board.pass(Stone::Black)?,
            Some(Prop::W(Move::Pass)) => board.pass(Stone::White)?,
            _ => {}
        }
    }

    Ok((root, board))
}

pub fn save_game(root: &SgfNode<Prop>, path: &Path) -> Result<(), BadukError> {
    let sgf = root.serialize();
    let contents = if sgf.starts_with('(') {
        sgf
    } else {
        format!("({sgf})")
    };
    fs::write(path, contents)?;
    Ok(())
}

pub fn append_move(
    root: &mut SgfNode<Prop>,
    stone: Stone,
    row: usize,
    col: usize,
) -> Result<(), BadukError> {
    let (x, y) = coord_to_sgf(col, row)?;
    let mv = Move::Move(Point { x, y });
    let prop = match stone {
        Stone::Black => Prop::B(mv),
        Stone::White => Prop::W(mv),
    };

    last_main_variation_node_mut(root)
        .children
        .push(SgfNode::new(vec![prop], vec![], false));
    Ok(())
}

pub fn append_pass(root: &mut SgfNode<Prop>, stone: Stone) -> Result<(), BadukError> {
    let prop = match stone {
        Stone::Black => Prop::B(Move::Pass),
        Stone::White => Prop::W(Move::Pass),
    };

    last_main_variation_node_mut(root)
        .children
        .push(SgfNode::new(vec![prop], vec![], false));
    Ok(())
}

pub fn set_result(root: &mut SgfNode<Prop>, result: &str) -> Result<(), BadukError> {
    let result_prop = Prop::RE(SimpleText::from(result));

    if let Some(existing) = root
        .properties
        .iter_mut()
        .find(|prop| matches!(prop, Prop::RE(_)))
    {
        *existing = result_prop;
    } else {
        root.properties.push(result_prop);
    }

    Ok(())
}

pub fn undo_last_move(root: &mut SgfNode<Prop>) -> Result<(), BadukError> {
    if remove_last_main_variation_child(root) {
        Ok(())
    } else {
        Err(BadukError::SgfError("되돌릴 수가 없습니다".to_string()))
    }
}

fn default_root() -> SgfNode<Prop> {
    SgfNode::new(
        vec![
            Prop::GM(1),
            Prop::FF(4),
            Prop::CA(SimpleText::from("UTF-8")),
            Prop::SZ((BOARD_SIZE as u8, BOARD_SIZE as u8)),
            Prop::KM(6.5),
        ],
        vec![],
        true,
    )
}

fn replay_move(board: &mut Board, stone: Stone, point: Point) -> Result<(), BadukError> {
    let (row, col) = sgf_to_coord(point.x, point.y);
    if row >= BOARD_SIZE || col >= BOARD_SIZE {
        return Err(BadukError::SgfError(format!(
            "SGF 좌표가 바둑판 범위를 벗어났습니다: ({}, {})",
            point.x, point.y
        )));
    }

    board.place_stone(row, col, stone)?;
    Ok(())
}

fn last_main_variation_node_mut(node: &mut SgfNode<Prop>) -> &mut SgfNode<Prop> {
    if node.children.is_empty() {
        node
    } else {
        last_main_variation_node_mut(&mut node.children[0])
    }
}

fn remove_last_main_variation_child(node: &mut SgfNode<Prop>) -> bool {
    if node.children.is_empty() {
        false
    } else if node.children[0].children.is_empty() {
        node.children.remove(0);
        true
    } else {
        remove_last_main_variation_child(&mut node.children[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_sgf_path(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("baduk-{name}-{unique}.sgf"))
    }

    #[test]
    fn test_parse_user_coord_d4() {
        assert_eq!(parse_user_coord("D4").unwrap(), (15, 3));
    }

    #[test]
    fn test_parse_user_coord_q16() {
        assert_eq!(parse_user_coord("Q16").unwrap(), (3, 16));
    }

    #[test]
    fn test_parse_user_coord_a19() {
        assert_eq!(parse_user_coord("A19").unwrap(), (0, 0));
    }

    #[test]
    fn test_parse_user_coord_s1() {
        assert_eq!(parse_user_coord("S1").unwrap(), (18, 18));
    }

    #[test]
    fn test_parse_user_coord_case_insensitive() {
        assert_eq!(parse_user_coord("d4").unwrap(), (15, 3));
    }

    #[test]
    fn test_parse_user_coord_invalid() {
        assert!(parse_user_coord("Z4").is_err());
        assert!(parse_user_coord("A0").is_err());
        assert!(parse_user_coord("A20").is_err());
    }

    #[test]
    fn test_coord_to_user() {
        assert_eq!(coord_to_user(15, 3), "D4");
    }

    #[test]
    fn test_sgf_round_trip() {
        let (x, y) = coord_to_sgf(3, 15).unwrap();
        assert_eq!(sgf_to_coord(x, y), (15, 3));
    }

    #[test]
    fn test_load_new_game() {
        let path = temp_sgf_path("new-game");
        let _ = fs::remove_file(&path);

        let (root, board) = load_game(&path).unwrap();

        assert!(root.is_root);
        assert!(matches!(root.get_property("GM"), Some(Prop::GM(1))));
        assert!(matches!(root.get_property("FF"), Some(Prop::FF(4))));
        assert!(matches!(root.get_property("SZ"), Some(Prop::SZ((19, 19)))));
        assert!(
            matches!(root.get_property("KM"), Some(Prop::KM(km)) if (*km - 6.5).abs() < f64::EPSILON)
        );
        assert_eq!(board.move_count, 0);
    }

    #[test]
    fn test_append_and_save() {
        let path = temp_sgf_path("append-save");
        let _ = fs::remove_file(&path);

        let (mut root, _) = load_game(&path).unwrap();
        append_move(&mut root, Stone::Black, 15, 3).unwrap();
        save_game(&root, &path).unwrap();

        let saved = fs::read_to_string(&path).unwrap();
        let parsed = parse(&saved).unwrap();
        let reloaded = &parsed[0];
        let moves: Vec<_> = reloaded
            .main_variation()
            .filter_map(|node| node.get_move().cloned())
            .collect();

        assert_eq!(moves, vec![Prop::B(Move::Move(Point { x: 3, y: 15 }))]);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_undo() {
        let mut root = default_root();
        append_move(&mut root, Stone::Black, 15, 3).unwrap();
        append_move(&mut root, Stone::White, 3, 16).unwrap();

        undo_last_move(&mut root).unwrap();

        let moves: Vec<_> = root
            .main_variation()
            .filter_map(|node| node.get_move().cloned())
            .collect();
        assert_eq!(moves, vec![Prop::B(Move::Move(Point { x: 3, y: 15 }))]);
    }
}
