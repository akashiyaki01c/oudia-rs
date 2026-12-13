use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};
use std::str::FromStr;

use crate::{
    model::{
        error::Error,
        oudiasecond106::{color::ColorProp, font::FontProp},
    },
    opt::{directory::Directory, node::Node, property::Property},
};

const KEY_DISP_PROP: &str = "DispProp";
const KEY_JIKOKUHYOU_FONT: &str = "JikokuhyouFont";
const KEY_JIKOKUHYOU_V_FONT: &str = "JikokuhyouVFont";
const KEY_DIA_EKIMEI_FONT: &str = "DiaEkimeiFont";
const KEY_DIA_JIKOKU_FONT: &str = "DiaJikokuFont";
const KEY_DIA_RESSYA_FONT: &str = "DiaRessyaFont";
const KEY_COMMENT_FONT: &str = "CommentFont";
const KEY_DIA_MOJI_COLOR: &str = "DiaMojiColor";
const KEY_DIA_HAIKEI_COLOR: &str = "DiaHaikeiColor";
const KEY_DIA_RESSYA_COLOR: &str = "DiaRessyaColor";
const KEY_DIA_JIKU_COLOR: &str = "DiaJikuColor";
const KEY_JIKOKUHYOU_BACK_COLOR: &str = "JikokuhyouBackColor";
const KEY_STD_OPE_TIME_LOWER_COLOR: &str = "StdOpeTimeLowerColor";
const KEY_STD_OPE_TIME_HIGHER_COLOR: &str = "StdOpeTimeHigherColor";
const KEY_STD_OPE_TIME_UNDEF_COLOR: &str = "StdOpeTimeUndefColor";
const KEY_STD_OPE_TIME_ILLEGAL_COLOR: &str = "StdOpeTimeIllegalColor";
const KEY_EKIMEI_LENGTH: &str = "EkimeiLength";
const KEY_JIKOKUHYOU_RESSYA_WIDTH: &str = "JikokuhyouRessyaWidth";
const KEY_DIA_RESSYAJOUHOU_HYOUJI_EKI_ORDER_KUDARI: &str = "DiaRessyajouhouHyoujiEkiOrderKudari";
const KEY_DIA_RESSYAJOUHOU_HYOUJI_EKI_ORDER_NOBORI: &str = "DiaRessyajouhouHyoujiEkiOrderNobori";
const KEY_ANY_SECOND_INC_DEC1: &str = "AnySecondIncDec1";
const KEY_ANY_SECOND_INC_DEC2: &str = "AnySecondIncDec2";
const KEY_DISPLAY_RESSYAMEI: &str = "DisplayRessyamei";
const KEY_DISPLAY_OUTER_TERMINAL_EKIMEI_ORIGIN_SIDE: &str = "DisplayOuterTerminalEkimeiOriginSide";
const KEY_DISPLAY_OUTER_TERMINAL_EKIMEI_TERMINAL_SIDE: &str =
    "DisplayOuterTerminalEkimeiTerminalSide";
const KEY_DIAGRAM_DISPLAY_OUTER_TERMINAL: &str = "DiagramDisplayOuterTerminal";

/// 時刻表のフォント設定数
const JIKOKUHYOUFONT_COUNT: usize = 8;
const JIKOKUHOU_BACL_COLOR_COUNT: usize = 4;

