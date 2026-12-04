# leetcoder

用单个 Cargo 项目集中练习 LeetCode Rust 题目，避免一题一个项目。

## 目录结构

```text
leetcoder/
├── Cargo.toml
├── new.sh                  # 快速建题脚本
├── src/
│   ├── lib.rs
│   ├── main.rs             # cargo run -- <题号> 的调试入口
│   └── problems/
│       ├── mod.rs          # 题目模块注册表
│       └── p0001_two_sum.rs
└── tests/（可选）
```

每道题的文件包含三部分：

- `pub struct Solution;` + `impl Solution`：直接粘贴 LeetCode 代码；
- `#[cfg(test)] mod tests`：本地示例断言；
- `pub fn demo()`：自定义输入调试入口，不提交到 LeetCode。

## 新建题目

```bash
chmod +x new.sh       # 首次使用
./new.sh 2 add_two_numbers
```

脚本会：

1. 创建 `src/problems/p0002_add_two_numbers.rs`；
2. 在 `src/problems/mod.rs` 追加模块声明；
3. 在 `src/main.rs` 的 `// DISPATCH_END` 前追加调试分发。

## 日常流程

1. 把 LeetCode 的函数粘贴进 `impl Solution`；
2. 把题目示例写成 `#[test]` 断言；
3. 运行 `cargo test p0002` 或 `cargo test` 验证；
4. 需要手动调试时，在 `demo()` 里写自定义输入，运行 `cargo run -- 2`；
5. 通过后把 `impl Solution` 粘回 LeetCode 提交。

## 常用命令

```bash
cargo test                 # 运行全部测试
cargo test p0001           # 只跑某题
cargo run -- 1             # 运行某题 demo
cargo fmt                  # 格式化
```

## 环境说明

如果终端提示找不到 `cargo`，可先执行：

```bash
source "$HOME/.cargo/env"
```

或直接使用绝对路径：

```bash
"$HOME/.cargo/bin/cargo" test
```
