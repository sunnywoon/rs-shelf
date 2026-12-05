# rs-shelf

`shelf` 是一个本地阅读清单命令行工具。可以记录想读的文章或书籍，用标签分类，并跟踪阅读进度。项目也适合有一点 Rust 基础、想通过读代码了解一个完整命令行程序的人。

## 安装与运行

需要 Rust 1.89 或更新版本。克隆仓库后，用 Cargo 安装：

```sh
git clone https://github.com/sunnywoon/rs-shelf.git
cd rs-shelf
cargo install --path . --locked
shelf --help
```

也可以在仓库中直接运行，例如 `cargo run -- list --status unread`。

从空清单开始，第一条记录的 ID 是 `1`。操作已有清单时，请使用 `add` 或 `list` 显示的实际 ID。

```sh
shelf add "Rust 所有权" --tag rust --tag 入门 --url https://doc.rust-lang.org/book/
shelf list --tag rust --status unread
shelf start 1
shelf search "所有权"
shelf done 1
shelf remove 1
```

- 状态为 `unread`、`reading` 或 `done`。可以直接将未读条目标为已读。重复设置当前状态会保留更新时间，已读条目不能重新开始阅读。
- `list` 的标签筛选要求完全匹配。两个筛选条件可以同时使用。
- `search` 对标题、标签和链接做不区分大小写的子串匹配。
- 错误会写入标准错误流，并返回非零退出码。

## 数据文件

清单保存在 `$XDG_DATA_HOME/rs-shelf/shelf.json`。如果 `XDG_DATA_HOME` 未设置、为空或不是绝对路径，则使用 `~/.local/share/rs-shelf/shelf.json`。可以为命令设置一个临时的绝对路径作为 `XDG_DATA_HOME`，以便试用独立清单。

JSON 记录标题、标签、可选链接、状态以及 UTC 创建和更新时间。短 ID 由递增的计数器转换为十六进制生成，删除记录后不会重用 ID。存储层通过文件锁协调并发命令，并在临时文件写完后替换数据文件。

## 推荐阅读顺序

| 文件 | 可以学到什么 |
| --- | --- |
| [src/main.rs](src/main.rs) | 入口如何处理 `Result`，以及如何用 `ExitCode` 向调用方报告失败。 |
| [src/cli.rs](src/cli.rs) | 用 clap 派生宏定义参数，用枚举和模式匹配分派子命令，用 `as_deref` 把 `Option<String>` 借用为 `Option<&str>`。 |
| [src/model.rs](src/model.rs) | 用结构体与枚举建模，通过可变借用更新条目，用迭代器返回借用的查询结果。 |
| [src/store.rs](src/store.rs) | 用 serde 读写 JSON，通过所有权管理文件锁，并为 I/O 错误附上操作和路径。 |
| [src/error.rs](src/error.rs) | 用 thiserror 为不同失败情形建模，保留底层错误来源。 |
| [Cargo.toml](Cargo.toml) | 区分运行依赖与测试依赖，配置二进制名称与 crate 特性。 |

最后可以读 `model.rs` 和 `store.rs` 底部的单元测试，跟踪状态更新、查询和数据保存行为。

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```
