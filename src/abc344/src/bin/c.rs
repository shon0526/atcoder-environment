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
        m: usize,
        b: [i64; m],
        l: usize,
        c: [i64; l],
        q: usize,
        x: [i64; q],
    }

    let mut set = HashSet::new();

    for i in 0..n {
        for j in 0..m {
            for k in 0..l {
                set.insert(a[i] + b[j] + c[k]);
            }
        }
    }

    for i in 0..q {
        println!("{}", if set.contains(&x[i]) { "Yes" } else { "No" });
    }
}
