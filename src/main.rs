fn main() {
    let Some(id) = std::env::args().nth(1) else {
        println!("用法：cargo run -- <题号>");
        println!("示例：cargo run -- 1");
        println!("更多说明见 README.md");
        return;
    };

    match id.as_str() {
        "1" => leetcoder::problems::p0001_two_sum::demo(),
        "3561" => leetcoder::problems::p3561_remove_adjacent_chars::demo(),
        // DISPATCH_END
        _ => {
            eprintln!("还没有题号 {id} 的调试入口；先运行 ./new.sh <题号> <英文名> 建题。");
            std::process::exit(1);
        }
    }
}
