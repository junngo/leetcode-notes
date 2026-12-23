//! 0005. Longest Palindromic Substring
//! https://leetcode.com/problems/longest-palindromic-substring/
//! Difficulty: Medium
//!
//! Approach: Expand around center. Try every index as the center (odd and even length), keep the longest.
//! Time: O(n^2), Space: O(n)

use crate::Solution;

impl Solution {
    pub fn longest_palindrome(s: String) -> String {
        let chars: Vec<char> = s.chars().collect();
        let mut longest: &[char] = &[];

        for i in 0..chars.len() {
            let odd = expand(&chars, i, i + 1); // starts as one char
            let even = expand(&chars, i, i); // starts empty, between i-1 and i

            if odd.len() > longest.len() {
                longest = odd;
            }
            if even.len() > longest.len() {
                longest = even;
            }
        }

        longest.iter().collect()
    }
}

/// Grows the palindrome `chars[start..end]` (end exclusive) while both outer chars match.
fn expand(chars: &[char], mut start: usize, mut end: usize) -> &[char] {
    while start > 0 && end < chars.len() && chars[start - 1] == chars[end] {
        start -= 1;
        end += 1;
    }
    &chars[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        // Either answer is accepted.
        let result = Solution::longest_palindrome("babad".to_string());
        assert!(["bab", "aba"].contains(&result.as_str()));

        assert_eq!(Solution::longest_palindrome("cbbd".to_string()), "bb");
    }
}
