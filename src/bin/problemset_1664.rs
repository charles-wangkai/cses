// https://codeforces.com/blog/entry/142880

use std::io::{stdin, BufRead, BufReader};

fn main() {
    let mut br = BufReader::new(stdin());

    let mut line = String::new();
    br.read_line(&mut line).unwrap();
    let mut split = line.split_whitespace();
    let n = split.next().unwrap().parse().unwrap();
    let q = split.next().unwrap().parse().unwrap();
    let mut a = Vec::new();
    let mut b = Vec::new();
    for _ in 0..n {
        let mut line = String::new();
        br.read_line(&mut line).unwrap();
        let mut split = line.split_whitespace();
        a.push(split.next().unwrap().parse().unwrap());
        b.push(split.next().unwrap().parse().unwrap());
    }
    let mut c = Vec::new();
    let mut d = Vec::new();
    for _ in 0..q {
        let mut line = String::new();
        br.read_line(&mut line).unwrap();
        let mut split = line.split_whitespace();
        c.push(split.next().unwrap().parse().unwrap());
        d.push(split.next().unwrap().parse().unwrap());
    }

    println!("{}", solve(&a, &b, &c, &d));
}

fn solve(a: &[usize], b: &[usize], c: &[usize], d: &[usize]) -> String {
    let time_num = b.iter().max().copied().unwrap() + 1;
    let mut nexts = vec![vec![usize::MAX; (time_num.ilog2() as usize) + 1]; time_num];
    for i in 0..a.len() {
        nexts[a[i]][0] = nexts[a[i]][0].min(b[i]);
    }
    for i in (0..nexts.len() - 1).rev() {
        nexts[i][0] = nexts[i][0].min(nexts[i + 1][0]);
    }
    for j in 1..nexts[0].len() {
        for i in 0..nexts.len() {
            if nexts[i][j - 1] != usize::MAX {
                nexts[i][j] = nexts[nexts[i][j - 1]][j - 1];
            }
        }
    }

    (0..c.len())
        .map(|i| {
            let mut result = 0;
            let mut index = c[i];
            for j in (0..nexts[0].len()).rev() {
                if nexts[index][j] <= d[i] {
                    result += 1 << j;
                    index = nexts[index][j];
                }
            }

            result
        })
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}
