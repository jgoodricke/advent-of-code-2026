fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    #[test]
    fn demo_test() {
        assert_eq!(1, 1);
    }
}
