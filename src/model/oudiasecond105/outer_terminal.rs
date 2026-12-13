use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};

use crate::{
    model::error::Error,
    opt::{directory::Directory, node::Node, property::Property},
};

const KEY_OUTER_TERMINAL: &str = "OuterTerminal";
const KEY_OUTER_TERMINAL_EKIMEI: &str = "OuterTerminalEkimei";

/// 路線外発着駅を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct OuterTerminal {
    /// 路線外発着駅名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    name: String,
}
impl OuterTerminal {
    pub(crate) fn to_node(&self) -> Node {
        let mut values = vec![];
        if !self.name.is_empty() {
            values.push(property(KEY_OUTER_TERMINAL_EKIMEI, &self.name));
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
        } else {
            unreachable!()
        }

        Ok(result)
    }
}

fn property(name: &str, value: impl Into<String>) -> Node {
    Node::Property(Property::new_with_value(name, value.into()))
}
