//! 0819. Most Common Word
//! https://leetcode.com/problems/most-common-word/
//! Difficulty: Easy
//!
//! Approach: Lowercase, split on non-letters, then count words not in the
//! banned set with a hash map and take the max.
//! Time: O(n + m), Space: O(n + m)  (n = paragraph length, m = total banned length)

use std::collections::{HashMap, HashSet};

use crate::Solution;

impl Solution {
    pub fn most_common_word(paragraph: String, banned: Vec<String>) -> String {
        let paragraph = paragraph.to_lowercase();
        let banned: HashSet<&str> = banned.iter().map(String::as_str).collect();

        let mut counts: HashMap<&str, usize> = HashMap::new();
        for word in paragraph
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty() && !banned.contains(w))
        {
            *counts.entry(word).or_insert(0) += 1;
        }

        counts
            .into_iter()
            .max_by_key(|&(_, count)| count)
            .map(|(word, _)| word.to_string())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::most_common_word(
                "Bob hit a ball, the hit BALL flew far after it was hit.".to_string(),
                vec!["hit".to_string()],
            ),
            "ball"
        );

        assert_eq!(Solution::most_common_word("a.".to_string(), vec![]), "a");
    }
}
