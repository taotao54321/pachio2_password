use arrayvec::ArrayVec;

/// パスワード。
#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd)]
pub struct Password {
    chars: [PasswordChar; 20],
}

impl Password {
    pub const fn new(chars: [PasswordChar; 20]) -> Self {
        Self { chars }
    }

    pub const fn chars(&self) -> [PasswordChar; 20] {
        self.chars
    }
}

impl std::str::FromStr for Password {
    type Err = PasswordParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut it = s.chars();

        let chars: ArrayVec<char, 20> = it.by_ref().take(20).collect();
        if !chars.is_full() || it.next().is_some() {
            return Err(PasswordParseError::invalid_len());
        }

        let chars: ArrayVec<PasswordChar, 20> = chars
            .into_iter()
            .enumerate()
            .map(|(i, ch)| {
                PasswordChar::from_char(ch).ok_or_else(|| PasswordParseError::invalid_char(i, ch))
            })
            .collect::<Result<_, _>>()?;
        let chars = chars.into_inner().unwrap();

        Ok(Self::new(chars))
    }
}

impl std::fmt::Display for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for ch in &self.chars {
            ch.fmt(f)?;
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PasswordParseError {
    kind: ParseErrorKind,
}

impl PasswordParseError {
    fn invalid_len() -> Self {
        Self {
            kind: ParseErrorKind::InvalidLen,
        }
    }

    fn invalid_char(idx: usize, ch: char) -> Self {
        Self {
            kind: ParseErrorKind::InvalidChar { idx, ch },
        }
    }
}

impl std::fmt::Display for PasswordParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            ParseErrorKind::InvalidLen => f.write_str("password string must have 20 chars"),
            ParseErrorKind::InvalidChar { idx, ch } => {
                write!(f, "invalid password char '{ch}' at index {idx}")
            }
        }
    }
}

impl std::error::Error for PasswordParseError {}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ParseErrorKind {
    InvalidLen,
    InvalidChar { idx: usize, ch: char },
}

/// パスワード文字。
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PasswordChar {
    // (*) 付きの文字は正規パスワードには現れず、入力に現れた場合はそこでデコードが中断される。
    HiraGa = 0x61,
    HiraGi = 0x62,
    HiraGu = 0x63,
    HiraGe = 0x64,
    HiraGo = 0x65,
    HiraZa = 0x66,
    HiraZi = 0x67,
    HiraZu = 0x68,
    HiraZe = 0x69,
    HiraZo = 0x6A,
    HiraDa = 0x6B,
    HiraDi = 0x6C, // (*)
    HiraDu = 0x6D, // (*)
    HiraDe = 0x6E,
    HiraDo = 0x6F,
    HiraBa = 0x70,
    HiraBi = 0x71,
    HiraBu = 0x72,
    HiraBe = 0x73,
    HiraBo = 0x74,
    HiraPa = 0x75,
    HiraPi = 0x76,
    HiraPu = 0x77,
    HiraPe = 0x78,
    HiraPo = 0x79,

    HiraWo = 0xA6, // (*)

    HiraXya = 0xAC, // (*)
    HiraXyu = 0xAD, // (*)
    HiraXyo = 0xAE, // (*)
    HiraXtu = 0xAF, // (*)

    // NOTE: パスワード入力シーンの仕様上、空白 (0x20) はハイフン (0xB0) として扱われる。
    Space = 0xB0, // (*)
    HiraA = 0xB1,
    HiraI = 0xB2,
    HiraU = 0xB3,
    HiraE = 0xB4,
    HiraO = 0xB5, // (*)
    HiraKa = 0xB6,
    HiraKi = 0xB7,
    HiraKu = 0xB8,
    HiraKe = 0xB9,
    HiraKo = 0xBA,
    HiraSa = 0xBB,
    HiraSi = 0xBC,
    HiraSu = 0xBD,
    HiraSe = 0xBE,
    HiraSo = 0xBF,
    HiraTa = 0xC0,
    HiraTi = 0xC1,
    HiraTu = 0xC2,
    HiraTe = 0xC3,
    HiraTo = 0xC4,
    HiraNa = 0xC5,
    HiraNi = 0xC6,
    HiraNu = 0xC7, // (*)
    HiraNe = 0xC8, // (*)
    HiraNo = 0xC9,
    HiraHa = 0xCA,
    HiraHi = 0xCB,
    HiraHu = 0xCC,
    HiraHe = 0xCD,
    HiraHo = 0xCE,
    HiraMa = 0xCF,
    HiraMi = 0xD0,
    HiraMu = 0xD1,
    HiraMe = 0xD2,
    HiraMo = 0xD3,
    HiraYa = 0xD4,
    HiraYu = 0xD5,
    HiraYo = 0xD6,
    HiraRa = 0xD7,
    HiraRi = 0xD8,
    HiraRu = 0xD9,
    HiraRe = 0xDA,
    HiraRo = 0xDB,
    HiraWa = 0xDC,
    HiraN = 0xDD, // (*)
}

