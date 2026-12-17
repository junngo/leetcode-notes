"""
0049. Group Anagrams
https://leetcode.com/problems/group-anagrams/
Difficulty: Medium

Approach:
Time: O(n * k log k), Space: O(n * k)  (n = number of words, k = max word length)
"""

from collections import defaultdict
from typing import List


class Solution:
    def groupAnagrams(self, strs: List[str]) -> List[List[str]]:
        groups = defaultdict(list)
        for word in strs:
            sorted_word = ''.join(sorted(word))
            groups[sorted_word].append(word)

        return list(groups.values())


def normalize(groups: List[List[str]]) -> List[List[str]]:
    """The answer may be in any order, so sort before comparing."""
    return sorted(sorted(group) for group in groups)


def test_examples():
    sol = Solution()

    assert normalize(
        sol.groupAnagrams(["eat", "tea", "tan", "ate", "nat", "bat"])
    ) == [["ate", "eat", "tea"], ["bat"], ["nat", "tan"]]

    assert sol.groupAnagrams([""]) == [[""]]
    assert sol.groupAnagrams(["a"]) == [["a"]]
