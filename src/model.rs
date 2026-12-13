pub mod error;
pub mod oudia102;
pub mod oudiasecond100;
pub mod oudiasecond101;
pub mod oudiasecond102;
pub mod oudiasecond103;
pub mod oudiasecond104;
pub mod oudiasecond105;
pub mod oudiasecond106;

/// パースされたRosenFileDataを表す。
/// バージョンによって差異があることから、バージョンごとに列挙子を割り当てる。
pub enum OuDiaFile {
    /// `OuDia.1.02`形式
    OuDia102(oudia102::RosenFileData),
    /// `OuDiaSecond.1.00`形式
    OuDiaSecond100(oudiasecond100::RosenFileData),
    /// `OuDiaSecond.1.01`形式
    OuDiaSecond101(oudiasecond101::RosenFileData),
    /// `OuDiaSecond.1.02`形式
    OuDiaSecond102(oudiasecond102::RosenFileData),
    /// `OuDiaSecond.1.03`形式
    OuDiaSecond103(oudiasecond103::RosenFileData),
    /// `OuDiaSecond.1.04`形式
    OuDiaSecond104(oudiasecond104::RosenFileData),
    /// `OuDiaSecond.1.05`形式
    OuDiaSecond105(oudiasecond105::RosenFileData),
    /// `OuDiaSecond.1.06`形式
    OuDiaSecond106(oudiasecond106::RosenFileData),
}
