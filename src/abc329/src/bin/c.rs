#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Bytes, Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
        s: Chars,
    }

    let mut lr = Vec::new();

    let mut pair = (s[0], 1);

    if n == 1 {
        println!("{}", 1);
        return;
    }

    for i in 1..n {
        if s[i] == pair.0 {
            pair.1 += 1;
        } else {
            lr.push(pair);
            pair = (s[i], 1);
        }
    }

    lr.push(pair);

    let mut cnts = vec![0; 26];
    for (c, cnt) in lr {
        let idx = c as usize - 'a' as usize;
        cnts[idx] = cnts[idx].max(cnt);
    }

    let ans = cnts.iter().sum::<usize>();
    println!("{}", ans);
}
