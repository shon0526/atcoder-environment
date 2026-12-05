#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::Bytes;

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
        s: Chars,
        q: usize,
        cd: [(char, char); q],
    }

    let r = 97 + 26;
    let mut c_now = (97..r).map(|i: u8| i as char).collect_vec();
    for (c, d) in cd {
        for i in 0..26 {
            if c_now[i] == c {
                c_now[i] = d;
            }
        }
    }

    let mut ans = "".to_string();

    for i in 0..n {
        let id = s[i] as usize - 'a' as usize;
        ans.push(c_now[id]);
    }

    println!("{}", ans);
}
