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
        k: usize,
        a: [usize; k],
    }
    let mut set = HashSet::new();
    for i in 0..k {
        set.insert(a[i]);
    }

    let mut cand = Vec::new();
    for i in 1..=n {
        if set.contains(&i) {
            cand.push(i);
        }
    }

    if cand.len() <= 1 {
        println!("{}", 0);
    } else if cand.len() % 2 == 0 {
        let mut ans = 0;
        for i in (0..cand.len()).filter(|x| x % 2 == 0) {
            ans += cand[i + 1] - cand[i];
        }
        println!("{}", ans);
    } else {
        let mut ans = 0;

        for i in (1..cand.len()).filter(|i| *i % 2 == 0) {
            ans += cand[i] - cand[i - 1];
        }

        let mut now = ans;

        for i in (2..cand.len()).filter(|i| *i % 2 == 0) {
            now += cand[i - 1] - cand[i - 2];
            now -= cand[i] - cand[i - 1];
            ans = ans.min(now);
        }
        println!("{}", ans);
    }
}
