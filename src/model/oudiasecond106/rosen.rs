use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};

use crate::{
    model::{
        error::Error,
        oudiasecond106::{dia::Dia, eki::Station, jikoku::Jikoku, ressyasyubetsu::Ressyasyubetsu},
    },
    opt::{directory::Directory, node::Node, property::Property},
};

/// 路線を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct Rosen {
    /// 路線名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    rosenmei: String,
    /// 駅の一覧
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    eki: Vec<Station>,
    /// 列車種別の一覧
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ressyasyubetsu: Vec<Ressyasyubetsu>,
    /// 時刻表の一覧
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia: Vec<Dia>,
    /// ダイヤグラムの起点時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    kiten_jikoku: Option<Jikoku>,
    /// ダイヤグラムにおける駅間座標の既定値
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    diagram_dgr_y_zahyou_kyori_default: usize,
    /// 運用機能の動作モード (0=無効, 1=簡易モード, 2=通常モード)
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    enable_operation: usize,
    /// 下り時刻表ビューの別名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    kudari_dia_alias: String,
    /// 上り時刻表ビューの別名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    nobori_dia_alias: String,
    ///　コメント
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    comment: String,
}
impl Rosen {
    pub(crate) fn to_node(&self) -> Node {
        let mut values = vec![property("Rosenmei", &self.rosenmei)];
        values.extend(self.eki.iter().map(Station::to_node));
        values.extend(self.ressyasyubetsu.iter().map(Ressyasyubetsu::to_node));
        values.extend(self.dia.iter().map(|dia| dia.to_node()));
        values.push(property(
            "KitenJikoku",
            self.kiten_jikoku
                .map(Jikoku::to_oudia_string)
                .unwrap_or_default(),
        ));
        values.push(property(
            "DiagramDgrYZahyouKyoriDefault",
            self.diagram_dgr_y_zahyou_kyori_default.to_string(),
        ));
        if self.enable_operation != 0 {
            values.push(property(
                "EnableOperation",
                self.enable_operation.to_string(),
            ));
        }
        if !self.kudari_dia_alias.is_empty() {
            values.push(property("KudariDiaAlias", &self.kudari_dia_alias));
        }
        if !self.nobori_dia_alias.is_empty() {
            values.push(property("NoboriDiaAlias", &self.nobori_dia_alias));
        }
        values.push(property("Comment", &self.comment));
        Node::Directory(Directory::new_with_value("Rosen", values))
    }
}

impl TryFrom<&Node> for Rosen {
    type Error = Error;

    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let mut result = Self::default();

        if let Node::Property(_) = node {
            return Err(Error::NodeTypeError);
        } else if let Node::Directory(dir) = node {
            // Rosenmei
            if let Some(rosenmei) = dir.find("Rosenmei")
                && let Node::Property(rosenmei) = rosenmei
            {
                result.rosenmei = rosenmei.value.clone();
            }

            // Eki[]
            for node in dir.find_all("Eki") {
                result.eki.push(Station::try_from(node)?);
            }

            // Ressyasyubetsu[]
            for node in dir.find_all("Ressyasyubetsu") {
                result.ressyasyubetsu.push(Ressyasyubetsu::try_from(node)?);
            }

            // Dia[]
            for node in dir.find_all("Dia") {
                result.dia.push(Dia::try_from(node)?);
            }

            // KitenJikoku
            if let Some(kitenjikoku) = dir.find("KitenJikoku")
                && let Node::Property(kitenjikoku) = kitenjikoku
            {
                result.kiten_jikoku = Jikoku::optional_from_str(&kitenjikoku.value)?;
            }

            // DiagramDgrYZahyouKyoriDefault
            result.diagram_dgr_y_zahyou_kyori_default = 60;
            if let Some(zahyou_kyori) = dir.find("DiagramDgrYZahyouKyoriDefault")
                && let Node::Property(zahyou_kyori) = zahyou_kyori
            {
                result.diagram_dgr_y_zahyou_kyori_default =
                    zahyou_kyori
                        .value
                        .parse()
                        .map_err(|_| Error::InvalidNumber {
                            field: "DiagramDgrYZahyouKyoriDefault".to_string(),
                            value: zahyou_kyori.value.to_string(),
                        })?
            }

            // EnableOperation
            if let Some(enable_operation) = dir.find("EnableOperation")
                && let Node::Property(enable_operation) = enable_operation
            {
                result.enable_operation = enable_operation.value.parse().unwrap_or(0);
            }

            // KudariDiaAlias
            if let Some(Node::Property(alias)) = dir.find("KudariDiaAlias") {
                result.kudari_dia_alias = alias.value.clone();
            }

            // NoboriDiaAlias
            if let Some(Node::Property(alias)) = dir.find("NoboriDiaAlias") {
                result.nobori_dia_alias = alias.value.clone();
            }

            // Comment
            if let Some(comment) = dir.find("Comment")
                && let Node::Property(comment) = comment
            {
                result.comment = comment.value.clone();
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
    use super::Rosen;
    use crate::opt::{directory::Directory, node::Node, property::Property};

    fn property(name: &str, value: &str) -> Node {
        Node::Property(Property::new_with_value(name, value.to_string()))
    }

    fn rosen_node(values: Vec<Node>) -> Node {
        Node::Directory(Directory::new_with_value("Rosen", values))
    }

    fn property_value(node: &Node, name: &str) -> Option<String> {
        let Node::Directory(dir) = node else {
            panic!("expected a directory");
        };
        match dir.find(name) {
            Some(Node::Property(property)) => Some(property.value.clone()),
            Some(_) => panic!("expected a property"),
            None => None,
        }
    }

    #[test]
    fn enable_operation_modes_are_parsed_and_written() {
        for value in ["1", "2"] {
            let parsed =
                Rosen::try_from(&rosen_node(vec![property("EnableOperation", value)])).unwrap();

            assert_eq!(parsed.enable_operation(), &value.parse::<usize>().unwrap());
            assert_eq!(
                property_value(&parsed.to_node(), "EnableOperation").as_deref(),
                Some(value)
            );
        }
    }

    #[test]
    fn disabled_or_invalid_enable_operation_is_not_written() {
        for values in [
            vec![],
            vec![property("EnableOperation", "0")],
            vec![property("EnableOperation", "true")],
        ] {
            let parsed = Rosen::try_from(&rosen_node(values)).unwrap();

            assert_eq!(parsed.enable_operation(), &0);
            assert_eq!(property_value(&parsed.to_node(), "EnableOperation"), None);
        }
    }

    #[test]
    fn dia_aliases_are_parsed_and_written() {
        let parsed = Rosen::try_from(&rosen_node(vec![
            property("KudariDiaAlias", "下り"),
            property("NoboriDiaAlias", "上り"),
        ]))
        .unwrap();

        let node = parsed.to_node();
        assert_eq!(
            property_value(&node, "KudariDiaAlias").as_deref(),
            Some("下り")
        );
        assert_eq!(
            property_value(&node, "NoboriDiaAlias").as_deref(),
            Some("上り")
        );
        assert_eq!(parsed.kudari_dia_alias(), "下り");
        assert_eq!(parsed.nobori_dia_alias(), "上り");
    }
}
