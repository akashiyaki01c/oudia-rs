use crate::{
    model::{
        error::Error,
        oudiasecond106::{disp_prop::DisplayProperties, rosen::Rosen},
    },
    opt::{directory::Directory, node::Node, property::Property, serialize::serialize_node},
};
use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};

const FILE_TYPE_VERSION: &str = "OuDiaSecond.1.06";
const KEY_FILE_TYPE: &str = "FileType";
const KEY_ROSEN: &str = "Rosen";
const KEY_DISP_PROP: &str = "DispProp";
const KEY_FILE_TYPE_APP_COMMENT: &str = "FileTypeAppComment";

/// 1つのOuDiaファイルを表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct RosenFileData {
    /// 路線
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    rosen: Rosen,
    /// ダイヤグラムファイルの表示設定
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    disp_prop: DisplayProperties,
    /// 作成されたアプリ名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    file_type_app_comment: String,
}
impl RosenFileData {
    /// OuDiaのプロパティツリーへ変換します。
    pub fn to_node(&self) -> Node {
        Node::Directory(Directory::new_with_value(
            "ROOT",
            vec![
                Node::Property(Property::new_with_value(
                    KEY_FILE_TYPE,
                    FILE_TYPE_VERSION.to_string(),
                )),
                self.rosen.to_node(),
                self.disp_prop.to_node(),
                Node::Property(Property::new_with_value(
                    KEY_FILE_TYPE_APP_COMMENT,
                    self.file_type_app_comment.clone(),
                )),
            ],
        ))
    }

    /// OuDiaテキスト形式で書き出します。改行コードはCRLFです。
    pub fn to_oudia_string(&self) -> String {
        let Node::Directory(root) = self.to_node() else {
            unreachable!();
        };
        let mut result = String::new();
        for node in &root.values {
            if !result.is_empty() && !result.ends_with("\r\n") {
                result.push_str("\r\n");
            }
            result.push_str(&serialize_node(node));
            if !result.ends_with("\r\n") {
                result.push_str("\r\n");
            }
        }
        result
    }

    /// UTF-8バイト列で書き出します。
    pub fn to_oudia_bytes(&self) -> Vec<u8> {
        let text = self.to_oudia_string();
        let encoded = text.as_bytes();
        encoded.to_owned()
    }
}

impl TryFrom<&Node> for RosenFileData {
    type Error = Error;

    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let mut result = Self::default();

