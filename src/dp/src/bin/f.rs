#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

macro_rules! chmax {
    ($ var : expr , $ val : expr ) => {
        if $var < $val {
            $var = $val
        }
    };
}

fn main() {
    input! {
        s: Chars,
        t: Chars,
    }

    let n = s.len();
    let m = t.len();

    let mut dp = vec![vec![0; m + 1]; n + 1];
    let mut prev = vec![vec![0; m + 1]; n + 1];

    for i in 1..=n {
        for j in 1..=m {
            if s[i - 1] == t[j - 1] {
                if dp[i][j] < dp[i - 1][j] {
                    dp[i][j] = dp[i - 1][j];
                }
                if dp[i][j] < dp[i][j - 1] {
                    dp[i][j] = dp[i][j - 1];
                }

                if dp[i][j] < dp[i - 1][j - 1] + 1 {
                    dp[i][j] = dp[i - 1][j - 1] + 1;
                    prev[i][j] = 1;
                }
            } else {
                chmax!(
                    dp[i][j],
                    dp[i - 1][j].max(dp[i][j - 1]).max(dp[i - 1][j - 1])
                )
            }
        }
    }

    let mut ans = VecDeque::new();

    let mut i = n;
    let mut j = m;
    while i > 0 && j > 0 {
        if dp[i][j] == dp[i - 1][j] {
            i -= 1;
        } else if dp[i][j] == dp[i][j - 1] {
            j -= 1;
        } else {
            ans.push_front(s[i - 1]);
            i -= 1;
            j -= 1;
        }
    }

    println!("{}", ans.iter().join(""));
}