impl PasswordChar {
    pub const fn from_char(ch: char) -> Option<Self> {
        match ch {
            'が' => Some(Self::HiraGa),
            'ぎ' => Some(Self::HiraGi),
            'ぐ' => Some(Self::HiraGu),
            'げ' => Some(Self::HiraGe),
            'ご' => Some(Self::HiraGo),
            'ざ' => Some(Self::HiraZa),
            'じ' => Some(Self::HiraZi),
            'ず' => Some(Self::HiraZu),
            'ぜ' => Some(Self::HiraZe),
            'ぞ' => Some(Self::HiraZo),
            'だ' => Some(Self::HiraDa),
            'ぢ' => Some(Self::HiraDi),
            'づ' => Some(Self::HiraDu),
            'で' => Some(Self::HiraDe),
            'ど' => Some(Self::HiraDo),
            'ば' => Some(Self::HiraBa),
            'び' => Some(Self::HiraBi),
            'ぶ' => Some(Self::HiraBu),
            'べ' => Some(Self::HiraBe),
            'ぼ' => Some(Self::HiraBo),
            'ぱ' => Some(Self::HiraPa),
            'ぴ' => Some(Self::HiraPi),
            'ぷ' => Some(Self::HiraPu),
            'ぺ' => Some(Self::HiraPe),
            'ぽ' => Some(Self::HiraPo),

            'を' => Some(Self::HiraWo),

            'ゃ' => Some(Self::HiraXya),
            'ゅ' => Some(Self::HiraXyu),
            'ょ' => Some(Self::HiraXyo),
            'っ' => Some(Self::HiraXtu),

            ' ' | '　' | '-' | 'ー' => Some(Self::Space),
            'あ' => Some(Self::HiraA),
            'い' => Some(Self::HiraI),
            'う' => Some(Self::HiraU),
            'え' => Some(Self::HiraE),
            'お' => Some(Self::HiraO),
            'か' => Some(Self::HiraKa),
            'き' => Some(Self::HiraKi),
            'く' => Some(Self::HiraKu),
            'け' => Some(Self::HiraKe),
            'こ' => Some(Self::HiraKo),
            'さ' => Some(Self::HiraSa),
            'し' => Some(Self::HiraSi),
            'す' => Some(Self::HiraSu),
            'せ' => Some(Self::HiraSe),
            'そ' => Some(Self::HiraSo),
            'た' => Some(Self::HiraTa),
            'ち' => Some(Self::HiraTi),
            'つ' => Some(Self::HiraTu),
            'て' => Some(Self::HiraTe),
            'と' => Some(Self::HiraTo),
            'な' => Some(Self::HiraNa),
            'に' => Some(Self::HiraNi),
            'ぬ' => Some(Self::HiraNu),
            'ね' => Some(Self::HiraNe),
            'の' => Some(Self::HiraNo),
            'は' => Some(Self::HiraHa),
            'ひ' => Some(Self::HiraHi),
            'ふ' => Some(Self::HiraHu),
            'へ' => Some(Self::HiraHe),
            'ほ' => Some(Self::HiraHo),
            'ま' => Some(Self::HiraMa),
            'み' => Some(Self::HiraMi),
            'む' => Some(Self::HiraMu),
            'め' => Some(Self::HiraMe),
            'も' => Some(Self::HiraMo),
            'や' => Some(Self::HiraYa),
            'ゆ' => Some(Self::HiraYu),
            'よ' => Some(Self::HiraYo),
            'ら' => Some(Self::HiraRa),
            'り' => Some(Self::HiraRi),
            'る' => Some(Self::HiraRu),
            'れ' => Some(Self::HiraRe),
            'ろ' => Some(Self::HiraRo),
            'わ' => Some(Self::HiraWa),
            'ん' => Some(Self::HiraN),

            _ => None,
        }
    }

    pub const fn to_u8(self) -> u8 {
        self as u8
    }

