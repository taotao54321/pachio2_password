//! 数値型の値域を制限した newtype を扱う。

/// 最大値を `$max` に制限した符号なし整数型を実装する (最小値は 0)。
///
/// `$ty` は外部でたとえば以下のように定義されていなければならない:
///
/// ```
/// #[repr(transparent)]
/// #[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// pub struct Bounded(u32);
/// ```
///
/// `Option<Bounded>` は `Bounded` よりサイズが大きくなることに注意。
macro_rules! impl_bounded_uint {
    ($ty:ty, $ty_inner:ty, $max:expr) => {
        // $ty は内部値の型と同じサイズでなければならない。
        const _: () =
            ::std::assert!(::std::mem::size_of::<$ty>() == ::std::mem::size_of::<$ty_inner>());

        impl $ty {
            pub const MIN_VALUE: $ty_inner = 0;
            pub const MAX_VALUE: $ty_inner = $max;

            pub const MIN: Self = unsafe { Self::new_unchecked(Self::MIN_VALUE) };
            pub const MAX: Self = unsafe { Self::new_unchecked(Self::MAX_VALUE) };

            /// 値 0 を返す。
            pub const fn zero() -> Self {
                Self(0)
            }

            /// 内部値から値を作る。
            pub const fn new(inner: $ty_inner) -> ::std::option::Option<Self> {
                if Self::_inner_is_valid(inner) {
                    Some(unsafe { Self::new_unchecked(inner) })
                } else {
                    None
                }
            }

            /// 内部値から値を作る。
            ///
            /// # Safety
            ///
            /// `inner` は有効値でなければならない。
            pub const unsafe fn new_unchecked(inner: $ty_inner) -> Self {
                unsafe { ::std::hint::assert_unchecked(Self::_inner_is_valid(inner)) }

                Self(inner)
            }

            const fn _inner_is_valid(inner: $ty_inner) -> bool {
                ::std::matches!(inner, Self::MIN_VALUE..=Self::MAX_VALUE)
            }

            /// 内部値を返す。
            pub const fn get(self) -> $ty_inner {
                self.0
            }
        }

        impl TryFrom<$ty_inner> for $ty {
            type Error = $crate::bounded::BoundedError<$ty_inner>;

            fn try_from(value: $ty_inner) -> Result<Self, Self::Error> {
                Self::new(value).ok_or_else(|| {
                    $crate::bounded::BoundedError::new(value, Self::MIN_VALUE, Self::MAX_VALUE)
                })
            }
        }

        impl From<$ty> for $ty_inner {
            fn from(value: $ty) -> Self {
                value.get()
            }
        }
    };
}
pub(crate) use impl_bounded_uint;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundedError<T> {
    value: T,
    min: T,
    max: T,
}

impl<T> BoundedError<T> {
    pub(crate) fn new(value: T, min: T, max: T) -> Self {
        Self { value, min, max }
    }
}

impl<T: std::fmt::Display> std::fmt::Display for BoundedError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "value {} is out of range {}..={}",
            self.value, self.min, self.max
        )
    }
}

impl<T: std::fmt::Debug + std::fmt::Display> std::error::Error for BoundedError<T> {}
