use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};
use std::str::FromStr;

use crate::model::{error::Error, oudiasecond105::Jikoku};

/// 列車の発着番線を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct RessyaTrack {
    /// 発着する番線のインデックス
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    track_index: Option<usize>,
    /// 駅での作業を表す
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    sagyou: Sagyou,
}
impl FromStr for RessyaTrack {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() {
            return Ok(Self::default());
        }

        if !value.contains(";") {
            // 発着番線のみ
            // {unsigned integer}
            return Ok(RessyaTrack {
                track_index: Some(value.parse().map_err(|_| Error::InvalidNumber {
                    field: "RessyaTrack".to_string(),
                    value: value.to_string(),
                })?),
                sagyou: Sagyou::None,
            });
        }
        // {unsigned integer};{unsigned integer}
        let semicolon_index = value.find(";").unwrap();
        let track = &value[..semicolon_index];
        let other = &value[semicolon_index + 1..];

        if !other.contains("/") {
            // 発着番線、始終着駅の作業情報のみ
            // {unsigned integer};{unsigned integer}
            let kind = other;
            let sagyou = match kind {
                "0" => Sagyou::None,
                "1" => {
                    return Err(Error::InvalidFormat {
                        context: "".to_string(),
                        value: value.to_string(),
                    });
                }
                "2" => Sagyou::Nyusyukku(NyusyukkuSagyo {
                    unyo_number: "".to_string(),
                }),
                _ => {
                    return Err(Error::InvalidFormat {
                        context: "".to_string(),
                        value: value.to_string(),
                    });
                }
            };
            return Ok(RessyaTrack {
                track_index: Some(track.parse().map_err(|_| Error::InvalidNumber {
                    field: "RessyaTrack".to_string(),
                    value: track.to_string(),
                })?),
                sagyou,
            });
        }
        // {unsigned integer};{unsigned integer}/{string}
        let slash_index = other.find("/").unwrap();
        let kind = &other[..slash_index];
        let argument = &other[slash_index + 1..];

        if kind == "3" {
            // 路線外始発終着
            // {unsigned integer};3/{unsigned integer}${jikoku}/{string}
            let (outer_terminal_index, rest) = match argument.split_once('$') {
                Some((index, rest)) => (index, Some(rest)),
                None => (argument, None),
            };
            let (time, operation_number) = match rest {
                Some(rest) => match rest.split_once('/') {
                    Some((time, operation_number)) => (time, operation_number),
                    None => (rest, ""),
                },
                None => ("", ""),
            };

            return Ok(RessyaTrack {
                track_index: Some(track.parse().map_err(|_| Error::InvalidNumber {
                    field: "RessyaTrack".to_string(),
                    value: track.to_string(),
                })?),
                sagyou: Sagyou::OuterTerminal(OuterTerminalSagyo {
                    outer_terminal_index: outer_terminal_index.parse().map_err(|_| {
                        Error::InvalidNumber {
                            field: "RessyaTrack.OuterTerminal.outer_terminal_index".to_string(),
                            value: outer_terminal_index.to_string(),
                        }
                    })?,
                    time: Jikoku::optional_from_str(time)?,
                    operation_number: operation_number.to_string(),
                }),
            });
        }

        let (argument, departure_time, arrival_time) = match argument.split_once('$') {
            Some((argument, times)) => {
                let (departure_time, arrival_time) = match times.split_once('/') {
                    Some((departure_time, arrival_time)) => (
                        Jikoku::optional_from_str(departure_time)?,
                        Jikoku::optional_from_str(arrival_time)?,
                    ),
                    None => (Jikoku::optional_from_str(times)?, None),
                };
                (argument, departure_time, arrival_time)
            }
            None => (argument, None, None),
        };
        let sagyou = match kind {
            "1" => Sagyou::Irekae(IrekaeSagyo {
                track_index: argument.parse().map_err(|_| Error::InvalidNumber {
                    field: "RessyaTrack.Irekae.track_index".to_string(),
                    value: argument.to_string(),
                })?,
                departure_time,
                arrival_time,
            }),
            "2" if departure_time.is_none() && arrival_time.is_none() => {
                Sagyou::Nyusyukku(NyusyukkuSagyo {
                    unyo_number: argument.to_string(),
                })
            }
            _ => {
                return Err(Error::InvalidFormat {
                    context: "RessyaTrack".to_string(),
                    value: value.to_string(),
                });
            }
        };

        Ok(RessyaTrack {
            track_index: Some(track.parse().map_err(|_| Error::InvalidNumber {
                field: "RessyaTrack".to_string(),
                value: track.to_string(),
            })?),
            sagyou,
        })
    }
}

impl RessyaTrack {
    pub(crate) fn to_oudia_string(&self) -> String {
        match &self.sagyou {
            Sagyou::None => self
                .track_index
                .map(|track_index| track_index.to_string())
                .unwrap_or_default(),
            Sagyou::Irekae(sagyou) => {
                let times = match (sagyou.departure_time, sagyou.arrival_time) {
                    (None, None) => String::new(),
                    (Some(departure_time), None) => {
                        format!("${}", departure_time.to_oudia_string())
                    }
                    (None, Some(arrival_time)) => {
                        format!("$/{}", arrival_time.to_oudia_string())
                    }
                    (Some(departure_time), Some(arrival_time)) => format!(
                        "${}/{}",
                        departure_time.to_oudia_string(),
                        arrival_time.to_oudia_string()
                    ),
                };
                format!(
                    "{};1/{}{}",
                    self.track_index.unwrap_or_default(),
                    sagyou.track_index,
                    times
                )
            }
            Sagyou::Nyusyukku(sagyou) => {
                if sagyou.unyo_number.is_empty() {
                    format!("{};2", self.track_index.unwrap_or_default())
                } else {
                    format!(
                        "{};2/{}",
                        self.track_index.unwrap_or_default(),
                        sagyou.unyo_number
                    )
                }
            }
            Sagyou::OuterTerminal(sagyou) => {
                let mut result = format!(
                    "{};3/{}",
                    self.track_index.unwrap_or_default(),
                    sagyou.outer_terminal_index
                );
                result.push('$');
                if let Some(time) = sagyou.time {
                    result.push_str(&time.to_oudia_string());
                }
                result.push('/');
                result.push_str(&sagyou.operation_number);
                result
            }
        }
    }
}

