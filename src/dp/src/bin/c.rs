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
        n: usize,
        abc: [(i64, i64, i64); n],
    }

    // 0: A
    // 1: B
    // 2: C

    // dp[i][j]:
    // i日目までの活動の記録のうち、最終日であるi日目には活動jを選んだ場合の得られる幸福度の最大値
    let mut dp = vec![vec![0; 3]; n];
    let (a_0, b_0, c_0) = abc[0];
    dp[0][0] = a_0;
    dp[0][1] = b_0;
    dp[0][2] = c_0;

    for i in 0..n - 1 {
        let (a, b, c) = abc[i + 1];
        chmax!(dp[i + 1][0], a + dp[i][1].max(dp[i][2]));
        chmax!(dp[i + 1][1], b + dp[i][0].max(dp[i][2]));
        chmax!(dp[i + 1][2], c + dp[i][0].max(dp[i][1]));
    }

    println!("{}", dp[n - 1][0].max(dp[n - 1][1]).max(dp[n - 1][2]));
}