/// ダイヤグラムファイルの表示設定を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct DisplayProperties {
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_font: [FontProp; JIKOKUHYOUFONT_COUNT],
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_v_font: FontProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_ekimei_font: FontProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_jikoku_font: FontProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_ressya_font: FontProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    comment_font: FontProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_moji_color: ColorProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_haikei_color: ColorProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_ressya_color: ColorProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_jiku_color: ColorProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_back_color: [ColorProp; JIKOKUHOU_BACL_COLOR_COUNT],
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    std_ope_time_lower_color: ColorProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    std_ope_time_higher_color: ColorProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    std_ope_time_undef_color: ColorProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    std_ope_time_illegal_color: ColorProp,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ekimei_length: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_ressya_width: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_ressyajouhou_hyouji_eki_order_kudari: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_ressyajouhou_hyouji_eki_order_nobori: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    any_second_inc_dec_1: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    any_second_inc_dec_2: usize,
    /// 時刻表に列車名・号数を表示するか
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    display_ressyamei: bool,
    /// 起点側で路線外発着表示欄を表示するか
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    display_outer_terminal_ekimei_origin_side: bool,
    /// 終点側で路線外発着表示欄を表示するか
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    display_outer_terminal_ekimei_terminal_side: bool,
    /// ダイヤグラムの路線外発着表示形式
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    diagram_display_outer_terminal: usize,
}
impl DisplayProperties {
    pub(crate) fn to_node(&self) -> Node {
        let mut values = self
            .jikokuhyou_font
            .iter()
            .map(|font| property(KEY_JIKOKUHYOU_FONT, font.to_oudia_string()))
            .collect::<Vec<_>>();
        values.extend([
            property(
                KEY_JIKOKUHYOU_V_FONT,
                self.jikokuhyou_v_font.to_oudia_string(),
            ),
            property(KEY_DIA_EKIMEI_FONT, self.dia_ekimei_font.to_oudia_string()),
            property(KEY_DIA_JIKOKU_FONT, self.dia_jikoku_font.to_oudia_string()),
            property(KEY_DIA_RESSYA_FONT, self.dia_ressya_font.to_oudia_string()),
            property(KEY_COMMENT_FONT, self.comment_font.to_oudia_string()),
            property(KEY_DIA_MOJI_COLOR, self.dia_moji_color.to_string()),
            property(KEY_DIA_HAIKEI_COLOR, self.dia_haikei_color.to_string()),
            property(KEY_DIA_RESSYA_COLOR, self.dia_ressya_color.to_string()),
            property(KEY_DIA_JIKU_COLOR, self.dia_jiku_color.to_string()),
        ]);
        values.extend(
            self.jikokuhyou_back_color
                .iter()
                .map(|color| property(KEY_JIKOKUHYOU_BACK_COLOR, color.to_string())),
        );
        values.extend([
            property(
                KEY_STD_OPE_TIME_LOWER_COLOR,
                self.std_ope_time_lower_color.to_string(),
            ),
            property(
                KEY_STD_OPE_TIME_HIGHER_COLOR,
                self.std_ope_time_higher_color.to_string(),
            ),
            property(
                KEY_STD_OPE_TIME_UNDEF_COLOR,
                self.std_ope_time_undef_color.to_string(),
            ),
            property(
                KEY_STD_OPE_TIME_ILLEGAL_COLOR,
                self.std_ope_time_illegal_color.to_string(),
            ),
            property(KEY_EKIMEI_LENGTH, self.ekimei_length.to_string()),
            property(
                KEY_JIKOKUHYOU_RESSYA_WIDTH,
                self.jikokuhyou_ressya_width.to_string(),
            ),
            property(
                KEY_ANY_SECOND_INC_DEC1,
                self.any_second_inc_dec_1.to_string(),
            ),
            property(
                KEY_ANY_SECOND_INC_DEC2,
                self.any_second_inc_dec_2.to_string(),
            ),
            property(
                KEY_DISPLAY_RESSYAMEI,
                if self.display_ressyamei { "1" } else { "0" },
            ),
            property(
                KEY_DISPLAY_OUTER_TERMINAL_EKIMEI_ORIGIN_SIDE,
                if self.display_outer_terminal_ekimei_origin_side {
                    "1"
                } else {
                    "0"
                },
            ),
            property(
                KEY_DISPLAY_OUTER_TERMINAL_EKIMEI_TERMINAL_SIDE,
                if self.display_outer_terminal_ekimei_terminal_side {
                    "1"
                } else {
                    "0"
                },
            ),
            property(
                KEY_DIAGRAM_DISPLAY_OUTER_TERMINAL,
                self.diagram_display_outer_terminal.to_string(),
            ),
        ]);
        Node::Directory(Directory::new_with_value(KEY_DISP_PROP, values))
    }
}

