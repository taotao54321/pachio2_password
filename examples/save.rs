use std::path::PathBuf;

use anyhow::Context as _;
use clap::Parser;

use pachio2_password::{save_to_password, GameState};

/// FC『パチ夫くん2』のゲーム状態をパスワードに変換する。
#[derive(Debug, Parser)]
struct Cli {
    /// ゲーム状態を記述した JSON ファイル。
    path_state: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let state = std::fs::read_to_string(&cli.path_state)
        .with_context(|| format!("cannot read '{}'", cli.path_state.display()))?;
    let state: GameState = serde_json::from_str(&state).context("cannot parse game state")?;

    let password = save_to_password(&state);

    println!("{password}");

    Ok(())
}
