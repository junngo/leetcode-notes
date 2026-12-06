"""
0125. Valid Palindrome
https://leetcode.com/problems/valid-palindrome/
Difficulty: Easy

Approach: Keep only alphanumerics (lowercased), then compare with its reverse.
Time: O(n), Space: O(n)
"""


class Solution:
    def isPalindrome(self, s: str) -> bool:
        cleaned_s = ''.join(char.lower() for char in s if char.isalnum())
        return cleaned_s == cleaned_s[::-1]


def test_examples():
    s = Solution()
    assert s.isPalindrome("A man, a plan, a canal: Panama") is True
    assert s.isPalindrome("race a car") is False
    assert s.isPalindrome(" ") is True
