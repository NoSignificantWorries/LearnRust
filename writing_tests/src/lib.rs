pub fn add(a: u64, b: u64) -> u64 {
    a + a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let res = add(5, 6);
        assert_eq!(res, 11);
    }

    #[test]
    #[should_panic(expected = "This must panic!")]
    fn test_panic() {
        let res = add(5, 6);
    }

    #[test]
    fn test_add_result() -> Result<(), String> {
        let res = add(5, 5);
        
        if res == 10 {
            Ok(())
        } else {
            Err(String::from("Result must be a 10 for 5 + 5"))
        }
    }
}

