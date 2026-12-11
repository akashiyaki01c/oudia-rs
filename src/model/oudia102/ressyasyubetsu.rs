use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};
use std::str::FromStr;

use crate::{
    model::{error::Error, oudia102::color::ColorProp},
    opt::{directory::Directory, node::Node, property::Property},
};

const KEY_RESSYASYUBETSU: &str = "Ressyasyubetsu";
const KEY_SYUBETSUMEI: &str = "Syubetsumei";
const KEY_RYAKUSYOU: &str = "Ryakusyou";
const KEY_JIKOKUHYOU_MOJI_COLOR: &str = "JikokuhyouMojiColor";
const KEY_JIKOKUHYOU_FONT_INDEX: &str = "JikokuhyouFontIndex";
const KEY_DIAGRAM_SEN_COLOR: &str = "DiagramSenColor";
const KEY_DIAGRAM_SEN_STYLE: &str = "DiagramSenStyle";
const KEY_DIAGRAM_SEN_IS_BOLD: &str = "DiagramSenIsBold";
const KEY_STOP_MARK_DRAW_TYPE: &str = "StopMarkDrawType";

/// 1つの列車種別を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct Ressyasyubetsu {
    /// 列車種別名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    syubetsumei: String,
    /// 列車種別名の略称
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ryakusyou: String,
    /// 時刻表における文字色
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_moji_color: ColorProp,
    /// 時刻表におけるフォントの設定
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_font_index: usize,
    /// ダイヤグラム上の列車線色
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    diagram_sen_color: ColorProp,
    /// ダイヤグラム上の列車線種
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    diagram_sen_style: SenStype,
    /// ダイヤグラム上の線が太いか
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    diagram_sen_is_bold: bool,
    /// ダイヤグラム上の停車マーク種別
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    stop_mark_draw_type: StopMarkDrawType,
}
impl Ressyasyubetsu {
    pub(crate) fn to_node(&self) -> Node {
        let mut values = vec![property(KEY_SYUBETSUMEI, &self.syubetsumei)];
        if !self.ryakusyou.is_empty() {
            values.push(property(KEY_RYAKUSYOU, &self.ryakusyou));
        }
        values.extend([
            property(
                KEY_JIKOKUHYOU_MOJI_COLOR,
                self.jikokuhyou_moji_color.to_string(),
            ),
            property(
                KEY_JIKOKUHYOU_FONT_INDEX,
                self.jikokuhyou_font_index.to_string(),
            ),
            property(KEY_DIAGRAM_SEN_COLOR, self.diagram_sen_color.to_string()),
            property(
                KEY_DIAGRAM_SEN_STYLE,
                self.diagram_sen_style.to_oudia_string(),
            ),
        ]);
        if self.diagram_sen_is_bold {
            values.push(property(KEY_DIAGRAM_SEN_IS_BOLD, "1"));
        }
        values.push(property(
            KEY_STOP_MARK_DRAW_TYPE,
            self.stop_mark_draw_type.to_oudia_string(),
        ));
        Node::Directory(Directory::new_with_value(KEY_RESSYASYUBETSU, values))
    }
}

impl TryFrom<&Node> for Ressyasyubetsu {
    type Error = Error;

    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let mut result = Self::default();

        if let Node::Property(_) = node {
            return Err(Error::NodeTypeError);
        } else if let Node::Directory(dir) = node {
            // Syubetsumei
            if let Some(syubetsumei) = dir.find(KEY_SYUBETSUMEI) {
                if let Node::Property(syubetsumei) = syubetsumei {
                    if syubetsumei.value.is_empty() {
                        return Err(Error::InvalidValue(
                            syubetsumei.name.to_string(),
                            syubetsumei.value.to_string(),
                        ));
                    }
                    result.syubetsumei = syubetsumei.value.clone();
                } else {
                    return Err(Error::NodeTypeError);
                }
            } else {
                return Err(Error::KeyIsNotFound(KEY_SYUBETSUMEI.to_string()));
            }

            // Ryakusyou
            if let Some(ryakusyou) = dir.find(KEY_RYAKUSYOU)
                && let Node::Property(ryakusyou) = ryakusyou
            {
                result.ryakusyou = ryakusyou.value.clone();
            }

            // JikokuhyouMojiColor
            if let Some(color) = dir.find(KEY_JIKOKUHYOU_MOJI_COLOR)
                && let Node::Property(color) = color
            {
                result.jikokuhyou_moji_color = ColorProp::from_str(&color.value)?;
            }

            // JikokuhyouFontIndex
            if let Some(index) = dir.find(KEY_JIKOKUHYOU_FONT_INDEX)
                && let Node::Property(index) = index
            {
                result.jikokuhyou_font_index =
                    index.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_JIKOKUHYOU_FONT_INDEX.to_string(),
                        value: index.value.to_string(),
                    })?;
            }

            // DiagramSenColor
            if let Some(color) = dir.find(KEY_DIAGRAM_SEN_COLOR)
                && let Node::Property(color) = color
            {
                result.diagram_sen_color = ColorProp::from_str(&color.value)?;
            }

            // DiagramSenStyle
            if let Some(style) = dir.find(KEY_DIAGRAM_SEN_STYLE)
                && let Node::Property(style) = style
            {
                result.diagram_sen_style = SenStype::from_str(&style.value)?;
            }

            // DiagramSenIsBold
            if let Some(style) = dir.find(KEY_DIAGRAM_SEN_IS_BOLD)
                && let Node::Property(style) = style
            {
                result.diagram_sen_is_bold = style.value == "1";
            }

            // StopMarkDrawType
            if let Some(style) = dir.find(KEY_STOP_MARK_DRAW_TYPE)
                && let Node::Property(style) = style
            {
                result.stop_mark_draw_type = StopMarkDrawType::from_str(&style.value)?;
            }
        } else {
            unreachable!()
        }

        Ok(result)
    }
}

