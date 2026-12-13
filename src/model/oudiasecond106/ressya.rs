use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};
use std::{fmt, str::FromStr};

use crate::{
    model::{
        error::Error,
        oudiasecond106::{
            ekijikoku::Ekijikoku,
            operation::{OperationProperty, is_operation_property},
        },
    },
    opt::{directory::Directory, node::Node, property::Property},
};

const KEY_RESSYA: &str = "Ressya";
const KEY_HOUKOU: &str = "Houkou";
const KEY_SYUBETSU: &str = "Syubetsu";
const KEY_RESSYABANGOU: &str = "Ressyabangou";
const KEY_RESSYAMEI: &str = "Ressyamei";
const KEY_GOSUU: &str = "Gosuu";
const KEY_EKI_JIKOKU: &str = "EkiJikoku";
const KEY_BIKOU: &str = "Bikou";
const KEY_SYUBETSU_CHANGE: &str = "SyubetsuChange";

/// 1つの列車を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct Ressya {
    /// 列車の方向
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    houkou: Houkou,
    /// 列車種別のインデックス
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ressyasyubetsu_index: usize,
    /// 列車番号
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ressyabangou: String,
    /// 列車名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ressyamei: String,
    /// 号数
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    gousuu: String,
    /// 途中で種別が変更されるか
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    syubetsu_change: bool,
    /// 駅時刻のリスト
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ekijikoku: Vec<Ekijikoku>,
    /// 駅作業の一覧
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    operations: Vec<OperationProperty>,
    /// 備考
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    bikou: String,
}
impl Ressya {
    pub(crate) fn to_node(&self) -> Node {
        if self.houkou == Houkou::Null {
            return Node::Directory(Directory::new_with_value(KEY_RESSYA, vec![]));
        }
        let mut values = vec![
            property(KEY_HOUKOU, self.houkou.to_string()),
            property(KEY_SYUBETSU, self.ressyasyubetsu_index.to_string()),
        ];
        if !self.ressyabangou.is_empty() {
            values.push(property(KEY_RESSYABANGOU, &self.ressyabangou));
        }
        if !self.ressyamei.is_empty() {
            values.push(property(KEY_RESSYAMEI, &self.ressyamei));
        }
        if !self.gousuu.is_empty() {
            values.push(property(KEY_GOSUU, &self.gousuu));
        }
        if self.syubetsu_change {
            values.push(property(KEY_SYUBETSU_CHANGE, "1"));
        }
        values.push(property(
            KEY_EKI_JIKOKU,
            self.ekijikoku
                .iter()
                .map(Ekijikoku::to_oudia_string)
                .collect::<Vec<_>>()
                .join(","),
        ));
        values.extend(self.operations.iter().map(|operations| {
            Node::Property(Property {
                name: operations.name(),
                value: operations.to_oudia_string(),
            })
        }));
        if !self.bikou.is_empty() {
            values.push(property(KEY_BIKOU, &self.bikou));
        }
        Node::Directory(Directory::new_with_value(KEY_RESSYA, values))
    }
}

impl TryFrom<&Node> for Ressya {
    type Error = Error;

    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let mut result = Self::default();

