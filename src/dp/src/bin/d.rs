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
        lim_w: usize,
        wv: [(usize, i64); n],
    }

    // dp[i][j]: 品物iまでにおいて、持ち帰った品物の重さの合計がjの時の価値の総和

    let mut dp = vec![vec![0; lim_w + 1]; n + 1];

    dp[0][0] = 0;

    for (i, (w, v)) in wv.iter().enumerate() {
        for j in 0..=lim_w {
            chmax!(dp[i + 1][j], dp[i][j]);

            if j + w <= lim_w {
                chmax!(dp[i + 1][j + w], dp[i][j] + v);
            }
        }
    }

    //    dbg!(&dp);

    println!("{}", dp[n][lim_w]);
}