fn property(name: &str, value: impl Into<String>) -> Node {
    Node::Property(Property::new_with_value(name, value.into()))
}

/// ダイヤグラム上での列車線種
#[derive(Debug, Default, PartialEq, Clone)]
pub enum SenStype {
    /// 実線
    #[default]
    Jissen,
    /// 破線
    Hasen,
    /// 点線
    Tensen,
    /// 一点鎖線
    Ittensasen,
}
impl SenStype {
    const KEY_JISSEN: &str = "SenStyle_Jissen";
    const KEY_HASEN: &str = "SenStyle_Hasen";
    const KEY_TENSEN: &str = "SenStyle_Tensen";
    const KEY_ITTENSASEN: &str = "SenStyle_Ittensasen";
}

impl FromStr for SenStype {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "" => Err(Error::InvalidEnum {
                field: "SenStyle".to_string(),
                value: value.to_string(),
            }),
            Self::KEY_JISSEN => Ok(Self::Jissen),
            Self::KEY_HASEN => Ok(Self::Hasen),
            Self::KEY_TENSEN => Ok(Self::Tensen),
            Self::KEY_ITTENSASEN => Ok(Self::Ittensasen),
            _ => Err(Error::InvalidEnum {
                field: "SenStyle".to_string(),
                value: value.to_string(),
            }),
        }
    }
}

impl SenStype {
    fn to_oudia_string(&self) -> &'static str {
        match self {
            Self::Jissen => Self::KEY_JISSEN,
            Self::Hasen => Self::KEY_HASEN,
            Self::Tensen => Self::KEY_TENSEN,
            Self::Ittensasen => Self::KEY_ITTENSASEN,
        }
    }
}

/// ダイヤグラム上の停車マーク種別
#[derive(Debug, Default, PartialEq, Clone)]
pub enum StopMarkDrawType {
    DrawOnStop,
    #[default]
    Nothing,
    DrawOnPass,
}
impl StopMarkDrawType {
    const KEY_DRAW_ON_STOP: &str = "EStopMarkDrawType_DrawOnStop";
    const KEY_NOTHING: &str = "EStopMarkDrawType_Nothing";
    const KEY_DRAW_ON_PASS: &str = "EStopMarkDrawType_DrawOnPass";
}

impl FromStr for StopMarkDrawType {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "" => Err(Error::InvalidEnum {
                field: "EStopMarkDrawType".to_string(),
                value: value.to_string(),
            }),
            Self::KEY_DRAW_ON_STOP => Ok(Self::DrawOnStop),
            Self::KEY_NOTHING => Ok(Self::Nothing),
            Self::KEY_DRAW_ON_PASS => Ok(Self::DrawOnPass),
            _ => Err(Error::InvalidEnum {
                field: "EStopMarkDrawType".to_string(),
                value: value.to_string(),
            }),
        }
    }
}

impl StopMarkDrawType {
    fn to_oudia_string(&self) -> &'static str {
        match self {
            Self::DrawOnStop => Self::KEY_DRAW_ON_STOP,
            Self::Nothing => Self::KEY_NOTHING,
            Self::DrawOnPass => Self::KEY_DRAW_ON_PASS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Ressyasyubetsu, SenStype, StopMarkDrawType};
    use crate::{
        model::error::Error,
        opt::{directory::Directory, node::Node, property::Property},
    };
    use std::str::FromStr;

