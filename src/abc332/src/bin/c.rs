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
        m: i64,
        mut s: Chars,
    }

    s.push('0');
    let mut ans = 0;
    let mut x = 0;
    let mut y = 0;

    for i in 0..n + 1 {
        if s[i] == '0' {
            ans = ans.max((x + y - m).max(y));
            x = 0;
            y = 0;
        } else if s[i] == '1' {
            x += 1;
        } else {
            y += 1;
        }
        //        println!("i: {} now: {}", i, now);
    }

    println!("{}", ans);
}
