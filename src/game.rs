use serde::{Deserialize, Serialize};

use crate::bounded::impl_bounded_uint;

/// パスワードに記録されるゲーム状態 (チェックサムおよび暗号鍵を含む)。
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct GameState {
    /// 得点 (24 ビット)。正規の値は 6 桁 packed BCD。
    pub score: Score,

    /// 持ち玉 (24 ビット)。正規の値は 6 桁 packed BCD。
    pub hand_ball_count: HandBallCount,

    /// 現在の面における打ち止め回数 (8 ビット)。
    pub stage_win_count: u8,

    /// 残機 (4 ビット。プレイ中の自機を含まない)。
    pub life: Life,

    /// 現在の面 (4 ビット)。正規の値は `1..=10`。
    pub stage: Stage,

    /// イベントフラグ bitset (40 ビット)。
    pub event_flags: [u8; 5],

    /// 暗号鍵 (8 ビット)。
    pub key: u8,
}

/// 得点 (24 ビット)。
pub type Score = PackedBcd6;

/// 持ち玉 (24 ビット)。
pub type HandBallCount = PackedBcd6;

/// 残機 (4 ビット。プレイ中の自機を含まない)。
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Life(u8);

impl_bounded_uint!(Life, u8, 15);

/// 現在の面 (4 ビット)。
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Stage(u8);

impl_bounded_uint!(Stage, u8, 15);

/// 6 桁 packed BCD (リトルエンディアン)。
///
/// ただし、実際には各バイトの値に関する制限はない。
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct PackedBcd6 {
    array: [u8; 3],
}

impl PackedBcd6 {
    pub const fn zero() -> Self {
        Self { array: [0; 3] }
    }

    pub const fn new(array: [u8; 3]) -> Self {
        Self { array }
    }

    pub const fn as_array(self) -> [u8; 3] {
        self.array
    }

    /// 正しい packed BCD かどうかを返す。
    pub const fn is_valid(self) -> bool {
        Self::byte_is_valid(self.array[0])
            && Self::byte_is_valid(self.array[1])
            && Self::byte_is_valid(self.array[2])
    }

    const fn byte_is_valid(b: u8) -> bool {
        let tens = b >> 4;
        let ones = b & 0x0F;

        tens <= 9 && ones <= 9
    }
}

impl std::ops::Index<usize> for PackedBcd6 {
    type Output = u8;

    fn index(&self, idx: usize) -> &Self::Output {
        &self.array[idx]
    }
}

impl std::ops::IndexMut<usize> for PackedBcd6 {
    fn index_mut(&mut self, idx: usize) -> &mut Self::Output {
        &mut self.array[idx]
    }
}
