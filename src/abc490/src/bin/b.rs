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
        b: [usize; n],
    }

    let b = b.iter().chain(&b).copied().collect_vec();
    let mut ans = 0;

    for cur in 0..n {
        let mut cnt = 0;
        for i in 0..n {
            if a[i] == b[i + cur] {
                cnt += 1;
            }
        }
        ans = ans.max(cnt);
    }

    println!("{}", ans);
}
