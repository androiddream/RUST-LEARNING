fn main() {
    println!("=== Demo 4: 迭代器与集合 ===");

    let nums = vec![1, 2, 3, 4, 5];

    let squares: Vec<i32> = nums.iter().map(|x| x * x).collect();
    println!("平方数组: {:?}", squares);

    let evens: Vec<i32> = nums.iter().filter(|&&x| x % 2 == 0).cloned().collect();
    println!("偶数: {:?}", evens);

    let sum: i32 = nums.iter().sum();
    println!("总和: {}", sum);
}
