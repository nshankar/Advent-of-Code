use std::str::FromStr;

/// Embeds inputs/<bin name>.txt into the binary at compile time.
#[macro_export]
macro_rules! input {
    () => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/inputs/",
            env!("CARGO_BIN_NAME"),
            ".txt"
        ))
    };
}

pub fn num_or_panic<T>(s: &str) -> T
where
    T: FromStr,
    T::Err: std::fmt::Debug,
{
    s.trim()
        .parse()
        .unwrap_or_else(|e| panic!("failed to parse {s:?}: {e:?}"))
}

pub mod interval {
    use std::cmp::Ordering;
    use std::ops::Bound;

    pub use endpoint::{Endpoint, Side};

    pub mod endpoint {
        use std::cmp::Ordering;
        use std::ops::Bound::{self, Excluded, Included, Unbounded};

        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub enum Side {
            Upper,
            Lower,
        }

        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        enum CutLoc {
            Before,
            After,
        }

        /// Derived quanitity that is useful for defining a partial ordering
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        enum Cut<T> {
            NegInf,
            At(T, CutLoc),
            PosInf,
        }

        /// One end of an interval: a bound on the lower or the upper side
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct Endpoint<T> {
            bound: Bound<T>,
            side: Side,
        }

        impl<T: PartialOrd + Copy> Endpoint<T> {
            pub fn lower(bound: Bound<T>) -> Self {
                Self {
                    bound,
                    side: Side::Lower,
                }
            }

            pub fn upper(bound: Bound<T>) -> Self {
                Self {
                    bound,
                    side: Side::Upper,
                }
            }

            pub fn bound(self) -> Bound<T> {
                self.bound
            }

            pub fn side(self) -> Side {
                self.side
            }

            /// [x maps to x) and so on
            pub fn complement(self) -> Option<Self> {
                let bound = match self.bound {
                    Included(x) => Excluded(x),
                    Excluded(x) => Included(x),
                    Bound::Unbounded => return None,
                };
                let side = match self.side {
                    Side::Lower => Side::Upper,
                    Side::Upper => Side::Lower,
                };
                Some(Self { bound, side })
            }

            fn cut(self) -> Cut<T> {
                match (self.side, self.bound) {
                    (Side::Lower, Unbounded) => Cut::NegInf,
                    (Side::Upper, Unbounded) => Cut::PosInf,
                    (Side::Lower, Included(x)) | (Side::Upper, Excluded(x)) => {
                        Cut::At(x, CutLoc::Before)
                    }
                    (Side::Lower, Excluded(x)) | (Side::Upper, Included(x)) => {
                        Cut::At(x, CutLoc::After)
                    }
                }
            }
        }

        impl<T: PartialOrd + Copy> PartialOrd for Endpoint<T> {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                match self.cut().partial_cmp(&other.cut())? {
                    Ordering::Equal => self.side.partial_cmp(&other.side),
                    ordering => Some(ordering),
                }
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Interval<T> {
        lower: Endpoint<T>,
        upper: Endpoint<T>,
    }

    impl<T: PartialOrd + Copy> PartialOrd for Interval<T> {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            (self.lower, self.upper).partial_cmp(&(other.lower, other.upper))
        }
    }

    impl<T: PartialOrd + Copy> Interval<T> {
        pub fn new(lower: Bound<T>, upper: Bound<T>) -> Self {
            Self {
                lower: Endpoint::lower(lower),
                upper: Endpoint::upper(upper),
            }
        }

        pub fn lower(self) -> Endpoint<T> {
            self.lower
        }

        pub fn upper(self) -> Endpoint<T> {
            self.upper
        }

        pub fn is_empty(self) -> bool {
            self.lower >= self.upper
        }

        pub fn contains(self, x: T) -> bool {
            let element = Endpoint::lower(Bound::Included(x));
            self.lower <= element && element < self.upper
        }

        pub fn intersect(self, other: Self) -> Self {
            Self {
                lower: if other.lower > self.lower {
                    other.lower
                } else {
                    self.lower
                },
                upper: if other.upper < self.upper {
                    other.upper
                } else {
                    self.upper
                },
            }
        }

        /// `self \ other` as at most two intervals
        pub fn minus(self, other: Self) -> Vec<Self> {
            let mut out = Vec::new();
            // The stretch of `self` left of `other`'s lower cut, and right of its upper cut
            if let Some(upper) = other.lower.complement() {
                out.push(self.intersect(Self {
                    lower: Endpoint::lower(Bound::Unbounded),
                    upper,
                }));
            }
            if let Some(lower) = other.upper.complement() {
                out.push(self.intersect(Self {
                    lower,
                    upper: Endpoint::upper(Bound::Unbounded),
                }));
            }
            out.retain(|p| !p.is_empty());
            out
        }
    }
}
