use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};

use crate::{
    model::{error::Error, oudiasecond106::jikoku::Jikoku},
    opt::node::Node,
};

/// 1つの駅作業プロパティを表す構造体
///
/// Property名の `Operation` に続く部分を `key` に保持します。
/// 例えば `Operation3A` は `key` が `3A`、`Operation3.0B` は `key` が `3.0B` です。
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct OperationProperty {
    /// `Operation` に続くキー
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    key: String,
    /// 作業の一覧
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    operations: Vec<Sagyou>,
}

impl OperationProperty {
    /// プロパティ名を返します。
    pub fn name(&self) -> String {
        format!("Operation{}", self.key)
    }

    /// プロパティ値を返します。
    pub fn to_oudia_string(&self) -> String {
        self.operations
            .iter()
            .map(Sagyou::to_oudia_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

impl TryFrom<(&str, &str)> for OperationProperty {
    type Error = Error;

    fn try_from((name, value): (&str, &str)) -> Result<Self, Self::Error> {
        let key = name
            .strip_prefix("Operation")
            .ok_or_else(|| Error::InvalidValue(name.to_string(), value.to_string()))?;
        let operations = value
            .split(',')
            .map(Sagyou::from_str)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            key: key.to_string(),
            operations,
        })
    }
}

/// 駅作業を表す
#[derive(Debug, Default, PartialEq, Clone)]
pub enum Sagyou {
    /// 入換を表す
    Irekae(IrekaeSagyou),
    /// 増結を表す
    Zouketsu(ZouketsuSagyou),
    /// 解結を表す
    Kaiketsu(KaiketsuSagyou),
    /// 出区入区を表す
    Shutsunyuu(ShutsunyuuSagyou),
    /// 路線外始発終着を表す
    OuterTerminal(OuterTerminalSagyou),
    /// 前次列車接続を表す
    Junction(JunctionSagyou),
    /// 作業が無いことを表す。
    #[default]
    None,
}

impl Sagyou {
    fn from_str(value: &str) -> Result<Self, Error> {
        let (kind, rest) = value.split_once('/').ok_or_else(|| Error::InvalidFormat {
            context: "Operation".to_string(),
            value: value.to_string(),
        })?;

        let (argument, rest) = rest.split_once('$').unwrap_or((rest, ""));

        match kind {
            "0" => {
                let (departure_time, rest) = rest.split_once('/').unwrap_or((rest, ""));
                let (arrival_time, display_arrival_time) =
                    rest.split_once('$').unwrap_or((rest, ""));

                Ok(Self::Irekae(IrekaeSagyou {
                    track_index: parse_number("Operation.Irekae.track_index", argument)?,
                    departure_time: Jikoku::optional_from_str(departure_time)?,
                    arrival_time: Jikoku::optional_from_str(arrival_time)?,
                    display_arrival_time: display_arrival_time == "1",
                }))
            }
            "1" => Ok(Self::Zouketsu(ZouketsuSagyou {
                position: parse_number("Operation.Zouketsu.position", argument)?,
                time: Jikoku::optional_from_str(rest)?,
            })),
            "2" => {
                let (count, time) = rest.split_once('/').unwrap_or((rest, ""));

                Ok(Self::Kaiketsu(KaiketsuSagyou {
                    position: parse_number("Operation.Kaiketsu.position", argument)?,
                    count: parse_number("Operation.Kaiketsu.count", count)?,
                    time: Jikoku::optional_from_str(time)?,
                }))
            }
            "3" => Ok(Self::Shutsunyuu(ShutsunyuuSagyou {
                time: Jikoku::optional_from_str(argument)?,
                operation_numbers: parse_operation_numbers(rest),
            })),
            "4" => {
                let (departure_time, rest) = rest.split_once('/').unwrap_or((rest, ""));
                let (arrival_time, operation_numbers) = rest.split_once('$').unwrap_or((rest, ""));

                Ok(Self::OuterTerminal(OuterTerminalSagyou {
                    outer_terminal_index: parse_number(
                        "Operation.OuterTerminal.outer_terminal_index",
                        argument,
                    )?,
                    departure_time: Jikoku::optional_from_str(departure_time)?,
                    arrival_time: Jikoku::optional_from_str(arrival_time)?,
                    operation_numbers: parse_operation_numbers(operation_numbers),
                }))
            }
            "5" => Ok(Self::Junction(JunctionSagyou {
                time: Jikoku::optional_from_str(argument)?,
            })),
            _ => Err(Error::InvalidEnum {
                field: "Operation".to_string(),
                value: kind.to_string(),
            }),
        }
    }

