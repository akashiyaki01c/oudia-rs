use crate::{
    model::error::Error,
    opt::{directory::Directory, node::Node, property::Property},
};
use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};

const KEY_EKI_TRACK: &str = "EkiTrack2";
const KEY_TRACK_NAME: &str = "TrackName";
const KEY_TRACK_RYAKUSYOU: &str = "TrackRyakusyou";
const KEY_TRACK_NOBORI_RYAKUSYOU: &str = "TrackNoboriRyakusyou";

/// 1つの駅番線を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct EkiTrack {
    /// 番線名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    track_name: String,
    /// 番線の略称名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ryakusyou: String,
    /// 上り方向で使用する番線略称
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    nobori_ryakusyou: String,
}
impl EkiTrack {
    pub(crate) fn to_node(&self) -> Node {
        let mut values = vec![
            property(KEY_TRACK_NAME, &self.track_name),
            property(KEY_TRACK_RYAKUSYOU, &self.ryakusyou),
        ];
        if !self.nobori_ryakusyou.is_empty() {
            values.push(property(KEY_TRACK_NOBORI_RYAKUSYOU, &self.nobori_ryakusyou));
        }

        Node::Directory(Directory::new_with_value(KEY_EKI_TRACK, values))
    }
}

impl TryFrom<&Node> for EkiTrack {
    type Error = Error;

    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let mut result = Self::default();

        if let Node::Property(_) = node {
            return Err(Error::NodeTypeError);
        } else if let Node::Directory(dir) = node {
            // TrackName
            if let Some(name) = dir.find(KEY_TRACK_NAME)
                && let Node::Property(name) = name
            {
                result.track_name = name.value.clone();
            }

            // TrackRyakusyou
            if let Some(ryakusyou) = dir.find(KEY_TRACK_RYAKUSYOU)
                && let Node::Property(ryakusyou) = ryakusyou
            {
                result.ryakusyou = ryakusyou.value.clone();
            }

            // TrackNoboriRyakusyou
            if let Some(ryakusyou) = dir.find(KEY_TRACK_NOBORI_RYAKUSYOU)
                && let Node::Property(ryakusyou) = ryakusyou
            {
                result.nobori_ryakusyou = ryakusyou.value.clone();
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
    use super::{EkiTrack, KEY_TRACK_NOBORI_RYAKUSYOU};
    use crate::opt::{directory::Directory, node::Node, property::Property};

    fn property(name: &str, value: &str) -> Node {
        Node::Property(Property::new_with_value(name, value.to_string()))
    }

    fn track_node(values: Vec<Node>) -> Node {
        Node::Directory(Directory::new_with_value("EkiTrack2", values))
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
    fn nobori_ryakusyou_is_parsed_and_written() {
        let parsed = EkiTrack::try_from(&track_node(vec![
            property("TrackName", "1番線"),
            property("TrackRyakusyou", "1"),
            property(KEY_TRACK_NOBORI_RYAKUSYOU, "降1"),
        ]))
        .unwrap();

        assert_eq!(parsed.nobori_ryakusyou(), "降1");
        assert_eq!(
            property_value(&parsed.to_node(), KEY_TRACK_NOBORI_RYAKUSYOU).as_deref(),
            Some("降1")
        );
    }

    #[test]
    fn absent_nobori_ryakusyou_is_not_written() {
        let parsed = EkiTrack::try_from(&track_node(vec![
            property("TrackName", "1番線"),
            property("TrackRyakusyou", "1"),
        ]))
        .unwrap();

        assert_eq!(
            property_value(&parsed.to_node(), KEY_TRACK_NOBORI_RYAKUSYOU),
            None
        );
    }
}
