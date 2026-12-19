use std::{
    collections::HashSet,
    io::{stdin, BufRead, BufReader},
};

fn main() {
    let mut br = BufReader::new(stdin());

    let mut line = String::new();
    br.read_line(&mut line).unwrap();
    let mut split = line.split_whitespace();
    let n = split.next().unwrap().parse().unwrap();
    let mut line = String::new();
    br.read_line(&mut line).unwrap();
    let mut split = line.split_whitespace();
    let mut c = Vec::new();
    for _ in 0..n {
        c.push(split.next().unwrap().parse().unwrap());
    }
    let mut a = Vec::new();
    let mut b = Vec::new();
    for _ in 0..n - 1 {
        let mut line = String::new();
        br.read_line(&mut line).unwrap();
        let mut split = line.split_whitespace();
        a.push(split.next().unwrap().parse().unwrap());
        b.push(split.next().unwrap().parse().unwrap());
    }

    println!("{}", solve(&c, &a, &b));
}

fn solve(c: &[i32], a: &[usize], b: &[usize]) -> String {
    let n = c.len();

    let mut adj_vecs = vec![Vec::new(); n];
    for i in 0..a.len() {
        adj_vecs[a[i] - 1].push(b[i] - 1);
        adj_vecs[b[i] - 1].push(a[i] - 1);
    }

    let mut subtree_color_nums = vec![0; n];
    search(&mut subtree_color_nums, c, &adj_vecs, usize::MAX, 0);

    subtree_color_nums
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn search(
    subtree_color_nums: &mut [usize],
    c: &[i32],
    adj_vecs: &[Vec<usize>],
    parent: usize,
    node: usize,
) -> HashSet<i32> {
    let mut colors = HashSet::from([c[node]]);

    for &adj in &adj_vecs[node] {
        if adj != parent {
            colors = merge(colors, search(subtree_color_nums, c, adj_vecs, node, adj));
        }
    }

    subtree_color_nums[node] = colors.len();

    colors
}

fn merge(mut colors1: HashSet<i32>, colors2: HashSet<i32>) -> HashSet<i32> {
    if colors1.len() < colors2.len() {
        return merge(colors2, colors1);
    }

    colors1.extend(colors2);

    colors1
}
