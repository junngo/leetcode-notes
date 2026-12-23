//! 0049. Group Anagrams
//! https://leetcode.com/problems/group-anagrams/
//! Difficulty: Medium
//!
//! Approach: Anagrams share the same sorted letters, so group words in a hash
//! map keyed by their sorted bytes (input is lowercase English letters only).
//! Time: O(n * k log k), Space: O(n * k)  (n = number of words, k = max word length)

use std::collections::HashMap;

use crate::Solution;

impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut groups: HashMap<Vec<u8>, Vec<String>> = HashMap::new();
        for word in strs {
            let mut sorted_word = word.as_bytes().to_vec();
            sorted_word.sort_unstable();
            groups.entry(sorted_word).or_default().push(word);
        }

        groups.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_vec(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// The answer may be in any order, so sort before comparing.
    fn normalize(mut groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
        for group in &mut groups {
            group.sort();
        }
        groups.sort();
        groups
    }

    #[test]
    fn examples() {
        assert_eq!(
            normalize(Solution::group_anagrams(to_vec(&[
                "eat", "tea", "tan", "ate", "nat", "bat",
            ]))),
            vec![
                to_vec(&["ate", "eat", "tea"]),
                to_vec(&["bat"]),
                to_vec(&["nat", "tan"]),
            ]
        );

        assert_eq!(Solution::group_anagrams(to_vec(&[""])), vec![to_vec(&[""])]);
        assert_eq!(
            Solution::group_anagrams(to_vec(&["a"])),
            vec![to_vec(&["a"])]
        );
    }
}
