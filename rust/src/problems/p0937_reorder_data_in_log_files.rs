//! 0937. Reorder Data in Log Files
//! https://leetcode.com/problems/reorder-data-in-log-files/
//! Difficulty: Medium
//!
//! Approach: Split into letter-logs and digit-logs. Sort letter-logs by
//! (content, identifier); keep digit-logs in original order and append.
//! Time: O(n log n * m), Space: O(n * m)  (m = max log length)

use crate::Solution;

impl Solution {
    pub fn reorder_log_files(logs: Vec<String>) -> Vec<String> {
        let (mut letters, digits): (Vec<String>, Vec<String>) =
            logs.into_iter().partition(|log| {
                let (_, content) = log.split_once(' ').unwrap();
                !content.as_bytes()[0].is_ascii_digit()
            });

        letters.sort_by(|a, b| {
            let (id_a, content_a) = a.split_once(' ').unwrap();
            let (id_b, content_b) = b.split_once(' ').unwrap();
            content_a.cmp(content_b).then_with(|| id_a.cmp(id_b))
        });

        letters.extend(digits);
        letters
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_vec(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn examples() {
        assert_eq!(
            Solution::reorder_log_files(to_vec(&[
                "dig1 8 1 5 1",
                "let1 art can",
                "dig2 3 6",
                "let2 own kit dig",
                "let3 art zero",
            ])),
            to_vec(&[
                "let1 art can",
                "let3 art zero",
                "let2 own kit dig",
                "dig1 8 1 5 1",
                "dig2 3 6",
            ])
        );

        assert_eq!(
            Solution::reorder_log_files(to_vec(&[
                "a1 9 2 3 1",
                "g1 act car",
                "zo4 4 7",
                "ab1 off key dog",
                "a8 act zoo",
            ])),
            to_vec(&[
                "g1 act car",
                "a8 act zoo",
                "ab1 off key dog",
                "a1 9 2 3 1",
                "zo4 4 7",
            ])
        );
    }
}
