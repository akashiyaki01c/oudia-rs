use std::{fmt, str::FromStr};

use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};

use crate::model::error::Error;

/// 色をRGBの3色で表す構造体
#[derive(
    Debug,
    Default,
    PartialEq,
    Clone,
    Copy,
    Eq,
    Getters,
    Setters,
    WithSetters,
    MutGetters,
    CloneGetters,
)]
pub struct ColorProp {
    /// 赤色成分 [0-255]
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    red: u8,
    /// 緑色成分 [0-255]
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    green: u8,
    /// 青色成分 [0-255]
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    blue: u8,
}
impl FromStr for ColorProp {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value =
            usize::from_str_radix(value, 16).map_err(|_| Error::InvalidColor(value.to_string()))?;
        let blue = (value >> 16 & 0xff) as u8;
        let green = ((value >> 8) & 0xff) as u8;
        let red = ((value) & 0xff) as u8;
        Ok(Self { red, green, blue })
    }
}
impl fmt::Display for ColorProp {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "00{:02X}{:02X}{:02X}",
            self.blue, self.green, self.red
        )
    }
}

#[test]
fn color_props_to_string() {
    let color = ColorProp {
        red: 0xff,
        green: 0x7f,
        blue: 0x1f,
    };

    let str = color.to_string();
    assert_eq!(&str, "001F7FFF");
    let parsed = ColorProp::from_str(&str).unwrap();
    assert_eq!(color, parsed)
}

#[test]
fn invalid_color_is_rejected() {
    assert!(matches!(
        ColorProp::from_str("not-a-color"),
        Err(Error::InvalidColor(_))
    ));
}
