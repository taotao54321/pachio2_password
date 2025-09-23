use bitvec::{array::BitArray, field::BitField as _, order::Msb0, slice::BitSlice};

use crate::game::{GameState, HandBallCount, Life, Score, Stage};
use crate::load::LoadError;
use crate::password::{Password, PasswordChar};

/// 8-bit 形式セーブデータ。
pub(crate) struct Savedata8 {
    bytes: [u8; 15],
}

impl Savedata8 {
    pub fn bytes(&self) -> [u8; 15] {
        self.bytes
    }

    pub fn from_game_state(state: &GameState) -> Self {
        let mut bytes = [0; 15];

        bytes[0..][..3].copy_from_slice(&state.score.as_array());
        bytes[3..][..3].copy_from_slice(&state.hand_ball_count.as_array());
        bytes[6] = state.stage_win_count;
        bytes[7] = state.life.get() | (state.stage.get() << 4);
        bytes[8..][..5].copy_from_slice(&state.event_flags);
        bytes[14] = state.key;

        bytes[13] = Self::calc_check(bytes);

        Self::scramble(&mut bytes);

        Self::encrypt(&mut bytes);

        Self { bytes }
    }

    pub fn to_game_state(&self) -> Result<GameState, LoadError> {
        let mut bytes = self.bytes;

        Self::decrypt(&mut bytes);

        Self::scramble(&mut bytes);

        let check_hold = bytes[13];
        let check_calc = Self::calc_check(bytes);
        if check_calc != check_hold {
            return Err(LoadError {
                check_calc,
                check_hold,
            });
        }

        let score = Score::new(bytes[0..][..3].try_into().unwrap());
        let hand_ball_count = HandBallCount::new(bytes[3..][..3].try_into().unwrap());
        let stage_win_count = bytes[6];
        let life = Life::new(bytes[7] & 0x0F).unwrap();
        let stage = Stage::new(bytes[7] >> 4).unwrap();
        let event_flags: [u8; 5] = bytes[8..][..5].try_into().unwrap();
        let key = bytes[14];

        Ok(GameState {
            score,
            hand_ball_count,
            stage_win_count,
            life,
            stage,
            event_flags,
            key,
        })
    }

    fn calc_check(bytes: [u8; 15]) -> u8 {
        bytes[..13]
            .iter()
            .copied()
            .reduce(|acc, x| acc.wrapping_add(x))
            .unwrap()
    }

    fn scramble(bytes: &mut [u8; 15]) {
        #[rustfmt::skip]
        const XOR_ARRAY: [u8; 14] = [
            0x99, 0xBB, 0x07, 0x20, 0x72, 0x62, 0x85, 0x70, 0x5B, 0x61,
            0x99, 0xBB, 0x07, 0x20,
        ];

        for (b, xor) in bytes[..14].iter_mut().zip(XOR_ARRAY) {
            *b ^= xor;
        }
    }

    fn encrypt(bytes: &mut [u8; 15]) {
        let key = bytes[14];
        let n = usize::from(key % (8 * 14));

        let bits = BitSlice::<u8, Msb0>::from_slice_mut(&mut bytes[..14]);
        bits.rotate_right(n);
    }

    fn decrypt(bytes: &mut [u8; 15]) {
        let key = bytes[14];
        let n = usize::from(key % (8 * 14));

        let bits = BitSlice::<u8, Msb0>::from_slice_mut(&mut bytes[..14]);
        bits.rotate_left(n);
    }
}

impl std::fmt::Debug for Savedata8 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        DebugBytes(&self.bytes).fmt(f)
    }
}

/// 6-bit 形式セーブデータ。
pub(crate) struct Savedata6 {
    bytes: [u8; 20],
}

impl Savedata6 {
    #[allow(dead_code)]
    pub fn bytes(&self) -> [u8; 20] {
        self.bytes
    }

    pub fn from_password(password: &Password) -> Self {
        // パスワードに正規でない文字が含まれている場合、そこで変換が打ち切られる。
        // その場合、その位置以降のバイトはパスワード文字の内部値となり、6-bit に収まらないが、
        // いずれにせよ 8-bit 形式セーブデータに変換する際は下位 6-bit しか使われない。

        let chars = password.chars();
        let mut bytes = chars.map(PasswordChar::to_u8);

        for (b, ch) in bytes.iter_mut().zip(chars) {
            let Some(conved) = Self::char_to_byte(ch) else {
                break;
            };
            *b = conved;
        }

        Self { bytes }
    }

    pub fn to_password(&self) -> Password {
        let chars = self.bytes.map(Self::byte_to_char);

        Password::new(chars)
    }