    fn to_oudia_string(&self) -> String {
        match self {
            Sagyou::Irekae(sagyou) => format!(
                "0/{}${}/{}${}",
                sagyou.track_index,
                sagyou
                    .departure_time
                    .map(Jikoku::to_oudia_string)
                    .unwrap_or_default(),
                sagyou
                    .arrival_time
                    .map(Jikoku::to_oudia_string)
                    .unwrap_or_default(),
                if sagyou.display_arrival_time {
                    "1"
                } else {
                    "0"
                },
            ),
            Sagyou::Zouketsu(sagyou) => format!(
                "1/{}${}",
                sagyou.position,
                sagyou.time.map(Jikoku::to_oudia_string).unwrap_or_default(),
            ),
            Sagyou::Kaiketsu(sagyou) => format!(
                "2/{}${}/{}",
                sagyou.position,
                sagyou.count,
                sagyou.time.map(Jikoku::to_oudia_string).unwrap_or_default(),
            ),
            Sagyou::Shutsunyuu(sagyou) => format!(
                "3/{}${}",
                sagyou.time.map(Jikoku::to_oudia_string).unwrap_or_default(),
                sagyou.operation_numbers.join(";"),
            ),
            Sagyou::OuterTerminal(sagyou) => format!(
                "4/{}${}/{}${}",
                sagyou.outer_terminal_index,
                sagyou
                    .departure_time
                    .map(Jikoku::to_oudia_string)
                    .unwrap_or_default(),
                sagyou
                    .arrival_time
                    .map(Jikoku::to_oudia_string)
                    .unwrap_or_default(),
                sagyou.operation_numbers.join(";"),
            ),
            Sagyou::Junction(sagyou) => format!(
                "5/{}",
                sagyou.time.map(Jikoku::to_oudia_string).unwrap_or_default(),
            ),
            Sagyou::None => String::new(),
        }
    }
}

/// 入換作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct IrekaeSagyou {
    /// 入換番線のインデックス
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    track_index: usize,
    /// 入換発時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    departure_time: Option<Jikoku>,
    /// 入換着時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    arrival_time: Option<Jikoku>,
    /// 入換時刻を当駅着時刻（発時刻）にするか
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    display_arrival_time: bool,
}

/// 増結作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct ZouketsuSagyou {
    /// 増結位置
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    position: usize,
    /// 増結時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    time: Option<Jikoku>,
}

/// 解結作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct KaiketsuSagyou {
    /// 解結位置
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    position: usize,
    /// 解結編成数
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    count: usize,
    /// 解結時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    time: Option<Jikoku>,
}

/// 出区入区作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct ShutsunyuuSagyou {
    /// 出区・入区時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    time: Option<Jikoku>,
    /// 運用番号の一覧
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    operation_numbers: Vec<String>,
}

/// 路線外始発終着作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct OuterTerminalSagyou {
    /// 路線外発着駅のインデックス
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    outer_terminal_index: usize,
    /// 路線外始発駅発時刻または当駅発時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    departure_time: Option<Jikoku>,
    /// 当駅着時刻または路線外終着駅着時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    arrival_time: Option<Jikoku>,
    /// 運用番号の一覧
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    operation_numbers: Vec<String>,
}

/// 前次列車接続作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct JunctionSagyou {
    /// 起点終点時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    time: Option<Jikoku>,
}

fn parse_number(field: &str, value: &str) -> Result<usize, Error> {
    value.parse().map_err(|_| Error::InvalidNumber {
        field: field.to_string(),
        value: value.to_string(),
    })
}

fn parse_operation_numbers(value: &str) -> Vec<String> {
    if value.is_empty() {
        vec![]
    } else {
        value.split(';').map(ToString::to_string).collect()
    }
}