impl TryFrom<&Node> for DisplayProperties {
    type Error = Error;

    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let mut result = Self::default();

        if let Node::Property(_) = node {
            return Err(Error::NodeTypeError);
        } else if let Node::Directory(dir) = node {
            // JikokuhyouFont
            if dir.find_all(KEY_JIKOKUHYOU_FONT).is_empty() {
                return Err(Error::KeyIsNotFound(KEY_JIKOKUHYOU_FONT.to_string()));
            }
            for (i, font) in dir.find_all(KEY_JIKOKUHYOU_FONT).iter().enumerate() {
                if let Node::Property(font) = font
                    && let Some(v) = result.jikokuhyou_font.get_mut(i)
                {
                    *v = FontProp::from_str(&font.value)?;
                }
            }

            // JikokuhyouVFont
            if let Some(Node::Property(font)) = dir.find(KEY_JIKOKUHYOU_V_FONT) {
                result.jikokuhyou_v_font = FontProp::from_str(&font.value)?;
            }

            // DiaEkimeiFont
            if let Some(Node::Property(font)) = dir.find(KEY_DIA_EKIMEI_FONT) {
                result.dia_ekimei_font = FontProp::from_str(&font.value)?;
            } else {
                return Err(Error::KeyIsNotFound(KEY_DIA_EKIMEI_FONT.to_string()));
            }

            // DiaJikokuFont
            if let Some(Node::Property(font)) = dir.find(KEY_DIA_JIKOKU_FONT) {
                result.dia_jikoku_font = FontProp::from_str(&font.value)?;
            } else {
                return Err(Error::KeyIsNotFound(KEY_DIA_JIKOKU_FONT.to_string()));
            }

            // DiaRessyaFont
            if let Some(Node::Property(font)) = dir.find(KEY_DIA_RESSYA_FONT) {
                result.dia_ressya_font = FontProp::from_str(&font.value)?;
            }

            // CommentFont
            if let Some(Node::Property(font)) = dir.find(KEY_COMMENT_FONT) {
                result.comment_font = FontProp::from_str(&font.value)?;
            } else {
                return Err(Error::KeyIsNotFound(KEY_COMMENT_FONT.to_string()));
            }

            // DiaMojiColor
            if let Some(Node::Property(font)) = dir.find(KEY_DIA_MOJI_COLOR) {
                result.dia_moji_color = ColorProp::from_str(&font.value)?;
            }

            // DiaHaikeiColor
            if let Some(Node::Property(font)) = dir.find(KEY_DIA_HAIKEI_COLOR) {
                result.dia_haikei_color = ColorProp::from_str(&font.value)?;
            }

            // DiaRessyaColor
            if let Some(Node::Property(font)) = dir.find(KEY_DIA_RESSYA_COLOR) {
                result.dia_ressya_color = ColorProp::from_str(&font.value)?;
            }

            // DiaJikuColor
            if let Some(Node::Property(font)) = dir.find(KEY_DIA_JIKU_COLOR) {
                result.dia_jiku_color = ColorProp::from_str(&font.value)?;
            }

            // JikokuhyouBackColor
            if dir.find_all(KEY_JIKOKUHYOU_BACK_COLOR).is_empty() {
                return Err(Error::KeyIsNotFound(KEY_JIKOKUHYOU_BACK_COLOR.to_string()));
            }
            for (i, color) in dir.find_all(KEY_JIKOKUHYOU_BACK_COLOR).iter().enumerate() {
                if let Node::Property(font) = color
                    && let Some(v) = result.jikokuhyou_back_color.get_mut(i)
                {
                    *v = ColorProp::from_str(&font.value)?;
                }
            }

            // StdOpeTimeLowerColor
            if let Some(Node::Property(font)) = dir.find(KEY_STD_OPE_TIME_LOWER_COLOR) {
                result.std_ope_time_lower_color = ColorProp::from_str(&font.value)?;
            }

            // StdOpeTimeHigherColor
            if let Some(Node::Property(font)) = dir.find(KEY_STD_OPE_TIME_HIGHER_COLOR) {
                result.std_ope_time_higher_color = ColorProp::from_str(&font.value)?;
            }

            // StdOpeTimeUndefColor
            if let Some(Node::Property(font)) = dir.find(KEY_STD_OPE_TIME_UNDEF_COLOR) {
                result.std_ope_time_undef_color = ColorProp::from_str(&font.value)?;
            }

            // StdOpeTimeIllegalColor
            if let Some(Node::Property(font)) = dir.find(KEY_STD_OPE_TIME_ILLEGAL_COLOR) {
                result.std_ope_time_illegal_color = ColorProp::from_str(&font.value)?;
            }

            // EkimeiLength
            if let Some(Node::Property(font)) = dir.find(KEY_EKIMEI_LENGTH) {
                result.ekimei_length = font.value.parse().map_err(|_| Error::InvalidNumber {
                    field: KEY_EKIMEI_LENGTH.to_string(),
                    value: font.value.to_string(),
                })?;
            }

            // JikokuhyouRessyaWidth
            if let Some(Node::Property(font)) = dir.find(KEY_JIKOKUHYOU_RESSYA_WIDTH) {
                result.jikokuhyou_ressya_width =
                    font.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_JIKOKUHYOU_RESSYA_WIDTH.to_string(),
                        value: font.value.to_string(),
                    })?;
            }

            // DiaRessyajouhouHyoujiEkiOrderKudari
            if let Some(Node::Property(order)) =
                dir.find(KEY_DIA_RESSYAJOUHOU_HYOUJI_EKI_ORDER_KUDARI)
            {
                result.dia_ressyajouhou_hyouji_eki_order_kudari =
                    order.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_DIA_RESSYAJOUHOU_HYOUJI_EKI_ORDER_KUDARI.to_string(),
                        value: order.value.to_string(),
                    })?;
            }

            // DiaRessyajouhouHyoujiEkiOrderNobori
            if let Some(Node::Property(order)) =
                dir.find(KEY_DIA_RESSYAJOUHOU_HYOUJI_EKI_ORDER_NOBORI)
            {
                result.dia_ressyajouhou_hyouji_eki_order_nobori =
                    order.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_DIA_RESSYAJOUHOU_HYOUJI_EKI_ORDER_NOBORI.to_string(),
                        value: order.value.to_string(),
                    })?;
            }

            // AnySecondIncDec1
            if let Some(Node::Property(order)) = dir.find(KEY_ANY_SECOND_INC_DEC1) {
                result.any_second_inc_dec_1 =
                    order.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_ANY_SECOND_INC_DEC1.to_string(),
                        value: order.value.to_string(),
                    })?;
            }

            // AnySecondIncDec2
            if let Some(Node::Property(order)) = dir.find(KEY_ANY_SECOND_INC_DEC2) {
                result.any_second_inc_dec_2 =
                    order.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_ANY_SECOND_INC_DEC2.to_string(),
                        value: order.value.to_string(),
                    })?;
            }

            // DisplayRessyamei
            result.display_ressyamei = true;
            if let Some(Node::Property(display)) = dir.find(KEY_DISPLAY_RESSYAMEI) {
                result.display_ressyamei = display.value != "0";
            }

            // DisplayOuterTerminalEkimeiOriginSide
            if let Some(Node::Property(display)) =
                dir.find(KEY_DISPLAY_OUTER_TERMINAL_EKIMEI_ORIGIN_SIDE)
            {
                result.display_outer_terminal_ekimei_origin_side = display.value == "1";
            }

            // DisplayOuterTerminalEkimeiTerminalSide
            if let Some(Node::Property(display)) =
                dir.find(KEY_DISPLAY_OUTER_TERMINAL_EKIMEI_TERMINAL_SIDE)
            {
                result.display_outer_terminal_ekimei_terminal_side = display.value == "1";
            }

            // DiagramDisplayOuterTerminal
            if let Some(Node::Property(display)) = dir.find(KEY_DIAGRAM_DISPLAY_OUTER_TERMINAL) {
                result.diagram_display_outer_terminal =
                    display.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_DIAGRAM_DISPLAY_OUTER_TERMINAL.to_string(),
                        value: display.value.to_string(),
                    })?;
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

