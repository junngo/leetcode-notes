"""
0819. Most Common Word
https://leetcode.com/problems/most-common-word/
Difficulty: Easy

Approach:
Time: O(?), Space: O(?)
"""

import collections
from typing import List


class Solution:
    def mostCommonWord(self, paragraph: str, banned: List[str]) -> str:
        words = "".join(c.lower() if c.isalpha() else " " for c in paragraph).split()
        counts = collections.defaultdict(int)
        banned_set = set(banned)
        for word in words:
            if word not in banned_set:
                counts[word] += 1

        return max(counts, key=counts.get)


def test_examples():
    sol = Solution()

    assert (
        sol.mostCommonWord(
            "Bob hit a ball, the hit BALL flew far after it was hit.", ["hit"]
        )
        == "ball"
    )

    assert sol.mostCommonWord("a.", []) == "a"
