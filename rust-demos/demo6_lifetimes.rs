// Demo 6：生命周期

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("公告: {}", announcement);
        self.part
    }
}

fn main() {
    println!("=== Demo 6: 生命周期 ===");

    let string1 = String::from("abcd");
    let string2 = "xyz";

    let result = longest(string1.as_str(), string2);
    println!("最长字符串: {}", result);

    let novel = String::from("从前有座山，山里有座庙。庙里有个老和尚在讲故事。");
    let first_sentence = novel.split('.').next().expect("没有句子");
    let i = ImportantExcerpt { part: first_sentence };

    println!("段落级别: {}", i.level());
    println!("内容: {}", i.announce_and_return_part("这是测试。"));
}
