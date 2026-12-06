//! 0125. Valid Palindrome
//! https://leetcode.com/problems/valid-palindrome/
//! Difficulty: Easy
//!
//! Approach: Keep only alphanumerics (lowercased), then compare with its reverse.
//! Time: O(n), Space: O(n)

use crate::Solution;

impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        let cleaned_s = s.chars().filter(|c| c.is_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect::<String>();
        return cleaned_s == cleaned_s.chars().rev().collect::<String>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert!(Solution::is_palindrome("A man, a plan, a canal: Panama".to_string()));
        assert!(!Solution::is_palindrome("race a car".to_string()));
        assert!(Solution::is_palindrome(" ".to_string()));
    }
}