#[cfg(test)]
mod tests {
    use super::{DisplayProperties, KEY_DISPLAY_RESSYAMEI};
    use crate::opt::{directory::Directory, node::Node, property::Property};

    fn property(name: &str, value: &str) -> Node {
        Node::Property(Property::new_with_value(name, value.to_string()))
    }

    fn display_prop_node(display_ressyamei: Option<&str>) -> Node {
        let mut values = vec![
            property("JikokuhyouFont", "PointTextHeight=9;Facename=Font"),
            property("DiaEkimeiFont", "PointTextHeight=9;Facename=Font"),
            property("DiaJikokuFont", "PointTextHeight=9;Facename=Font"),
            property("CommentFont", "PointTextHeight=9;Facename=Font"),
            property("JikokuhyouBackColor", "00FFFFFF"),
        ];
        if let Some(value) = display_ressyamei {
            values.push(property(KEY_DISPLAY_RESSYAMEI, value));
        }
        Node::Directory(Directory::new_with_value("DispProp", values))
    }

    fn display_ressyamei(node: &Node) -> Option<String> {
        let Node::Directory(dir) = node else {
            panic!("expected a directory");
        };
        match dir.find(KEY_DISPLAY_RESSYAMEI) {
            Some(Node::Property(property)) => Some(property.value.clone()),
            Some(_) => panic!("expected a property"),
            None => None,
        }
    }

