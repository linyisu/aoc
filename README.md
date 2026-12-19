# Advent of Code 2026

使用支持 Rust 2024 edition 的稳定版 Rust 和 Cargo。在仓库根目录执行命令。已有输入和样例时，可以直接运行和测试。

~~~bash
cargo sample 2                 # 测试 Day 2 的两个 part
cargo test --bin day_02 part1  # 只测 Day 2 的 Part 1
cargo solve 2                  # 用真实输入运行 Day 2
cargo sample                   # 测试工具和所有天数
~~~

`.cargo/config.toml` 为 `cargo test` 默认开启 `--nocapture` 和 `--test-threads=1`。`cargo sample` 也会显式传入这两个参数。测试按顺序打印每条样例的实际输出，断言失败时显示 part、样例编号和预期值。

## 下载与新建

在 `aoc.toml` 中设置年份，默认 `year = 2026`。首次下载前执行 `cp .env.example .env`，在 `.env` 里把 `AOC_SESSION` 填成自己的 Advent of Code 登录 Cookie 中 `session` 的值。下载时自动读取该文件，已导出的环境变量优先。`.env` 已加入 Git 忽略列表。`AOC_BASE_URL` 默认指向 `https://adventofcode.com`。

~~~bash
cargo aoc new 4    # 下载输入和样例，生成 src/bin/day_04.rs
cargo aoc fetch 4  # 只补齐缺失的输入和样例文件
cargo aoc --help   # 查看命令
~~~

`cargo aoc new` 省略天数时按 UTC 日期选择，12 月以外默认第 1 天。`cargo solve 4` 在缺少 `inputs/day_04.txt` 时自动下载。已有文件会保留，解锁 Part 2 后可直接在样例文件里补充新样例。

## 配置样例

在 `examples/day_XX.rs` 中分别维护 `PART1` 和 `PART2`。每一项是 `(输入, 预期输出)`，两者都用字符串。测试会把输入原样传给 `src/bin/day_XX.rs` 里的 `part1` 或 `part2`，再逐字比较返回值。以下是 Day 2 的配置。

~~~rust
pub const PART1: &[(&str, &str)] = &[
    ("obbvb", "16"),
    ("roygbv", "11"),
    ("vbgyor", "30"),
    ("vvvvvv", "35"),
];

pub const PART2: &[(&str, &str)] = &[("rybryb", "32")];
~~~

多行输入可以用 Rust 原始字符串并保留末尾换行。两个 part 复用同一份输入时，可以像 `examples/day_01.rs` 一样定义 `const INPUT: &str`。暂时没有样例时填 `&[]`，该 part 会执行零次断言。

下载器按题面中两个 `article` 的顺序提取 `pre code` 代码块，预期输出初始为 `"TODO"`。对照题面删除示意图、补充行内样例，并填入实际预期值。生成的解题函数使用 `todo!()` 占位，有样例的 part 在实现前会报错。
