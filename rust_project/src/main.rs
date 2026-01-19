fn main() {
    for i in 1..101 {
        for j in 1..101 {
            let result = i * j;
            println!("{} * {} = {}", i, j, result)
        }
    }
}