    #[test]
    fn display_ressyamei_defaults_to_visible() {
        let parsed = DisplayProperties::try_from(&display_prop_node(None)).unwrap();

        assert_eq!(display_ressyamei(&parsed.to_node()).as_deref(), Some("1"));
    }

    #[test]
    fn display_ressyamei_zero_hides_train_names() {
        let parsed = DisplayProperties::try_from(&display_prop_node(Some("0"))).unwrap();

        assert_eq!(display_ressyamei(&parsed.to_node()).as_deref(), Some("0"));
    }

    #[test]
    fn display_ressyamei_values_other_than_zero_are_visible() {
        let parsed = DisplayProperties::try_from(&display_prop_node(Some("false"))).unwrap();

        assert_eq!(display_ressyamei(&parsed.to_node()).as_deref(), Some("1"));
    }

    #[test]
    fn outer_terminal_display_properties_are_parsed_and_written() {
        let mut node = display_prop_node(None);
        let Node::Directory(ref mut dir) = node else {
            panic!("expected a directory");
        };
        dir.values.extend([
            property("DisplayOuterTerminalEkimeiOriginSide", "1"),
            property("DisplayOuterTerminalEkimeiTerminalSide", "1"),
            property("DiagramDisplayOuterTerminal", "2"),
        ]);

        let parsed = DisplayProperties::try_from(&node).unwrap();

        assert_eq!(parsed.display_outer_terminal_ekimei_origin_side(), &true);
        assert_eq!(parsed.display_outer_terminal_ekimei_terminal_side(), &true);
        assert_eq!(parsed.diagram_display_outer_terminal(), &2);
        let Node::Directory(dir) = parsed.to_node() else {
            panic!("expected a directory");
        };
        for (name, value) in [
            ("DisplayOuterTerminalEkimeiOriginSide", "1"),
            ("DisplayOuterTerminalEkimeiTerminalSide", "1"),
            ("DiagramDisplayOuterTerminal", "2"),
        ] {
            match dir.find(name) {
                Some(Node::Property(property)) => assert_eq!(property.value, value),
                _ => panic!("expected {name} property"),
            }
        }
    }
}
