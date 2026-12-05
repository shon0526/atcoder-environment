#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
        a: [i64; n],
    }
    //
    // let min = a
    //     .iter()
    //     .scan(0, |sum, x| {
    //         *sum += *x;
    //         Some(*sum)
    //     })
    //     .min()
    //     .unwrap();
    // if min < 0 {
    //     let mut ans = -min;
    //     for i in 0..n {
    //         ans += a[i];
    //     }
    //     println!("{}", ans);
    // } else {
    //     let ans = a.iter().sum::<i64>();
    //     println!("{}", ans);
    // }

    let mut ans = 0;

    for i in 0..n {
        ans += a[i];
        ans = ans.max(0);
    }

    println!("{}", ans);
}