        if let Node::Property(_) = node {
            return Err(Error::NodeTypeError);
        } else if let Node::Directory(dir) = node {
            // Houkou
            if let Some(Node::Property(houkou)) = dir.find(KEY_HOUKOU) {
                result.houkou = Houkou::from_str(&houkou.value)?;
            } else {
                result.houkou = Houkou::Null;
                return Ok(result);
            }

            // Syubetsu
            if let Some(Node::Property(syubetsu)) = dir.find(KEY_SYUBETSU) {
                result.ressyasyubetsu_index =
                    syubetsu.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_SYUBETSU.to_string(),
                        value: syubetsu.value.to_string(),
                    })?;
            }

            // Ressyabangou
            if let Some(Node::Property(ressyabangou)) = dir.find(KEY_RESSYABANGOU) {
                result.ressyabangou = ressyabangou.value.to_string();
            }

            // Ressyamei
            if let Some(Node::Property(ressyamei)) = dir.find(KEY_RESSYAMEI) {
                result.ressyamei = ressyamei.value.to_string();
            }

            // Gosuu
            if let Some(Node::Property(gosuu)) = dir.find(KEY_GOSUU) {
                result.gousuu = gosuu.value.to_string();
            }

            // SyubetsuChange
            if let Some(Node::Property(syubetsu_change)) = dir.find(KEY_SYUBETSU_CHANGE) {
                result.syubetsu_change = syubetsu_change.value == "1";
            }

            // Ekijikoku
            if let Some(Node::Property(ekijikoku)) = dir.find(KEY_EKI_JIKOKU) {
                let ekijikoku: Result<Vec<Ekijikoku>, Error> = ekijikoku
                    .value
                    .split(",")
                    .map(Ekijikoku::from_str)
                    .collect();
                result.ekijikoku = ekijikoku?;
            }

            // Operation{駅順}A / Operation{駅順}B
            for node in &dir.values {
                if is_operation_property(node) {
                    let Node::Property(property) = node else {
                        unreachable!()
                    };
                    result.operations.push(OperationProperty::try_from((
                        property.name.as_str(),
                        property.value.as_str(),
                    ))?);
                }
            }

            // Bikou
            if let Some(Node::Property(bikou)) = dir.find(KEY_BIKOU) {
                result.bikou = bikou.value.to_string();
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

const KEY_KUDARI: &str = "Kudari";
const KEY_NOBORI: &str = "Nobori";

/// 列車の運転方向を表す列挙体
#[derive(Debug, Default, PartialEq, Clone)]
pub enum Houkou {
    #[default]
    Kudari,
    Nobori,
    Null,
}
impl FromStr for Houkou {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            KEY_KUDARI => Ok(Self::Kudari),
            KEY_NOBORI => Ok(Self::Nobori),
            _ => Err(Error::InvalidEnum {
                field: "Houkou".to_string(),
                value: value.to_string(),
            }),
        }
    }
}

impl fmt::Display for Houkou {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            Houkou::Kudari => formatter.write_str(KEY_KUDARI),
            Houkou::Nobori => formatter.write_str(KEY_NOBORI),
            Houkou::Null => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Ressya;
    use crate::opt::{directory::Directory, node::Node, property::Property};

    fn property(name: &str, value: &str) -> Node {
        Node::Property(Property::new_with_value(name, value.to_string()))
    }

    fn ressya_node(values: Vec<Node>) -> Node {
        let mut all = vec![property("Houkou", "Kudari")];
        all.extend(values);
        Node::Directory(Directory::new_with_value("Ressya", all))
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
    fn syubetsu_change_is_parsed_and_written() {
        let parsed = Ressya::try_from(&ressya_node(vec![property("SyubetsuChange", "1")])).unwrap();

        assert!(*parsed.syubetsu_change());
        assert_eq!(
            property_value(&parsed.to_node(), "SyubetsuChange").as_deref(),
            Some("1")
        );
    }

    #[test]
    fn disabled_syubetsu_change_is_not_written() {
        let parsed = Ressya::try_from(&ressya_node(vec![])).unwrap();

        assert!(!*parsed.syubetsu_change());
        assert_eq!(property_value(&parsed.to_node(), "SyubetsuChange"), None);
    }

    #[test]
    fn operation_properties_are_parsed_and_written() {
        let parsed = Ressya::try_from(&ressya_node(vec![
            property("Operation0B", "3/1230$123"),
            property("Operation0A", "0/1$1230/1245$1"),
        ]))
        .unwrap();

        assert_eq!(parsed.operations().len(), 2);
        assert_eq!(parsed.operations()[0].key(), "0B");
        assert_eq!(parsed.operations()[1].key(), "0A");
        let node = parsed.to_node();
        assert_eq!(
            property_value(&node, "Operation0B").as_deref(),
            Some("3/1230$123")
        );
        assert_eq!(
            property_value(&node, "Operation0A").as_deref(),
            Some("0/1$1230/1245$1")
        );
    }

    #[test]
    fn operation_number_is_not_written() {
        let parsed =
            Ressya::try_from(&ressya_node(vec![property("OperationNumber", "123")])).unwrap();

        assert!(parsed.operations().is_empty());
        assert_eq!(property_value(&parsed.to_node(), "OperationNumber"), None);
    }
}