    pub const fn to_char(self) -> char {
        match self {
            Self::HiraGa => 'が',
            Self::HiraGi => 'ぎ',
            Self::HiraGu => 'ぐ',
            Self::HiraGe => 'げ',
            Self::HiraGo => 'ご',
            Self::HiraZa => 'ざ',
            Self::HiraZi => 'じ',
            Self::HiraZu => 'ず',
            Self::HiraZe => 'ぜ',
            Self::HiraZo => 'ぞ',
            Self::HiraDa => 'だ',
            Self::HiraDi => 'ぢ',
            Self::HiraDu => 'づ',
            Self::HiraDe => 'で',
            Self::HiraDo => 'ど',
            Self::HiraBa => 'ば',
            Self::HiraBi => 'び',
            Self::HiraBu => 'ぶ',
            Self::HiraBe => 'べ',
            Self::HiraBo => 'ぼ',
            Self::HiraPa => 'ぱ',
            Self::HiraPi => 'ぴ',
            Self::HiraPu => 'ぷ',
            Self::HiraPe => 'ぺ',
            Self::HiraPo => 'ぽ',

            Self::HiraWo => 'を',

            Self::HiraXya => 'ゃ',
            Self::HiraXyu => 'ゅ',
            Self::HiraXyo => 'ょ',
            Self::HiraXtu => 'っ',

            Self::Space => '　',
            Self::HiraA => 'あ',
            Self::HiraI => 'い',
            Self::HiraU => 'う',
            Self::HiraE => 'え',
            Self::HiraO => 'お',
            Self::HiraKa => 'か',
            Self::HiraKi => 'き',
            Self::HiraKu => 'く',
            Self::HiraKe => 'け',
            Self::HiraKo => 'こ',
            Self::HiraSa => 'さ',
            Self::HiraSi => 'し',
            Self::HiraSu => 'す',
            Self::HiraSe => 'せ',
            Self::HiraSo => 'そ',
            Self::HiraTa => 'た',
            Self::HiraTi => 'ち',
            Self::HiraTu => 'つ',
            Self::HiraTe => 'て',
            Self::HiraTo => 'と',
            Self::HiraNa => 'な',
            Self::HiraNi => 'に',
            Self::HiraNu => 'ぬ',
            Self::HiraNe => 'ね',
            Self::HiraNo => 'の',
            Self::HiraHa => 'は',
            Self::HiraHi => 'ひ',
            Self::HiraHu => 'ふ',
            Self::HiraHe => 'へ',
            Self::HiraHo => 'ほ',
            Self::HiraMa => 'ま',
            Self::HiraMi => 'み',
            Self::HiraMu => 'む',
            Self::HiraMe => 'め',
            Self::HiraMo => 'も',
            Self::HiraYa => 'や',
            Self::HiraYu => 'ゆ',
            Self::HiraYo => 'よ',
            Self::HiraRa => 'ら',
            Self::HiraRi => 'り',
            Self::HiraRu => 'る',
            Self::HiraRe => 'れ',
            Self::HiraRo => 'ろ',
            Self::HiraWa => 'わ',
            Self::HiraN => 'ん',
        }
    }

    /// 全てのパスワード文字を内部値の昇順で返す。
    pub fn iter(
    ) -> impl DoubleEndedIterator<Item = Self> + ExactSizeIterator + std::iter::FusedIterator + Clone
    {
        [
            Self::HiraGa,
            Self::HiraGi,
            Self::HiraGu,
            Self::HiraGe,
            Self::HiraGo,
            Self::HiraZa,
            Self::HiraZi,
            Self::HiraZu,
            Self::HiraZe,
            Self::HiraZo,
            Self::HiraDa,
            Self::HiraDi,
            Self::HiraDu,
            Self::HiraDe,
            Self::HiraDo,
            Self::HiraBa,
            Self::HiraBi,
            Self::HiraBu,
            Self::HiraBe,
            Self::HiraBo,
            Self::HiraPa,
            Self::HiraPi,
            Self::HiraPu,
            Self::HiraPe,
            Self::HiraPo,
            Self::HiraWo,
            Self::HiraXya,
            Self::HiraXyu,
            Self::HiraXyo,
            Self::HiraXtu,
            Self::Space,
            Self::HiraA,
            Self::HiraI,
            Self::HiraU,
            Self::HiraE,
            Self::HiraO,
            Self::HiraKa,
            Self::HiraKi,
            Self::HiraKu,
            Self::HiraKe,
            Self::HiraKo,
            Self::HiraSa,
            Self::HiraSi,
            Self::HiraSu,
            Self::HiraSe,
            Self::HiraSo,
            Self::HiraTa,
            Self::HiraTi,
            Self::HiraTu,
            Self::HiraTe,
            Self::HiraTo,
            Self::HiraNa,
            Self::HiraNi,
            Self::HiraNu,
            Self::HiraNe,
            Self::HiraNo,
            Self::HiraHa,
            Self::HiraHi,
            Self::HiraHu,
            Self::HiraHe,
            Self::HiraHo,
            Self::HiraMa,
            Self::HiraMi,
            Self::HiraMu,
            Self::HiraMe,
            Self::HiraMo,
            Self::HiraYa,
            Self::HiraYu,
            Self::HiraYo,
            Self::HiraRa,
            Self::HiraRi,
            Self::HiraRu,
            Self::HiraRe,
            Self::HiraRo,
            Self::HiraWa,
            Self::HiraN,
        ]
        .into_iter()
    }

