use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};

use crate::{
    model::{
        error::Error,
        oudia102::{dia::Dia, eki::Station, jikoku::Jikoku, ressyasyubetsu::Ressyasyubetsu},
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
    ///　コメント
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    comment: String,
}
impl Rosen {
    pub(crate) fn to_node(&self) -> Node {
        let mut values = vec![property("Rosenmei", &self.rosenmei)];
        values.extend(self.eki.iter().map(Station::to_node));
        values.extend(self.ressyasyubetsu.iter().map(Ressyasyubetsu::to_node));
        values.extend(self.dia.iter().map(Dia::to_node));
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
    use crate::{
        model::error::Error,
        opt::{directory::Directory, node::Node, property::Property},
    };

    fn property(name: &str, value: &str) -> Node {
        Node::Property(Property::new_with_value(name, value.to_string()))
    }

    #[test]
    fn parses_and_writes_basic_route_properties() {
        let node = Node::Directory(Directory::new_with_value(
            "Rosen",
            vec![
                property("Rosenmei", "Main line"),
                property("KitenJikoku", "1234"),
                property("DiagramDgrYZahyouKyoriDefault", "80"),
                property("Comment", "note"),
            ],
        ));

        assert_eq!(Rosen::try_from(&node).unwrap().to_node(), node);
    }

    #[test]
    fn uses_default_route_spacing_and_rejects_invalid_nodes() {
        let node = Node::Directory(Directory::new_with_value("Rosen", vec![]));
        let route = Rosen::try_from(&node).unwrap();
        assert!(matches!(route.to_node(), Node::Directory(_)));

        assert!(matches!(
            Rosen::try_from(&property("Rosen", "value")),
            Err(Error::NodeTypeError)
        ));
        assert!(matches!(
            Rosen::try_from(&Node::Directory(Directory::new_with_value(
                "Rosen",
                vec![property("DiagramDgrYZahyouKyoriDefault", "invalid")]
            ))),
            Err(Error::InvalidNumber { .. })
        ));
    }
}
