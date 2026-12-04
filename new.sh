#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "用法：$0 <题号> <英文短名>" >&2
  echo "示例：$0 2 add_two_numbers" >&2
  exit 1
fi

raw_id="$1"
slug="$2"

if ! [[ "$raw_id" =~ ^[0-9]+$ ]]; then
  echo "题号必须是数字，收到：$raw_id" >&2
  exit 1
fi

if ! [[ "$slug" =~ ^[a-z0-9_]+$ ]]; then
  echo "英文短名只能包含小写字母、数字和下划线，收到：$slug" >&2
  exit 1
fi

num=$((10#$raw_id))
padded=$(printf '%04d' "$num")
module="p${padded}_${slug}"
file="src/problems/${module}.rs"

if [[ -e "$file" ]]; then
  echo "题目文件已存在：$file" >&2
  exit 1
fi

cat > "$file" <<EOF
pub struct Solution;

impl Solution {
    // TODO: 把 LeetCode 的函数粘贴到这里
}

#[cfg(test)]
mod tests {
    #[test]
    fn example() {
        // TODO: 填入题目示例，例如：
        // assert_eq!(super::Solution::your_fn(vec![1, 2], 3), vec![0, 1]);
    }
}

pub fn demo() {
    // TODO: 自定义输入，运行 cargo run -- ${num} 时会调用这里
    // println!("result = {:?}", Solution::your_fn(...));
}
EOF

if ! grep -q "^pub mod ${module};$" src/problems/mod.rs; then
  printf 'pub mod %s;\n' "$module" >> src/problems/mod.rs
fi

python3 - "$num" "$module" <<'PY'
import pathlib
import sys

num, module = sys.argv[1], sys.argv[2]
path = pathlib.Path("src/main.rs")
text = path.read_text(encoding="utf-8")
marker = "        // DISPATCH_END"
arm = f'        "{num}" => leetcoder::problems::{module}::demo(),\n'

if marker not in text:
    raise SystemExit("src/main.rs 中找不到 // DISPATCH_END 标记，无法注册调试入口")

if arm not in text:
    path.write_text(text.replace(marker, arm + marker, 1), encoding="utf-8")
PY

echo "已创建 $file"
echo "下一步："
echo "  1. 编辑 $file，填入 Solution 和测试"
echo "  2. cargo test ${module}::tests"
echo "  3. cargo run -- ${num} 运行自定义 demo"
