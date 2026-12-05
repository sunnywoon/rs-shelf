use std::{io, path::PathBuf};

use thiserror::Error;

use crate::model::Status;

#[derive(Debug, Error)]
pub enum Error {
    #[error("无法确定数据目录，请设置绝对路径 XDG_DATA_HOME 或 HOME")]
    MissingDataDirectory,
    #[error("标题不能为空")]
    EmptyTitle,
    #[error("找不到条目 {0}")]
    UnknownId(String),
    #[error("条目 {id} 的状态不能从 {from} 改为 {to}")]
    InvalidTransition {
        id: String,
        from: Status,
        to: Status,
    },
    #[error("已用完条目 ID")]
    IdExhausted,
    #[error("无法{action} {}：{source}", path.display())]
    Io {
        action: &'static str,
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("数据文件 {} 已损坏：{reason}", path.display())]
    Corrupt { path: PathBuf, reason: String },
    #[error("无法序列化阅读清单：{0}")]
    Serialize(#[source] serde_json::Error),
}
