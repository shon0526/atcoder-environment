#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        s: Chars,
    }

    let mut c_cnt = vec![0; 26];
    let n = s.len();

    for i in 0..n {
        let c = s[i];
        c_cnt[c as usize - 'a' as usize] += 1;
    }

    let mut is_ok = c_cnt.iter().copied().any(|x| x > 1);
    let mut ans = if is_ok { 1 } else { 0 };

    for i in 0..n - 1 {
        let id = s[i] as usize - 'a' as usize;
        let cnt = (n - i - 1) - (c_cnt[id] - 1);
        //        println!("cnt {}", cnt);
        ans += cnt;
        c_cnt[id] -= 1;
    }
    println!("{}", ans);
}