        if let Node::Property(_) = node {
            return Err(Error::NodeTypeError);
        } else if let Node::Directory(dir) = node {
            // FileType
            let Some(Node::Property(version)) = dir.find(KEY_FILE_TYPE) else {
                return Err(Error::InvalidVersion);
            };
            if version.value != FILE_TYPE_VERSION {
                return Err(Error::InvalidVersion);
            }

            // Rosen
            if let Some(rosen) = dir.find(KEY_ROSEN) {
                result.rosen = Rosen::try_from(rosen)?;
            } else {
                return Err(Error::KeyIsNotFound(KEY_ROSEN.to_string()));
            }

            // DispProp
            if let Some(disp_prop) = dir.find(KEY_DISP_PROP) {
                result.disp_prop = DisplayProperties::try_from(disp_prop)?;
            } else {
                return Err(Error::KeyIsNotFound(KEY_DISP_PROP.to_string()));
            }

            // FileTypeAppComment
            if let Some(Node::Property(file_type_app_comment)) = dir.find(KEY_FILE_TYPE_APP_COMMENT)
            {
                result.file_type_app_comment = file_type_app_comment.value.clone();
            }
        } else {
            unreachable!()
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::RosenFileData;
    use crate::opt::{deserialize::deserialize_node, directory::Directory, node::Node};

    fn first_difference(left: &Node, right: &Node, path: &str) -> Option<String> {
        match (left, right) {
            (Node::Property(left), Node::Property(right)) => {
                if left.name != right.name {
                    return Some(format!("{path}.name: {:?} != {:?}", left.name, right.name));
                }
                if left.value != right.value {
                    return Some(format!(
                        "{path}.value: {:?} != {:?}",
                        left.value, right.value
                    ));
                }
            }
            (Node::Directory(left), Node::Directory(right)) => {
                if left.name != right.name {
                    return Some(format!("{path}.name: {:?} != {:?}", left.name, right.name));
                }
                if left.values.len() != right.values.len() {
                    return Some(format!(
                        "{path}({}).len: {} != {}",
                        left.name,
                        left.values.len(),
                        right.values.len()
                    ));
                }
                for (index, (left, right)) in left.values.iter().zip(&right.values).enumerate() {
                    if let Some(difference) =
                        first_difference(left, right, &format!("{path}[{index}]"))
                    {
                        return Some(difference);
                    }
                }
            }
            _ => return Some(format!("{path}: node types differ")),
        }
        None
    }

    fn fixture_106() -> String {
        let data = include_bytes!("../../../test_data/OuDiaSecond101.oud2");
        let (text, _, _) = encoding_rs::SHIFT_JIS.decode(data);
        let text = text
            .replace("FileType=OuDiaSecond.1.02", "FileType=OuDiaSecond.1.06")
            .replace(
                "DiagramDgrYZahyouKyoriDefault=60\r\nComment=\r\n",
                "DiagramDgrYZahyouKyoriDefault=60\r\nEnableOperation=2\r\nKudariDiaAlias=下り\r\nNoboriDiaAlias=上り\r\nComment=\r\n",
            )
            .replace(
                "AnySecondIncDec2=15\r\n",
                "AnySecondIncDec2=15\r\nDisplayRessyamei=0\r\nDisplayOuterTerminalEkimeiOriginSide=1\r\nDisplayOuterTerminalEkimeiTerminalSide=1\r\nDiagramDisplayOuterTerminal=2\r\n",
            )
            .replace(
                "DownMain=1\r\nUpMain=2\r\nEkiTrack2Cont.",
                "DownMain=1\r\nUpMain=2\r\nBrunchOpposite=1\r\nLoopOpposite=1\r\nEkiTrack2Cont.",
            )
            .replacen(
                "TrackName=1番線\r\nTrackRyakusyou=1\r\n.\r\n",
                "TrackName=1番線\r\nTrackRyakusyou=1\r\nTrackNoboriRyakusyou=降1\r\n.\r\n",
                1,
            )
            .replacen(
                "TrackName=2番線\r\nTrackRyakusyou=2\r\n.\r\n.\r\n.\r\nEki.\r\nEkimei=西神南",
                "TrackName=2番線\r\nTrackRyakusyou=2\r\n.\r\n.\r\nOuterTerminal.\r\nOuterTerminalEkimei=西神中央外\r\nOuterTerminalJikokuRyaku=西中央外\r\nOuterTerminalDiaRyaku=西外\r\n.\r\nNextEkiDistance=120\r\nJikokuhyouTrackOmit=1\r\nJikokuhyouOperationOrigin=2\r\nJikokuhyouOperationTerminal=3\r\nJikokuhyouJikokuDisplayKudari=1,0\r\nJikokuhyouJikokuDisplayNobori=0,1\r\nJikokuhyouSyubetsuChangeDisplayKudari=1,2\r\nJikokuhyouSyubetsuChangeDisplayNobori=2,1\r\n.\r\nEki.\r\nEkimei=西神南",
                1,
            )
            .replacen(
                "Ekimei=西神中央\r\nEkijikokukeisiki=",
                "Ekimei=西神中央\r\nEkimeiJikokuRyaku=西中央\r\nEkijikokukeisiki=",
                1,
            )
            .replace(
                "StopMarkDrawType=EStopMarkDrawType_DrawOnStop\r\n",
                "StopMarkDrawType=EStopMarkDrawType_DrawOnStop\r\nParentSyubetsuIndex=0\r\n",
            )
            .replacen(
                "Ressyamei=01\r\nEkiJikoku=,,,,,1;523,",
                "Ressyamei=01\r\nSyubetsuChange=1\r\nEkiJikoku=,,,,,1;523$1,",
                1,
            )
            .replacen(
                "EkiJikoku=,,,,,1;523$1,1;525,1;528,1;530,1;533,1;534,1;536,1;538,1;540,1;541,1;544/544,1;552/\r\n",
                "EkiJikoku=,,,,,1;523$1,1;525,1;528,1;530,1;533,1;534,1;536,1;538,1;540,1;541,1;544/544,1;552/\r\nOperation5B=0/1$523/530$1,5/540\r\nOperation6A=3/523$123;456\r\nOperation7B=1/1$600\r\nOperation7.0B=5/600\r\nOperation8A=2/2$5/610\r\nOperation9B=4/1$620/630$789\r\n",
                1,
            );
        let mut filtered = String::with_capacity(text.len());
        for line in text.split_inclusive("\r\n") {
            if !line.starts_with("RessyaTrack=") {
                filtered.push_str(line);
            }
        }
        filtered
    }

    #[test]
    fn oudia_text_can_be_read_after_writing() {
        let text = fixture_106();
        let nodes = deserialize_node(&text).unwrap();
        let file = RosenFileData::try_from(&Node::Directory(Directory::new_with_value(
            "ROOT",
            nodes.clone(),
        )))
        .unwrap();

        let written = file.to_oudia_string();
        if text != written {
            let difference = text
                .bytes()
                .zip(written.bytes())
                .position(|(left, right)| left != right)
                .unwrap_or_else(|| text.len().min(written.len()));
            let input_context: String = text
                .chars()
                .skip(difference.saturating_sub(40))
                .take(80)
                .collect();
            let output_context: String = written
                .chars()
                .skip(difference.saturating_sub(40))
                .take(80)
                .collect();
            panic!(
                "serialized text differs at byte {difference}: input_len={}, output_len={}, input={input_context:?}, output={output_context:?}",
                text.len(),
                written.len(),
            );
        }
        let written_nodes = deserialize_node(&written).unwrap();
        RosenFileData::try_from(&Node::Directory(Directory::new_with_value(
            "ROOT",
            written_nodes.clone(),
        )))
        .unwrap();
        assert_eq!(nodes.len(), written_nodes.len());
        for (index, (input, output)) in nodes.iter().zip(&written_nodes).enumerate() {
            assert_eq!(
                first_difference(input, output, &format!("root[{index}]")),
                None
            );
        }
    }
}
