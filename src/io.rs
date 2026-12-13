use crate::{
    model::{OuDiaFile, error::Error},
    opt::{
        deserialize::{deserialize_node, deserialize_node_with_locations},
        directory::Directory,
        node::Node,
        source::{
            LocatedNode, NodePath, find_location, find_location_by_name,
            find_parent_location_for_missing, root_location,
        },
    },
};
use std::fmt;

/// OuDiaファイルの読み込みに失敗した位置付きエラー。
#[derive(Debug)]
pub struct DeserializeError {
    pub error: Error,
    /// 1-based の入力行番号。
    pub line: Option<usize>,
    /// エラーが発生したノードのパス。モデル変換エラーへの接続時に設定されます。
    pub path: Option<NodePath>,
}

impl fmt::Display for DeserializeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.error)?;
        if let Some(line) = self.line {
            write!(formatter, " (line {line})")?;
        }
        if let Some(path) = &self.path {
            write!(formatter, " at {path}")?;
        }
        Ok(())
    }
}

impl std::error::Error for DeserializeError {}

/// OuDiaFile構造体のデータをOuPropertiesText形式として出力する関数
pub fn serialize_oudia(data: &OuDiaFile) -> Vec<u8> {
    match data {
        OuDiaFile::OuDia102(rosen_file_data) => rosen_file_data.to_oudia_bytes(),
        OuDiaFile::OuDiaSecond100(rosen_file_data) => rosen_file_data.to_oudia_bytes(),
        OuDiaFile::OuDiaSecond101(rosen_file_data) => rosen_file_data.to_oudia_bytes(),
        OuDiaFile::OuDiaSecond102(rosen_file_data) => rosen_file_data.to_oudia_bytes(),
        OuDiaFile::OuDiaSecond103(rosen_file_data) => rosen_file_data.to_oudia_bytes(),
        OuDiaFile::OuDiaSecond104(rosen_file_data) => rosen_file_data.to_oudia_bytes(),
        OuDiaFile::OuDiaSecond105(rosen_file_data) => rosen_file_data.to_oudia_bytes(),
        OuDiaFile::OuDiaSecond106(rosen_file_data) => rosen_file_data.to_oudia_bytes(),
    }
}

fn decode_shift_jis(value: &[u8]) -> Result<std::borrow::Cow<'_, str>, Error> {
    let (decoded, _, had_errors) = encoding_rs::SHIFT_JIS.decode(value);
    if had_errors {
        Err(Error::InvalidFileFormat(
            crate::opt::error::Error::UndecodedText,
        ))
    } else {
        Ok(decoded)
    }
}

fn decode_oudia(value: &[u8]) -> Result<std::borrow::Cow<'_, str>, Error> {
    let value_without_utf8_bom = value.strip_prefix(b"\xef\xbb\xbf").unwrap_or(value);
    let first_line = value_without_utf8_bom
        .split(|byte| *byte == b'\r' || *byte == b'\n')
        .next()
        .unwrap_or_default();

    // OuDiaSecond 1.03以降はUTF-8、それ以前のOuDia/OuDiaSecondはShift_JIS。
    if matches!(
        first_line,
        b"FileType=OuDiaSecond.1.03"
            | b"FileType=OuDiaSecond.1.04"
            | b"FileType=OuDiaSecond.1.05"
            | b"FileType=OuDiaSecond.1.06"
    ) {
        return std::str::from_utf8(value_without_utf8_bom)
            .map(std::borrow::Cow::Borrowed)
            .map_err(|_| Error::InvalidFileFormat(crate::opt::error::Error::UndecodedText));
    }

    if first_line.starts_with(b"FileType=OuDiaSecond") || first_line.starts_with(b"FileType=OuDia.")
    {
        return decode_shift_jis(value);
    }

    if let Ok(decoded) = std::str::from_utf8(value_without_utf8_bom) {
        return Ok(std::borrow::Cow::Borrowed(decoded));
    }

    decode_shift_jis(value)
}

/// OuDiaファイルのバイト列を解釈し、OuDiaFile構造体に変換する関数
pub fn deserialize_oudia(value: &[u8]) -> Result<OuDiaFile, Error> {
    let value = decode_oudia(value)?;
    let node = deserialize_node(&value)?;
    let file = Directory::new_with_value("ROOT", node);

    let file_version = file.find("FileType").ok_or(Error::InvalidVersion)?;
    let Node::Property(file_version) = file_version else {
        return Err(Error::InvalidVersion);
    };
    let file_version: &str = &file_version.value.to_string();

    let file = Node::Directory(file);
    match file_version {
        "OuDia.1.02" => Ok(OuDiaFile::OuDia102(
            crate::model::oudia102::RosenFileData::try_from(&file)?,
        )),
        "OuDiaSecond.1.00" => Ok(OuDiaFile::OuDiaSecond100(
            crate::model::oudiasecond100::RosenFileData::try_from(&file)?,
        )),
        "OuDiaSecond.1.01" => Ok(OuDiaFile::OuDiaSecond101(
            crate::model::oudiasecond101::RosenFileData::try_from(&file)?,
        )),
        "OuDiaSecond.1.02" => Ok(OuDiaFile::OuDiaSecond102(
            crate::model::oudiasecond102::RosenFileData::try_from(&file)?,
        )),
        "OuDiaSecond.1.03" => Ok(OuDiaFile::OuDiaSecond103(
            crate::model::oudiasecond103::RosenFileData::try_from(&file)?,
        )),
        "OuDiaSecond.1.04" => Ok(OuDiaFile::OuDiaSecond104(
            crate::model::oudiasecond104::RosenFileData::try_from(&file)?,
        )),
        "OuDiaSecond.1.05" => Ok(OuDiaFile::OuDiaSecond105(
            crate::model::oudiasecond105::RosenFileData::try_from(&file)?,
        )),
        "OuDiaSecond.1.06" => Ok(OuDiaFile::OuDiaSecond106(
            crate::model::oudiasecond106::RosenFileData::try_from(&file)?,
        )),
        _ => Err(Error::InvalidVersion),
    }
}

