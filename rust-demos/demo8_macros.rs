// Demo 8：宏与元编程

macro_rules! calculate {
    (add $a:expr, $b:expr) => {
        $a + $b
    };
    (sub $a:expr, $b:expr) => {
        $a - $b
    };
    (mul $a:expr, $b:expr) => {
        $a * $b
    };
    (div $a:expr, $b:expr) => {
        $a / $b
    };
}

fn main() {
    println!("=== Demo 8: 宏 ===");

    let x = calculate!(add 3, 7);
    let y = calculate!(mul 6, 9);
    println!("3 + 7 = {}", x);
    println!("6 * 9 = {}", y);

    macro_rules! create_struct {
        ($name:ident, $field:ident, $type:ty) => {
            struct $name {
                $field: $type,
            }

            impl $name {
                fn new(value: $type) -> Self {
                    $name { $field: value }
                }

                fn value(&self) -> &$type {
                    &self.$field
                }
            }
        };
    }

    create_struct!(Point, x, i32);

    let p = Point::new(42);
    println!("Point value = {}", p.value());
}
