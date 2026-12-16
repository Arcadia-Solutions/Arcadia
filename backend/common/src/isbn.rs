use crate::error::{Error, Result};

/// Converts an isbn-10 (hyphens and spaces allowed) to its isbn-13, fails with
/// [`Error::InvalidIsbn`] when it is not a valid isbn-10
pub fn isbn_10_to_13(isbn_10: &str) -> Result<String> {
    let isbn_10: Vec<char> = isbn_10
        .chars()
        .filter(|character| *character != '-' && !character.is_whitespace())
        .collect();
    let [digits @ .., check] = isbn_10.as_slice() else {
        return Err(Error::InvalidIsbn);
    };
    let digits = digits
        .iter()
        .map(|digit| digit.to_digit(10))
        .collect::<Option<Vec<u32>>>()
        .filter(|digits| digits.len() == 9)
        .ok_or(Error::InvalidIsbn)?;
    let check = match check {
        'X' | 'x' => 10,
        check => check.to_digit(10).ok_or(Error::InvalidIsbn)?,
    };
    let weighted_sum = digits
        .iter()
        .zip((2..=10).rev())
        .map(|(digit, weight)| digit * weight)
        .sum::<u32>();
    if (weighted_sum + check) % 11 != 0 {
        return Err(Error::InvalidIsbn);
    }
    let isbn_13_digits = [9, 7, 8].into_iter().chain(digits).collect::<Vec<u32>>();
    let isbn_13_sum = isbn_13_digits
        .iter()
        .zip([1, 3].into_iter().cycle())
        .map(|(digit, weight)| digit * weight)
        .sum::<u32>();
    Ok(isbn_13_digits
        .iter()
        .chain([(10 - isbn_13_sum % 10) % 10].iter())
        .map(u32::to_string)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_isbn_10_to_13() {
        assert_eq!(
            isbn_10_to_13("0-306-40615-2").ok().as_deref(),
            Some("9780306406157")
        );
        assert_eq!(
            isbn_10_to_13("080442957X").ok().as_deref(),
            Some("9780804429573")
        );
        assert!(matches!(
            isbn_10_to_13("0306406153"),
            Err(Error::InvalidIsbn)
        ));
        assert!(matches!(
            isbn_10_to_13("9780306406157"),
            Err(Error::InvalidIsbn)
        ));
    }
}
