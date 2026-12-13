use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};

use crate::{
    model::error::Error,
    opt::{directory::Directory, node::Node, property::Property},
};

const KEY_OUTER_TERMINAL: &str = "OuterTerminal";
const KEY_OUTER_TERMINAL_EKIMEI: &str = "OuterTerminalEkimei";
const KEY_OUTER_TERMINAL_JIKOKU_RYAKU: &str = "OuterTerminalJikokuRyaku";
const KEY_OUTER_TERMINAL_DIA_RYAKU: &str = "OuterTerminalDiaRyaku";

/// 路線外発着駅を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct OuterTerminal {
    /// 路線外発着駅名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    name: String,
    /// 時刻表ビュー用略称
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikoku_ryaku: String,
    /// ダイヤグラム用略称
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    dia_ryaku: String,
}
impl OuterTerminal {
    pub(crate) fn to_node(&self) -> Node {
        let mut values = vec![];
        if !self.name.is_empty() {
            values.push(property(KEY_OUTER_TERMINAL_EKIMEI, &self.name));
        }
        if !self.jikoku_ryaku.is_empty() {
            values.push(property(
                KEY_OUTER_TERMINAL_JIKOKU_RYAKU,
                &self.jikoku_ryaku,
            ));
        }
        if !self.dia_ryaku.is_empty() {
            values.push(property(KEY_OUTER_TERMINAL_DIA_RYAKU, &self.dia_ryaku));
        }
        Node::Directory(Directory::new_with_value(KEY_OUTER_TERMINAL, values))
    }
}

impl TryFrom<&Node> for OuterTerminal {
    type Error = Error;

    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let mut result = Self::default();

        if let Node::Property(_) = node {
            return Err(Error::NodeTypeError);
        } else if let Node::Directory(dir) = node {
            // OuterTerminalEkimei
            if let Some(ekimei) = dir.find(KEY_OUTER_TERMINAL_EKIMEI)
                && let Node::Property(ekimei) = ekimei
            {
                result.name = ekimei.value.clone();
            }

            // OuterTerminalJikokuRyaku
            if let Some(Node::Property(ryaku)) = dir.find(KEY_OUTER_TERMINAL_JIKOKU_RYAKU) {
                result.jikoku_ryaku = ryaku.value.clone();
            }

            // OuterTerminalDiaRyaku
            if let Some(Node::Property(ryaku)) = dir.find(KEY_OUTER_TERMINAL_DIA_RYAKU) {
                result.dia_ryaku = ryaku.value.clone();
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
    use super::OuterTerminal;
    use crate::opt::{directory::Directory, node::Node, property::Property};

    fn property(name: &str, value: &str) -> Node {
        Node::Property(Property::new_with_value(name, value.to_string()))
    }

    fn outer_terminal_node(values: Vec<Node>) -> Node {
        Node::Directory(Directory::new_with_value("OuterTerminal", values))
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
    fn ryaku_names_are_parsed_and_written() {
        let parsed = OuterTerminal::try_from(&outer_terminal_node(vec![
            property("OuterTerminalEkimei", "鳥屋洲"),
            property("OuterTerminalJikokuRyaku", "鳥"),
            property("OuterTerminalDiaRyaku", "T"),
        ]))
        .unwrap();

        assert_eq!(parsed.name(), "鳥屋洲");
        assert_eq!(parsed.jikoku_ryaku(), "鳥");
        assert_eq!(parsed.dia_ryaku(), "T");
        let node = parsed.to_node();
        assert_eq!(
            property_value(&node, "OuterTerminalJikokuRyaku").as_deref(),
            Some("鳥")
        );
        assert_eq!(
            property_value(&node, "OuterTerminalDiaRyaku").as_deref(),
            Some("T")
        );
    }

    #[test]
    fn absent_ryaku_names_are_not_written() {
        let parsed = OuterTerminal::try_from(&outer_terminal_node(vec![property(
            "OuterTerminalEkimei",
            "鳥屋洲",
        )]))
        .unwrap();

        let node = parsed.to_node();
        assert_eq!(property_value(&node, "OuterTerminalJikokuRyaku"), None);
        assert_eq!(property_value(&node, "OuterTerminalDiaRyaku"), None);
    }
}
