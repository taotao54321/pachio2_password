use anyhow::Context as _;
use clap::Parser;

use pachio2_password::{load_from_password, Password};

/// FC『パチ夫くん2』のパスワードをゲーム状態に変換する。
#[derive(Debug, Parser)]
struct Cli {
    /// パスワード (ちょうど 20 文字)。
    password: String,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let password: Password = cli.password.parse().context("cannot parse password")?;

    let state = load_from_password(&password).context("cannot load password")?;

    serde_json::to_writer_pretty(std::io::stdout().lock(), &state)
        .context("cannot serialize game state")?;

    Ok(())
}