    fn char_to_byte(ch: PasswordChar) -> Option<u8> {
        match ch {
            PasswordChar::HiraZu => Some(0x00),
            PasswordChar::HiraZe => Some(0x01),
            PasswordChar::HiraZo => Some(0x02),
            PasswordChar::HiraDa => Some(0x03),
            PasswordChar::HiraDe => Some(0x04),
            PasswordChar::HiraDo => Some(0x05),
            PasswordChar::HiraBa => Some(0x06),
            PasswordChar::HiraBi => Some(0x07),
            PasswordChar::HiraBu => Some(0x08),
            PasswordChar::HiraBe => Some(0x09),
            PasswordChar::HiraBo => Some(0x0A),
            PasswordChar::HiraPa => Some(0x0B),
            PasswordChar::HiraPi => Some(0x0C),
            PasswordChar::HiraPu => Some(0x0D),
            PasswordChar::HiraPe => Some(0x0E),
            PasswordChar::HiraPo => Some(0x0F),
            PasswordChar::HiraYa => Some(0x10),
            PasswordChar::HiraYu => Some(0x11),
            PasswordChar::HiraYo => Some(0x12),
            PasswordChar::HiraRa => Some(0x13),
            PasswordChar::HiraRi => Some(0x14),
            PasswordChar::HiraRu => Some(0x15),
            PasswordChar::HiraRe => Some(0x16),
            PasswordChar::HiraRo => Some(0x17),
            PasswordChar::HiraWa => Some(0x18),
            PasswordChar::HiraGa => Some(0x19),
            PasswordChar::HiraGi => Some(0x1A),
            PasswordChar::HiraGu => Some(0x1B),
            PasswordChar::HiraGe => Some(0x1C),
            PasswordChar::HiraGo => Some(0x1D),
            PasswordChar::HiraZa => Some(0x1E),
            PasswordChar::HiraZi => Some(0x1F),
            PasswordChar::HiraTu => Some(0x20),
            PasswordChar::HiraTe => Some(0x21),
            PasswordChar::HiraTo => Some(0x22),
            PasswordChar::HiraNa => Some(0x23),
            PasswordChar::HiraNi => Some(0x24),
            PasswordChar::HiraNo => Some(0x25),
            PasswordChar::HiraHa => Some(0x26),
            PasswordChar::HiraHi => Some(0x27),
            PasswordChar::HiraHu => Some(0x28),
            PasswordChar::HiraHe => Some(0x29),
            PasswordChar::HiraHo => Some(0x2A),
            PasswordChar::HiraMa => Some(0x2B),
            PasswordChar::HiraMi => Some(0x2C),
            PasswordChar::HiraMu => Some(0x2D),
            PasswordChar::HiraMe => Some(0x2E),
            PasswordChar::HiraMo => Some(0x2F),
            PasswordChar::HiraA => Some(0x30),
            PasswordChar::HiraI => Some(0x31),
            PasswordChar::HiraU => Some(0x32),
            PasswordChar::HiraE => Some(0x33),
            PasswordChar::HiraKa => Some(0x34),
            PasswordChar::HiraKi => Some(0x35),
            PasswordChar::HiraKu => Some(0x36),
            PasswordChar::HiraKe => Some(0x37),
            PasswordChar::HiraKo => Some(0x38),
            PasswordChar::HiraSa => Some(0x39),
            PasswordChar::HiraSi => Some(0x3A),
            PasswordChar::HiraSu => Some(0x3B),
            PasswordChar::HiraSe => Some(0x3C),
            PasswordChar::HiraSo => Some(0x3D),
            PasswordChar::HiraTa => Some(0x3E),
            PasswordChar::HiraTi => Some(0x3F),

            _ => None,
        }
    }

    fn byte_to_char(b: u8) -> PasswordChar {
        #[rustfmt::skip]
        const TABLE: [PasswordChar; 0x40] = {
            use PasswordChar::*;
            [
                HiraZu, HiraZe, HiraZo, HiraDa, HiraDe, HiraDo, HiraBa, HiraBi, // 0x00
                HiraBu, HiraBe, HiraBo, HiraPa, HiraPi, HiraPu, HiraPe, HiraPo, // 0x08
                HiraYa, HiraYu, HiraYo, HiraRa, HiraRi, HiraRu, HiraRe, HiraRo, // 0x10
                HiraWa, HiraGa, HiraGi, HiraGu, HiraGe, HiraGo, HiraZa, HiraZi, // 0x18
                HiraTu, HiraTe, HiraTo, HiraNa, HiraNi, HiraNo, HiraHa, HiraHi, // 0x20
                HiraHu, HiraHe, HiraHo, HiraMa, HiraMi, HiraMu, HiraMe, HiraMo, // 0x28
                HiraA,  HiraI,  HiraU,  HiraE,  HiraKa, HiraKi, HiraKu, HiraKe, // 0x30
                HiraKo, HiraSa, HiraSi, HiraSu, HiraSe, HiraSo, HiraTa, HiraTi, // 0x38
            ]
        };

        TABLE[usize::from(b)]
    }

    pub fn from_savedata8(save8: &Savedata8) -> Self {
        let bytes: [u8; 20] = {
            let bits8 = BitArray::<[u8; 15], Msb0>::new(save8.bytes());
            std::array::from_fn(|i| bits8[6 * i..][..6].load_be())
        };

        Self { bytes }
    }

    pub fn to_savedata8(&self) -> Savedata8 {
        let mut bits8 = BitArray::<[u8; _], Msb0>::new([0; 15]);

        for (i, &b) in self.bytes.iter().enumerate() {
            bits8[6 * i..][..6].store_be(b);
        }

        Savedata8 {
            bytes: bits8.into_inner(),
        }
    }
}

impl std::fmt::Debug for Savedata6 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        DebugBytes(&self.bytes).fmt(f)
    }
}

struct DebugBytes<'a>(&'a [u8]);

impl std::fmt::Debug for DebugBytes<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[")?;

        for (i, &b) in self.0.iter().enumerate() {
            if i != 0 {
                f.write_str(", ")?;
            }
            write!(f, "{b:#04X}")?;
        }

        f.write_str("]")?;

        Ok(())
    }
}