    #[test]
    fn parses_all_diagram_line_styles() {
        for (value, expected) in [
            ("SenStyle_Jissen", SenStype::Jissen),
            ("SenStyle_Hasen", SenStype::Hasen),
            ("SenStyle_Tensen", SenStype::Tensen),
            ("SenStyle_Ittensasen", SenStype::Ittensasen),
        ] {
            assert_eq!(SenStype::from_str(value).unwrap(), expected);
        }
        assert!(matches!(
            SenStype::from_str(""),
            Err(Error::InvalidEnum { .. })
        ));
        assert!(matches!(
            SenStype::from_str("unknown"),
            Err(Error::InvalidEnum { .. })
        ));
    }

    #[test]
    fn parses_all_stop_mark_types() {
        for (value, expected) in [
            ("EStopMarkDrawType_DrawOnStop", StopMarkDrawType::DrawOnStop),
            ("EStopMarkDrawType_Nothing", StopMarkDrawType::Nothing),
            ("EStopMarkDrawType_DrawOnPass", StopMarkDrawType::DrawOnPass),
        ] {
            assert_eq!(StopMarkDrawType::from_str(value).unwrap(), expected);
        }
        assert!(matches!(
            StopMarkDrawType::from_str(""),
            Err(Error::InvalidEnum { .. })
        ));
        assert!(matches!(
            StopMarkDrawType::from_str("unknown"),
            Err(Error::InvalidEnum { .. })
        ));
    }

    #[test]
    fn parses_and_writes_all_train_type_properties() {
        let node = Node::Directory(Directory::new_with_value(
            "Ressyasyubetsu",
            vec![
                Node::Property(Property::new_with_value("Syubetsumei", "Local".to_string())),
                Node::Property(Property::new_with_value("Ryakusyou", "L".to_string())),
                Node::Property(Property::new_with_value(
                    "JikokuhyouMojiColor",
                    "00112233".to_string(),
                )),
                Node::Property(Property::new_with_value(
                    "JikokuhyouFontIndex",
                    "2".to_string(),
                )),
                Node::Property(Property::new_with_value(
                    "DiagramSenColor",
                    "00445566".to_string(),
                )),
                Node::Property(Property::new_with_value(
                    "DiagramSenStyle",
                    "SenStyle_Hasen".to_string(),
                )),
                Node::Property(Property::new_with_value(
                    "DiagramSenIsBold",
                    "1".to_string(),
                )),
                Node::Property(Property::new_with_value(
                    "StopMarkDrawType",
                    "EStopMarkDrawType_DrawOnPass".to_string(),
                )),
            ],
        ));
        let train_type = Ressyasyubetsu::try_from(&node).unwrap();

        assert_eq!(train_type.to_node(), node);
    }

    #[test]
    fn rejects_invalid_train_type_properties() {
        assert!(matches!(
            Ressyasyubetsu::try_from(&Node::Property(Property::new_with_value(
                "Ressyasyubetsu",
                String::new()
            ))),
            Err(Error::NodeTypeError)
        ));
        assert!(matches!(
            Ressyasyubetsu::try_from(&Node::Directory(Directory::new_with_value(
                "Ressyasyubetsu",
                vec![]
            ))),
            Err(Error::KeyIsNotFound(_))
        ));
        assert!(matches!(
            Ressyasyubetsu::try_from(&Node::Directory(Directory::new_with_value(
                "Ressyasyubetsu",
                vec![Node::Property(Property::new_with_value(
                    "Syubetsumei",
                    String::new()
                ))]
            ))),
            Err(Error::InvalidValue(_, _))
        ));
        assert!(matches!(
            Ressyasyubetsu::try_from(&Node::Directory(Directory::new_with_value(
                "Ressyasyubetsu",
                vec![Node::Directory(Directory::new_with_value(
                    "Syubetsumei",
                    vec![]
                ))]
            ))),
            Err(Error::NodeTypeError)
        ));

        let base = vec![Node::Property(Property::new_with_value(
            "Syubetsumei",
            "Local".to_string(),
        ))];
        for (key, value) in [
            ("JikokuhyouFontIndex", "invalid"),
            ("DiagramSenStyle", "invalid"),
            ("StopMarkDrawType", "invalid"),
        ] {
            let mut values = base.clone();
            values.push(Node::Property(Property::new_with_value(
                key,
                value.to_string(),
            )));
            assert!(matches!(
                Ressyasyubetsu::try_from(&Node::Directory(Directory::new_with_value(
                    "Ressyasyubetsu",
                    values
                ))),
                Err(Error::InvalidNumber { .. }) | Err(Error::InvalidEnum { .. })
            ));
        }
    }
}
