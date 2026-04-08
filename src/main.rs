mod board;
mod display;
mod error;
mod scoring;
mod sgf_adapter;

use std::fs;
use std::path::{Path, PathBuf};

use board::Stone;
use clap::{CommandFactory, Parser};
use error::BadukError;

#[derive(Parser)]
#[command(name = "baduk", about = "바둑 CLI")]
struct Cli {
    #[arg(short, long, default_value = "board.sgf", help = "게임 기록 파일 경로")]
    file: String,

    #[arg(short, long, help = "돌을 놓을 좌표 (예: D4)")]
    play: Option<String>,

    #[arg(short, long, help = "강제로 흑 돌을 놓습니다. (자동 수순 무시)")]
    black: bool,

    #[arg(short, long, help = "강제로 백 돌을 놓습니다. (자동 수순 무시)")]
    white: bool,

    #[arg(long, help = "현 수순에서 패스합니다.")]
    pass: bool,

    #[arg(short, long, help = "현재 바둑판 상태를 표시합니다.")]
    display: bool,

    #[arg(
        long,
        help = "현재까지의 수순과 점수 추정치를 표시합니다. (게임 종료 전에도 사용 가능)"
    )]
    score: bool,

    #[arg(
        long,
        help = "게임을 종료하고 최종 결과를 표시합니다. 양측이 패스해야 합니다."
    )]
    end: bool,

    #[arg(
        long,
        help = "마지막 수를 되돌립니다. 게임이 시작된 후에만 사용할 수 있습니다."
    )]
    undo: bool,

    #[arg(long, help = "새 게임을 시작합니다. 기존 기록은 덮어씁니다.")]
    init: bool,

    #[arg(
        long,
        help = "게임 종료 시 잡은 돌로 표시할 좌표 목록 (예: --dead D4 --dead E5)"
    )]
    dead: Vec<String>,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), BadukError> {
    let cli = Cli::parse();

    if !cli.dead.is_empty() && !cli.end {
        return Err(BadukError::IllegalMove(
            "--dead 는 --end 와 함께 사용해야 합니다.".into(),
        ));
    }

    if cli.black && cli.white {
        return Err(BadukError::IllegalMove(
            "--black 과 --white 는 함께 사용할 수 없습니다".into(),
        ));
    }

    if !has_primary_command(&cli) {
        let mut command = Cli::command();
        command.print_help()?;
        println!();
        return Ok(());
    }

    let path = PathBuf::from(&cli.file);

    if cli.init {
        handle_init(&path)
    } else if let Some(coord) = cli.play.as_deref() {
        handle_play(&path, coord, cli.black, cli.white)
    } else if cli.pass {
        handle_pass(&path)
    } else if cli.undo {
        handle_undo(&path)
    } else if cli.end {
        handle_end(&path, &cli.dead)
    } else if cli.score {
        handle_score(&path)
    } else {
        handle_display(&path)
    }
}

fn has_primary_command(cli: &Cli) -> bool {
    cli.init || cli.play.is_some() || cli.pass || cli.undo || cli.end || cli.score || cli.display
}

fn auto_stone(move_count: u32) -> Stone {
    if move_count % 2 == 0 {
        Stone::Black
    } else {
        Stone::White
    }
}

fn stone_str(stone: Stone) -> &'static str {
    match stone {
        Stone::Black => "B",
        Stone::White => "W",
    }
}

fn handle_init(path: &Path) -> Result<(), BadukError> {
    if path.exists() {
        fs::remove_file(path)?;
    }

    let (root, board) = sgf_adapter::load_game(path)?;
    sgf_adapter::save_game(&root, path)?;

    println!("새 게임을 시작합니다.");
    println!("{}", display::format_display(&board));
    Ok(())
}

fn handle_play(
    path: &Path,
    coord: &str,
    force_black: bool,
    force_white: bool,
) -> Result<(), BadukError> {
    let (mut root, mut board) = sgf_adapter::load_game(path)?;
    let (row, col) = sgf_adapter::parse_user_coord(coord)?;
    let stone = if force_black {
        Stone::Black
    } else if force_white {
        Stone::White
    } else {
        auto_stone(board.move_count)
    };

    board.place_stone(row, col, stone)?;
    sgf_adapter::append_move(&mut root, stone, row, col)?;
    sgf_adapter::save_game(&root, path)?;

    let coord_str = sgf_adapter::coord_to_user(row, col);
    println!(
        "{}",
        display::format_status(&board, stone_str(stone), &coord_str, board.move_count)
    );
    Ok(())
}

fn handle_pass(path: &Path) -> Result<(), BadukError> {
    let (mut root, mut board) = sgf_adapter::load_game(path)?;
    let stone = auto_stone(board.move_count);

    board.pass(stone)?;
    sgf_adapter::append_pass(&mut root, stone)?;
    sgf_adapter::save_game(&root, path)?;

    println!(
        "{}",
        display::format_pass(&board, stone_str(stone), board.move_count)
    );

    if board.consecutive_passes >= 2 {
        println!("게임이 종료되었습니다. --end 로 최종 결과를 확인하세요.");
    }

    Ok(())
}

fn handle_display(path: &Path) -> Result<(), BadukError> {
    let (_, board) = sgf_adapter::load_game(path)?;
    println!("{}", display::format_display(&board));
    Ok(())
}

fn handle_score(path: &Path) -> Result<(), BadukError> {
    let (_, board) = sgf_adapter::load_game(path)?;
    println!("{}", scoring::format_estimate(&board));
    Ok(())
}

fn handle_end(path: &Path, dead_coords: &[String]) -> Result<(), BadukError> {
    let (mut root, board) = sgf_adapter::load_game(path)?;

    if !board.is_game_over() {
        return Err(BadukError::GameOver(
            "게임이 아직 종료되지 않았습니다. 양측이 패스해야 합니다.".into(),
        ));
    }

    let dead_stones = dead_coords
        .iter()
        .map(|coord| sgf_adapter::parse_user_coord(coord))
        .collect::<Result<Vec<_>, _>>()?;

    let result = scoring::calculate_score(&board, &dead_stones);
    sgf_adapter::set_result(&mut root, &result.winner)?;
    sgf_adapter::save_game(&root, path)?;

    println!("{}", scoring::format_score(&result));
    Ok(())
}

fn handle_undo(path: &Path) -> Result<(), BadukError> {
    let (mut root, _) = sgf_adapter::load_game(path)?;
    sgf_adapter::undo_last_move(&mut root)?;
    sgf_adapter::save_game(&root, path)?;

    let (_, board) = sgf_adapter::load_game(path)?;
    println!("되돌리기 완료\n{}", display::format_display(&board));
    Ok(())
}
