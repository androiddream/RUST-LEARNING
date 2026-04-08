mod hunt {
    pub struct Animal {
        pub name: String,
        pub legs: u8,
    }

    impl Animal {
        pub fn speak(&self) {
            println!("{} 走了 {} 条腿", self.name, self.legs);
        }
    }
}

fn main() {
    println!("=== Demo 2: 模块与结构体 ===");

    let cat = hunt::Animal {
        name: "老虎".to_string(),
        legs: 4,
    };
    cat.speak();

    let dog = hunt::Animal { name: "哈士奇".to_string(), legs: 4 };
    dog.speak();
}
