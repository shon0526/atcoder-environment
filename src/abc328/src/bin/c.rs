#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::iter;

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
        q: usize,
        s: Chars,
    }
    let mut cnts = vec![0_i64; n];
    for i in 1..n {
        if n >= 2 && s[i] == s[i - 1] {
            cnts[i] = 1;
        }
    }

    //    dbg!(&cnts);

    let pref = iter::once(0)
        .chain(cnts.iter().scan(0, |sum, x| {
            *sum += x;
            Some(*sum)
        }))
        .collect_vec();

    for _ in 0..q {
        input! {
            l: usize,
            r: usize,
        }

        println!("{}", pref[r] - pref[l]);
    }
}