/// OuDiaファイルを位置情報付きで解釈し、OuDiaFile構造体に変換します。
pub fn deserialize_oudia_with_diagnostics(value: &[u8]) -> Result<OuDiaFile, DeserializeError> {
    let value = decode_oudia(value).map_err(|error| DeserializeError {
        error,
        line: None,
        path: None,
    })?;
    let located_nodes =
        deserialize_node_with_locations(&value).map_err(|error| DeserializeError {
            error: Error::InvalidFileFormat(error.error),
            line: Some(error.line),
            path: None,
        })?;
    let node = located_nodes
        .iter()
        .map(|located| located.node.clone())
        .collect();
    let file = Directory::new_with_value("ROOT", node);

    let file_version = file.find("FileType").ok_or_else(|| {
        let location = root_location(&located_nodes);
        DeserializeError {
            error: Error::InvalidVersion,
            line: location.as_ref().map(|location| location.line),
            path: location.map(|location| location.path),
        }
    })?;
    let Node::Property(file_version) = file_version else {
        let location = find_location_by_name(&located_nodes, "FileType")
            .or_else(|| root_location(&located_nodes));
        return Err(DeserializeError {
            error: Error::InvalidVersion,
            line: location.as_ref().map(|location| location.line),
            path: location.map(|location| location.path),
        });
    };
    let file_version = file_version.value.clone();
    let file = Node::Directory(file);
    let result = match file_version.as_str() {
        "OuDia.1.02" => {
            crate::model::oudia102::RosenFileData::try_from(&file).map(OuDiaFile::OuDia102)
        }
        _ => Err(Error::InvalidVersion),
    };
    result.map_err(|error| {
        let location = find_model_error_location(&located_nodes, &error);
        DeserializeError {
            error,
            line: location.as_ref().map(|location| location.line),
            path: location.map(|location| location.path),
        }
    })
}

fn find_model_error_location(
    nodes: &[LocatedNode],
    error: &Error,
) -> Option<crate::opt::source::NodeLocation> {
    match error {
        Error::InvalidValue(name, value) => find_location(
            nodes,
            |node| matches!(node, Node::Property(property) if property.name == *name && property.value == *value),
        ),
        Error::EmptyValue(name) => find_location(
            nodes,
            |node| matches!(node, Node::Property(property) if property.name == *name && property.value.is_empty()),
        ),
        Error::InvalidNumber { field, value } | Error::InvalidEnum { field, value } => {
            let name = field.split('.').next().unwrap_or(field);
            find_location(nodes, |node| {
                matches!(node, Node::Property(property) if property.name == name && property.value == *value)
            })
            .or_else(|| find_location_by_name(nodes, name))
        }
        Error::ExpectedArray(name) => find_location_by_name(nodes, name),
        Error::KeyIsNotFound(name) => {
            let parent_name = match name.as_str() {
                "DiaName" | "Kudari" | "Nobori" => "Dia",
                "Ekimei" | "Ekijikokukeisiki" | "Ekikibo" => "Eki",
                "Syubetsumei" => "Ressyasyubetsu",
                "Houkou" => "Ressya",
                "Rosen" | "DispProp" => return root_location(nodes),
                _ => return None,
            };
            find_parent_location_for_missing(nodes, name, parent_name)
        }
        Error::NodeTypeError | Error::InvalidVersion => root_location(nodes),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{decode_oudia, deserialize_oudia, serialize_oudia};

    #[test]
    fn decodes_second_100_to_102_as_shift_jis() {
        let text = "FileType=OuDiaSecond.1.02\r\nRosenmei=日本語\r\n";
        let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode(text);

        assert_eq!(decode_oudia(&bytes).unwrap(), text);
    }

    #[test]
    fn decodes_second_103_and_later_as_utf8() {
        for version in ["1.03", "1.04", "1.05", "1.06"] {
            let text = format!("FileType=OuDiaSecond.{version}\r\nRosenmei=日本語\r\n");

            assert_eq!(decode_oudia(text.as_bytes()).unwrap(), text);
        }
    }

    #[test]
    fn reads_and_writes_shift_jis_second_files() {
        for (path, bytes) in [
            (
                "OuDiaSecond100.oud2",
                include_bytes!("../test_data/OuDiaSecond100.oud2").as_slice(),
            ),
            (
                "OuDiaSecond101.oud2",
                include_bytes!("../test_data/OuDiaSecond101.oud2").as_slice(),
            ),
        ] {
            let data = deserialize_oudia(bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
            assert_eq!(serialize_oudia(&data), bytes, "{path}");
        }
    }
}
