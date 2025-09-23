use crate::game::GameState;
use crate::password::Password;
use crate::savedata::{Savedata6, Savedata8};

/// ゲーム状態をパスワードにセーブする。
pub fn save_to_password(state: &GameState) -> Password {
    let save8 = Savedata8::from_game_state(state);
    let save6 = Savedata6::from_savedata8(&save8);

    save6.to_password()
}
