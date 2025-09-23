use crate::game::GameState;
use crate::password::Password;
use crate::savedata::Savedata6;

/// ゲーム状態をパスワードからロードする。
pub fn load_from_password(password: &Password) -> Result<GameState, LoadError> {
    let save6 = Savedata6::from_password(password);
    let save8 = save6.to_savedata8();

    save8.to_game_state()
}

/// ゲーム状態をパスワードからロードする際に発生しうるエラー。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadError {
    pub(crate) check_calc: u8,
    pub(crate) check_hold: u8,
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "password check failed: calc={:#05X}, hold={:#05X}",
            self.check_calc, self.check_hold
        )
    }
}

impl std::error::Error for LoadError {}
