use clap::{Parser, Subcommand};

use crate::{
    error::Error,
    model::{Entry, Status},
    store::Store,
};

#[derive(Parser)]
#[command(name = "shelf", version, about = "管理本地阅读清单")]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 添加条目
    Add {
        title: String,
        #[arg(long = "tag", value_name = "TAG")]
        tags: Vec<String>,
        #[arg(long)]
        url: Option<String>,
    },
    /// 列出条目，可按标签和状态筛选
    List {
        #[arg(long)]
        tag: Option<String>,
        #[arg(long, value_enum)]
        status: Option<Status>,
    },
    /// 标记为正在阅读
    Start { id: String },
    /// 标记为已读
    Done { id: String },
    /// 移除条目
    Remove { id: String },
    /// 搜索标题、标签和链接
    Search { keyword: String },
}

pub fn run(cli: Cli) -> Result<(), Error> {
    let store = Store::open_default()?;
    let mut shelf = store.load()?;

    let message = match cli.command {
        Command::Add { title, tags, url } => {
            let entry = shelf.add(title, tags, url)?;
            format!("已添加 {}", entry.id)
        }
        Command::List { tag, status } => {
            print_entries(shelf.list(tag.as_deref(), status));
            return Ok(());
        }
        Command::Search { keyword } => {
            print_entries(shelf.search(&keyword));
            return Ok(());
        }
        Command::Start { id } => {
            shelf.set_status(&id, Status::Reading)?;
            format!("{id} → {}", Status::Reading)
        }
        Command::Done { id } => {
            shelf.set_status(&id, Status::Done)?;
            format!("{id} → {}", Status::Done)
        }
        Command::Remove { id } => {
            let entry = shelf.remove(&id)?;
            format!("已移除 {} {}", entry.id, entry.title)
        }
    };
    store.save(&shelf)?;
    println!("{message}");
    Ok(())
}

fn print_entries(entries: Vec<&Entry>) {
    if entries.is_empty() {
        println!("没有匹配的条目");
    }
    for entry in entries {
        println!("{} [{}] {}", entry.id, entry.status, entry.title);
        if !entry.tags.is_empty() {
            println!("  标签：{}", entry.tags.join(", "));
        }
        if let Some(url) = &entry.url {
            println!("  链接：{url}");
        }
    }
}
