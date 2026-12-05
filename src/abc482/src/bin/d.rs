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
        xs: [usize; n],
    }
    for i in 0..n {
        if i == 0 {
            println!("{}", (xs[n - 1] - xs[0]) / 2);
        } else if i == n - 1 {
            println!("{}", (xs[n - 1] - xs[0]) / 2);
        } else {
            let mut ans = usize::MAX;

            ans = ans.min((xs[n - 1] - xs[i]).max(xs[i + 1] - xs[0]) / 2);
            ans = ans.min((xs[i] - xs[0]).max(xs[n - 1] - xs[i - 1]) / 2);
            println!("{}", ans);
        }
    }
}