/// 列車の作業を表す
#[derive(Debug, Default, PartialEq, Clone)]
pub enum Sagyou {
    /// 作業が無いことを表す。
    #[default]
    None,
    /// 入換作業を表す
    Irekae(IrekaeSagyo),
    /// 入出区作業を表す (始終着駅でのみ有効)
    Nyusyukku(NyusyukkuSagyo),
    /// 路線外始発終着を表す (始終着駅でのみ有効)
    OuterTerminal(OuterTerminalSagyo),
}

/// 入換作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct IrekaeSagyo {
    /// 入換番線のインデックス
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    track_index: usize,
    /// 入換発時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    departure_time: Option<Jikoku>,
    /// 入換着時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    arrival_time: Option<Jikoku>,
}

/// 入出区作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct NyusyukkuSagyo {
    /// 運用番号 (出区の場合)
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    unyo_number: String,
}

/// 路線外始発終着作業を表す
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct OuterTerminalSagyo {
    /// 路線外発着駅のインデックス
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    outer_terminal_index: usize,
    /// 路線外発着駅の発着時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    time: Option<Jikoku>,
    /// 運用番号 (路線外始発の場合のみ)
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    operation_number: String,
}

#[cfg(test)]
mod tests {
    use super::{RessyaTrack, Sagyou};

    #[test]
    fn parses_irekae_without_times() {
        let result: RessyaTrack = "3;1/4".parse().unwrap();

        assert!(matches!(result.sagyou, Sagyou::Irekae(_)));
    }

    #[test]
    fn parses_irekae_with_departure_and_arrival_times() {
        let result: RessyaTrack = "3;1/4$1230/1245".parse().unwrap();

        assert!(matches!(result.sagyou, Sagyou::Irekae(_)));
    }

    #[test]
    fn parses_nyusyukku_with_unyo_number() {
        let result: RessyaTrack = "3;2/unyo1".parse().unwrap();

        assert!(matches!(result.sagyou, Sagyou::Nyusyukku(_)));
    }

    #[test]
    fn parses_an_empty_track() {
        assert_eq!("".parse::<RessyaTrack>().unwrap(), RessyaTrack::default());
    }

    #[test]
    fn parses_outer_terminal_with_operation_number() {
        let result: RessyaTrack = "3;3/1$1230/123".parse().unwrap();

        let Sagyou::OuterTerminal(sagyou) = &result.sagyou else {
            panic!("expected an outer terminal operation");
        };
        assert_eq!(result.track_index, Some(3));
        assert_eq!(sagyou.outer_terminal_index, 1);
        assert_eq!(sagyou.time, Some("1230".parse().unwrap()));
        assert_eq!(sagyou.operation_number, "123");
        assert_eq!(result.to_oudia_string(), "3;3/1$1230/123");
    }

    #[test]
    fn parses_outer_terminal_without_operation_number() {
        let result: RessyaTrack = "3;3/1$1230/".parse().unwrap();

        let Sagyou::OuterTerminal(sagyou) = &result.sagyou else {
            panic!("expected an outer terminal operation");
        };
        assert_eq!(sagyou.outer_terminal_index, 1);
        assert_eq!(sagyou.time, Some("1230".parse().unwrap()));
        assert_eq!(sagyou.operation_number, "");
        assert_eq!(result.to_oudia_string(), "3;3/1$1230/");
    }

    #[test]
    fn parses_outer_terminal_without_time() {
        let result: RessyaTrack = "3;3/0$/".parse().unwrap();

        let Sagyou::OuterTerminal(sagyou) = &result.sagyou else {
            panic!("expected an outer terminal operation");
        };
        assert_eq!(sagyou.outer_terminal_index, 0);
        assert_eq!(sagyou.time, None);
        assert_eq!(sagyou.operation_number, "");
        assert_eq!(result.to_oudia_string(), "3;3/0$/");
    }

    #[test]
    fn keeps_absent_and_present_irekae_times() {
        let result: RessyaTrack = "3;1/4$1230/1245".parse().unwrap();
        assert_eq!(result.to_oudia_string(), "3;1/4$1230/1245");
        let Sagyou::Irekae(sagyou) = result.sagyou else {
            panic!("expected an irekae operation");
        };
        assert_eq!(sagyou.departure_time, Some("1230".parse().unwrap()));
        assert_eq!(sagyou.arrival_time, Some("1245".parse().unwrap()));

        let result: RessyaTrack = "3;1/4".parse().unwrap();
        assert_eq!(result.to_oudia_string(), "3;1/4");
        let Sagyou::Irekae(sagyou) = result.sagyou else {
            panic!("expected an irekae operation");
        };
        assert_eq!(sagyou.departure_time, None);
        assert_eq!(sagyou.arrival_time, None);
    }
}
