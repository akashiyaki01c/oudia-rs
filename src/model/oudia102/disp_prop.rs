use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};
use std::str::FromStr;

use crate::{
    model::{
        error::Error,
        oudia102::{color::ColorProp, font::FontProp},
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
const KEY_EKIMEI_LENGTH: &str = "EkimeiLength";
const KEY_JIKOKUHYOU_RESSYA_WIDTH: &str = "JikokuhyouRessyaWidth";
const KEY_DIA_RESSYAJOUHOU_HYOUJI_EKI_ORDER_KUDARI: &str = "DiaRessyajouhouHyoujiEkiOrderKudari";
const KEY_DIA_RESSYAJOUHOU_HYOUJI_EKI_ORDER_NOBORI: &str = "DiaRessyajouhouHyoujiEkiOrderNobori";

/// 時刻表のフォント設定数
const JIKOKUHYOUFONT_COUNT: usize = 8;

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
    ekimei_length: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_ressya_width: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_ressyajouhou_hyouji_eki_order_kudari: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_ressyajouhou_hyouji_eki_order_nobori: usize,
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
            property(KEY_EKIMEI_LENGTH, self.ekimei_length.to_string()),
            property(
                KEY_JIKOKUHYOU_RESSYA_WIDTH,
                self.jikokuhyou_ressya_width.to_string(),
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
    use super::DisplayProperties;
    use crate::{
        model::error::Error,
        opt::{directory::Directory, node::Node, property::Property},
    };

    fn property(name: &str, value: &str) -> Node {
        Node::Property(Property::new_with_value(name, value.to_string()))
    }

    fn valid_values() -> Vec<Node> {
        let mut values = (0..8)
            .map(|_| property("JikokuhyouFont", "Facename=Meiryo"))
            .collect::<Vec<_>>();
        values.extend([
            property("JikokuhyouVFont", "Facename=Meiryo"),
            property("DiaEkimeiFont", "Facename=Meiryo"),
            property("DiaJikokuFont", "Facename=Meiryo"),
            property("DiaRessyaFont", "Facename=Meiryo"),
            property("CommentFont", "Facename=Meiryo"),
            property("DiaMojiColor", "00112233"),
            property("DiaHaikeiColor", "00445566"),
            property("DiaRessyaColor", "00778899"),
            property("DiaJikuColor", "00AABBCC"),
            property("EkimeiLength", "10"),
            property("JikokuhyouRessyaWidth", "11"),
            property("DiaRessyajouhouHyoujiEkiOrderKudari", "12"),
            property("DiaRessyajouhouHyoujiEkiOrderNobori", "13"),
        ]);
        values
    }

    fn node(values: Vec<Node>) -> Node {
        Node::Directory(Directory::new_with_value("DispProp", values))
    }

    #[test]
    fn parses_and_writes_all_display_properties() {
        let display_properties = DisplayProperties::try_from(&node(valid_values())).unwrap();

        assert!(matches!(display_properties.to_node(), Node::Directory(_)));
    }

    #[test]
    fn rejects_missing_display_property_keys() {
        assert!(matches!(
            DisplayProperties::try_from(&Node::Property(Property::new_with_value(
                "DispProp",
                String::new()
            ))),
            Err(Error::NodeTypeError)
        ));
        assert!(matches!(
            DisplayProperties::try_from(&node(vec![])),
            Err(Error::KeyIsNotFound(_))
        ));

        for key in ["DiaEkimeiFont", "DiaJikokuFont", "CommentFont"] {
            let values = valid_values()
                .into_iter()
                .filter(|value| value.get_name() != key)
                .collect();
            assert!(matches!(
                DisplayProperties::try_from(&node(values)),
                Err(Error::KeyIsNotFound(_))
            ));
        }
    }

    #[test]
    fn rejects_invalid_display_property_numbers() {
        for key in [
            "EkimeiLength",
            "JikokuhyouRessyaWidth",
            "DiaRessyajouhouHyoujiEkiOrderKudari",
            "DiaRessyajouhouHyoujiEkiOrderNobori",
        ] {
            let mut values = valid_values()
                .into_iter()
                .filter(|value| value.get_name() != key)
                .collect::<Vec<_>>();
            values.push(property(key, "invalid"));
            assert!(matches!(
                DisplayProperties::try_from(&node(values)),
                Err(Error::InvalidNumber { .. })
            ));
        }
    }
}
