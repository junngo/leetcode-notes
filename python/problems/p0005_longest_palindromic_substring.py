"""
0005. Longest Palindromic Substring
https://leetcode.com/problems/longest-palindromic-substring/
Difficulty: Medium

Approach: Expand around center. Try every index as the center (odd and even length), keep the longest.
Time: O(n^2), Space: O(n)
"""


class Solution:
    def longestPalindrome(self, s: str) -> str:
        def expand(left: int, right: int) -> str:
            while left >= 0 and right < len(s) and s[left] == s[right]:
                left -= 1
                right += 1
            return s[left + 1:right]

        longest = ""
        for i in range(len(s)):
            odd = expand(i, i)
            even = expand(i, i + 1)
            longest = max(longest, odd, even, key=len)

        return longest


def test_examples():
    sol = Solution()

    # Either answer is accepted.
    assert sol.longestPalindrome("babad") in ("bab", "aba")
    assert sol.longestPalindrome("cbbd") == "bb"
