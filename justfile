# 默认：列出所有命令
default:
    @just --list

# 运行 gallery 示例，参数原样传给程序：just gallery、just gallery light、just gallery fields
gallery *args:
    cargo run --example gallery -- {{args}}

# 用 release 构建运行 gallery，参数同上
gallery-release *args:
    cargo run --release --example gallery -- {{args}}

# 只检查能不能编过（含示例和测试）
check:
    cargo check --all-targets

# 跑无头测试
test:
    cargo test

# clippy，有警告就算失败
clippy:
    cargo clippy --all-targets -- -D warnings

# 格式化代码
fmt:
    cargo fmt

# 按顺序过一遍：格式、clippy、测试
ci: fmt clippy test

# 把当前版本发到 crates.io，参数原样传给 cargo publish；先演练一遍：just publish --dry-run
publish *args:
    cargo publish --registry crates-io {{args}}

# 用 cargo-release 发新版：改版本号、提交、打 v 标签、发到 crates.io、推送。参数原样传给它；先演练：just release patch --dry-run
release level *args:
    cargo release {{level}} --registry crates-io {{args}}
