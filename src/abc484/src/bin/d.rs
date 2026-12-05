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
        a: [usize; n],
    }

    let mut cnt = vec![0; 2_00_001];

    for i in 0..n {
        cnt[a[i]] += 1;
    }
    let mut ans = 0;
    if cnt.iter().any(|c| *c > 1) {
        ans += 1;
    }

    for i in 0..n {
        let c = cnt[a[i]];
        ans += n - i - c;
        println!("ans: {}", ans);
        cnt[a[i]] -= 1;
    }

    println!("{}", ans);
}
