mod generator;

pub fn print_random_number() -> String {
    let n = generator::gen_ran();
    format!("Random number: {}", n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = print_random_number();
        assert!(result.contains("Random number: "));
    }
}
