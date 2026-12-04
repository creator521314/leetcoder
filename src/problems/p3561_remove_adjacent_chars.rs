pub struct Solution;

impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut s: Vec<_> = s.clone().chars().collect();
        let mut res: Vec<char> = Vec::new();
        for c in s {
            if let Some(top) = res.last() {
                let diff = (*top as i32 - c as i32).abs();
                if diff == 1 || diff == 25 {
                    res.pop();
                } else {
                    res.push(c.clone());
                }
            } else {
                res.push(c.clone());
            }
        }
        res.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test001() {
        // TODO: 填入题目示例，例如：
        assert_eq!(
            super::Solution::resulting_string(String::from("abc")),
            String::from("c")
        );
    }

        #[test]
    fn test002() {
        // TODO: 填入题目示例，例如：
        assert_eq!(
            super::Solution::resulting_string(String::from("adcb")),
            String::from("")
        );
    }
}

pub fn demo() {
    // TODO: 自定义输入，运行 cargo run -- 3561 时会调用这里
    // println!("result = {:?}", Solution::your_fn(...));
}
