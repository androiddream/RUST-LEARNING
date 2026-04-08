// Demo 5：Trait、泛型与多态

trait Summarize {
    fn summary(&self) -> String;
}

struct NewsArticle {
    headline: String,
    location: String,
    author: String,
}

impl Summarize for NewsArticle {
    fn summary(&self) -> String {
        format!("{} - {} by {}", self.headline, self.location, self.author)
    }
}

struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

impl Summarize for Tweet {
    fn summary(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

fn notify<T: Summarize>(item: &T) {
    println!("Breaking news: {}", item.summary());
}

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("=== Demo 5: Trait 与泛型 ===");

    let art = NewsArticle {
        headline: String::from("Rust 进阶指南发布"),
        location: String::from("网络"),
        author: String::from("作者 A"),
    };

    let tweet = Tweet {
        username: String::from("rustacean"),
        content: String::from("今天学了 trait 和泛型！"),
        reply: false,
        retweet: false,
    };

    notify(&art);
    notify(&tweet);

    let numbers = vec![34, 50, 25, 100, 65];
    println!("最大值: {}", largest(&numbers));
}