    /// 正規のパスワード文字かどうかを返す。
    pub const fn is_regular(self) -> bool {
        matches!(
            self,
            Self::HiraGa
                | Self::HiraGi
                | Self::HiraGu
                | Self::HiraGe
                | Self::HiraGo
                | Self::HiraZa
                | Self::HiraZi
                | Self::HiraZu
                | Self::HiraZe
                | Self::HiraZo
                | Self::HiraDa
                | Self::HiraDe
                | Self::HiraDo
                | Self::HiraBa
                | Self::HiraBi
                | Self::HiraBu
                | Self::HiraBe
                | Self::HiraBo
                | Self::HiraPa
                | Self::HiraPi
                | Self::HiraPu
                | Self::HiraPe
                | Self::HiraPo
                | Self::HiraA
                | Self::HiraI
                | Self::HiraU
                | Self::HiraE
                | Self::HiraKa
                | Self::HiraKi
                | Self::HiraKu
                | Self::HiraKe
                | Self::HiraKo
                | Self::HiraSa
                | Self::HiraSi
                | Self::HiraSu
                | Self::HiraSe
                | Self::HiraSo
                | Self::HiraTa
                | Self::HiraTi
                | Self::HiraTu
                | Self::HiraTe
                | Self::HiraTo
                | Self::HiraNa
                | Self::HiraNi
                | Self::HiraNo
                | Self::HiraHa
                | Self::HiraHi
                | Self::HiraHu
                | Self::HiraHe
                | Self::HiraHo
                | Self::HiraMa
                | Self::HiraMi
                | Self::HiraMu
                | Self::HiraMe
                | Self::HiraMo
                | Self::HiraYa
                | Self::HiraYu
                | Self::HiraYo
                | Self::HiraRa
                | Self::HiraRi
                | Self::HiraRu
                | Self::HiraRe
                | Self::HiraRo
                | Self::HiraWa
        )
    }
}

impl TryFrom<char> for PasswordChar {
    type Error = PasswordCharParseError;

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        Self::from_char(ch).ok_or_else(|| PasswordCharParseError::invalid_char(ch))
    }
}

impl From<PasswordChar> for char {
    fn from(ch: PasswordChar) -> Self {
        ch.to_char()
    }
}

impl std::str::FromStr for PasswordChar {
    type Err = PasswordCharParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();

        match (chars.next(), chars.next()) {
            (None, _) => Err(PasswordCharParseError::empty_str()),
            (Some(ch), None) => Self::try_from(ch),
            _ => Err(PasswordCharParseError::too_many_chars()),
        }
    }
}

impl std::fmt::Display for PasswordChar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write as _;

        f.write_char(self.to_char())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PasswordCharParseError {
    kind: CharParseErrorKind,
}

impl PasswordCharParseError {
    const fn empty_str() -> Self {
        Self {
            kind: CharParseErrorKind::EmptyStr,
        }
    }

    const fn too_many_chars() -> Self {
        Self {
            kind: CharParseErrorKind::TooManyChars,
        }
    }

    const fn invalid_char(ch: char) -> Self {
        Self {
            kind: CharParseErrorKind::InvalidChar(ch),
        }
    }
}

impl std::fmt::Display for PasswordCharParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            CharParseErrorKind::EmptyStr => f.write_str("string is empty"),
            CharParseErrorKind::TooManyChars => f.write_str("string has too many chars"),
            CharParseErrorKind::InvalidChar(ch) => write!(f, "invalid char: '{ch}'"),
        }
    }
}

impl std::error::Error for PasswordCharParseError {}

#[derive(Clone, Debug, Eq, PartialEq)]
enum CharParseErrorKind {
    EmptyStr,
    TooManyChars,
    InvalidChar(char),
}
