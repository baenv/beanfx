//! Knobs: an effect's settings declared once. `knobs!` writes the struct, its reader and the list as JSON, and the
//! panel, the command line and the random settings of the tests all come from that one place.

/// A field type a knob can turn.
pub trait Dial: Copy {
    fn from_dial(x: f64) -> Self;
    fn to_dial(self) -> f64;
}

impl Dial for f64 {
    fn from_dial(x: f64) -> f64 {
        x
    }
    fn to_dial(self) -> f64 {
        self
    }
}

impl Dial for u64 {
    fn from_dial(x: f64) -> u64 {
        x.round() as u64
    }
    fn to_dial(self) -> f64 {
        self as f64
    }
}

/// One setting. Values travel as whole counts of `1 / per`, so every host rounds alike.
#[derive(Clone, Copy, Debug)]
pub struct Knob {
    pub name: &'static str,
    pub lo: i64,
    pub hi: i64,
    pub per: i64,
    pub start: f64,
}

impl Knob {
    /// A number held inside the range and snapped to its step; not a number takes the low end.
    pub fn snap(&self, x: f64) -> f64 {
        let raw = x * self.per as f64;
        let held = if raw.is_nan() { self.lo as f64 } else { raw.clamp(self.lo as f64, self.hi as f64) };
        held.round() / self.per as f64
    }
}

/// Reads `name=value` arguments into `row`, one number per knob; returns the arguments that are not of that form.
pub fn take_args(knobs: &[Knob], row: &mut [f64], args: impl IntoIterator<Item = String>) -> Result<Vec<String>, String> {
    let mut rest = vec![];
    for arg in args {
        let Some((name, value)) = arg.split_once('=') else {
            rest.push(arg);
            continue;
        };
        let names = || knobs.iter().map(|k| k.name).collect::<Vec<_>>().join(", ");
        let at = knobs.iter().position(|k| k.name == name).ok_or_else(|| format!("no knob `{name}`; the knobs are {}", names()))?;
        row[at] = value.parse().map_err(|_| format!("`{arg}`: `{value}` is not a number"))?;
    }
    Ok(rest)
}

/// `field: type = start, label, group, lo..hi e-digits, unit, choices;` for each knob. A range of `0..200 e-2` runs from
/// 0 to 2 in hundredths. The JSON is put together by the compiler: a wasm module carries the text and no JSON code.
#[macro_export]
macro_rules! knobs {
    ($(#[$about:meta])* $type:ident { $($name:ident : $ty:ty = $start:literal, $label:literal, $group:literal,
        $lo:literal .. $hi:literal e- $digits:literal, $unit:literal, $choices:literal;)+ }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $type { $(pub $name: $ty),+ }

        impl $type {
            pub const KNOBS: &'static [$crate::knob::Knob] = &[$($crate::knob::Knob {
                name: stringify!($name), lo: $lo, hi: $hi, per: 10i64.pow($digits), start: $start as f64,
            }),+];

            pub const JSON: &'static str = concat!("[" $(, "{\"name\":\"", stringify!($name), "\",\"label\":\"", $label,
                "\",\"group\":\"", $group, "\",\"unit\":\"", $unit, "\",\"lo\":", $lo, "e-", $digits, ",\"hi\":", $hi, "e-", $digits,
                ",\"step\":1e-", $digits, ",\"start\":", $start, ",\"choices\":", $choices, "}",)","+ "]");

            /// Settings from one number per knob; a missing one takes its low end.
            pub fn read(row: &[f64]) -> $type {
                let mut knobs = Self::KNOBS.iter().zip(row.iter().copied().chain(std::iter::repeat(f64::NAN)));
                let mut next = || knobs.next().map_or(0.0, |(k, x)| k.snap(x));
                $type { $($name: $crate::knob::Dial::from_dial(next())),+ }
            }

            /// The start settings with `name=value` arguments over them, and the arguments that are not knobs.
            pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<($type, Vec<String>), String> {
                let mut row = Self::default().row();
                let rest = $crate::knob::take_args(Self::KNOBS, &mut row, args)?;
                Ok((Self::read(&row), rest))
            }

            pub fn row(&self) -> Vec<f64> {
                vec![$($crate::knob::Dial::to_dial(self.$name)),+]
            }
        }

        impl Default for $type {
            fn default() -> $type {
                $type { $($name: $crate::knob::Dial::from_dial($start as f64)),+ }
            }
        }
    };
}