/// Operationプロパティのキーとして扱えるノードか
pub(crate) fn is_operation_property(node: &Node) -> bool {
    let Node::Property(property) = node else {
        return false;
    };
    let Some(key) = property.name.strip_prefix("Operation") else {
        return false;
    };
    key.starts_with(|character: char| character.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::{OperationProperty, Sagyou};

    fn property(value: &str) -> OperationProperty {
        OperationProperty::try_from(("Operation3A", value)).unwrap()
    }

    #[test]
    fn parses_and_writes_irekae() {
        let parsed = property("0/1$1230/1245$1");

        assert_eq!(parsed.to_oudia_string(), "0/1$1230/1245$1".to_string());
        let Sagyou::Irekae(sagyou) = &parsed.operations[0] else {
            panic!("expected an irekae operation");
        };
        assert_eq!(sagyou.track_index, 1);
        assert_eq!(sagyou.departure_time, Some("1230".parse().unwrap()));
        assert_eq!(sagyou.arrival_time, Some("1245".parse().unwrap()));
        assert!(sagyou.display_arrival_time);
    }

    #[test]
    fn parses_and_writes_irekae_without_times() {
        let parsed = property("0/2$/$0");

        let Sagyou::Irekae(sagyou) = &parsed.operations[0] else {
            panic!("expected an irekae operation");
        };
        assert_eq!(sagyou.track_index, 2);
        assert_eq!(sagyou.departure_time, None);
        assert_eq!(sagyou.arrival_time, None);
        assert!(!sagyou.display_arrival_time);
        assert_eq!(parsed.to_oudia_string(), "0/2$/$0");
    }

    #[test]
    fn parses_and_writes_zouketsu() {
        let parsed = property("1/1$1230");

        let Sagyou::Zouketsu(sagyou) = &parsed.operations[0] else {
            panic!("expected a zouketsu operation");
        };
        assert_eq!(sagyou.position, 1);
        assert_eq!(sagyou.time, Some("1230".parse().unwrap()));
        assert_eq!(parsed.to_oudia_string(), "1/1$1230");
    }

    #[test]
    fn parses_and_writes_kaiketsu() {
        let parsed = property("2/2$5/1230");

        let Sagyou::Kaiketsu(sagyou) = &parsed.operations[0] else {
            panic!("expected a kaiketsu operation");
        };
        assert_eq!(sagyou.position, 2);
        assert_eq!(sagyou.count, 5);
        assert_eq!(sagyou.time, Some("1230".parse().unwrap()));
        assert_eq!(parsed.to_oudia_string(), "2/2$5/1230");
    }

    #[test]
    fn parses_and_writes_shutsunyuu() {
        let parsed = property("3/1230$123;456");

        let Sagyou::Shutsunyuu(sagyou) = &parsed.operations[0] else {
            panic!("expected a shutsunyuu operation");
        };
        assert_eq!(sagyou.time, Some("1230".parse().unwrap()));
        assert_eq!(sagyou.operation_numbers, vec!["123", "456"]);
        assert_eq!(parsed.to_oudia_string(), "3/1230$123;456");
    }

    #[test]
    fn parses_and_writes_outer_terminal() {
        let parsed = property("4/1$1230/1245$123;456");

        let Sagyou::OuterTerminal(sagyou) = &parsed.operations[0] else {
            panic!("expected an outer terminal operation");
        };
        assert_eq!(sagyou.outer_terminal_index, 1);
        assert_eq!(sagyou.departure_time, Some("1230".parse().unwrap()));
        assert_eq!(sagyou.arrival_time, Some("1245".parse().unwrap()));
        assert_eq!(sagyou.operation_numbers, vec!["123", "456"]);
        assert_eq!(parsed.to_oudia_string(), "4/1$1230/1245$123;456");
    }

    #[test]
    fn parses_and_writes_junction() {
        let parsed = property("5/1230");

        let Sagyou::Junction(sagyou) = &parsed.operations[0] else {
            panic!("expected a junction operation");
        };
        assert_eq!(sagyou.time, Some("1230".parse().unwrap()));
        assert_eq!(parsed.to_oudia_string(), "5/1230");
    }

    #[test]
    fn parses_multiple_operations() {
        let parsed = property("0/1$1230/1245$1,5/1245");

        assert_eq!(parsed.operations.len(), 2);
        assert_eq!(parsed.to_oudia_string(), "0/1$1230/1245$1,5/1245");
    }

    #[test]
    fn rejects_unknown_operation_code() {
        assert!(OperationProperty::try_from(("Operation3A", "6/1230")).is_err());
    }
}
