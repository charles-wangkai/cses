// https://cp-algorithms.com/graph/hld.html
// https://gist.github.com/charles-wangkai/a8c61874674c870a389cbab35d94cc81

use std::{
    io::{stdin, BufRead, BufReader},
    mem::swap,
};

fn main() {
    let mut br = BufReader::new(stdin());

    let mut line = String::new();
    br.read_line(&mut line).unwrap();
    let mut split = line.split_whitespace();
    let n = split.next().unwrap().parse().unwrap();
    let q = split.next().unwrap().parse().unwrap();
    let mut line = String::new();
    br.read_line(&mut line).unwrap();
    let mut split = line.split_whitespace();
    let mut v = Vec::new();
    for _ in 0..n {
        v.push(split.next().unwrap().parse().unwrap());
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
    let mut queries = Vec::new();
    for _ in 0..q {
        let mut line = String::new();
        br.read_line(&mut line).unwrap();
        queries.push(line);
    }

    println!("{}", solve(&v, &a, &b, &queries));
}

fn solve(v: &[i32], a: &[usize], b: &[usize], queries: &[String]) -> String {
    let n = v.len();

    let mut adj_vecs = vec![Vec::new(); n];
    for i in 0..a.len() {
        adj_vecs[a[i] - 1].push(b[i] - 1);
        adj_vecs[b[i] - 1].push(a[i] - 1);
    }

    let mut depths = vec![0; n];
    let mut parents = vec![0; n];
    let mut heavies = vec![usize::MAX; n];
    dfs(
        &mut depths,
        &mut parents,
        &mut heavies,
        &adj_vecs,
        0,
        usize::MAX,
        0,
    );

    let mut heads = vec![0; n];
    let mut indices = vec![0; n];
    let mut curr_index = 0;
    decompose(
        &mut heads,
        &mut indices,
        &mut curr_index,
        &adj_vecs,
        &parents,
        &heavies,
        0,
        0,
    );

    let mut values = vec![0; n];
    for i in 0..n {
        values[indices[i]] = v[i];
    }

    let mut seg_tree = SegTree::new(&values);

    let mut result = Vec::new();
    for query in queries {
        let mut split = query.split_whitespace();
        let kind: i32 = split.next().unwrap().parse().unwrap();
        if kind == 1 {
            let s: usize = split.next().unwrap().parse().unwrap();
            let x = split.next().unwrap().parse().unwrap();

            seg_tree.update(indices[s - 1], x);
        } else {
            let a: usize = split.next().unwrap().parse().unwrap();
            let b: usize = split.next().unwrap().parse().unwrap();

            result.push(query_path(
                &depths,
                &parents,
                &heads,
                &indices,
                &seg_tree,
                a - 1,
                b - 1,
            ));
        }
    }

    result
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn decompose(
    heads: &mut [usize],
    indices: &mut [usize],
    curr_index: &mut usize,
    adj_vecs: &[Vec<usize>],
    parents: &[usize],
    heavies: &[usize],
    head: usize,
    node: usize,
) {
    heads[node] = head;

    indices[node] = *curr_index;
    *curr_index += 1;

    if heavies[node] != usize::MAX {
        decompose(
            heads,
            indices,
            curr_index,
            adj_vecs,
            parents,
            heavies,
            head,
            heavies[node],
        );
    }

    for &adj in &adj_vecs[node] {
        if adj != parents[node] && adj != heavies[node] {
            decompose(
                heads, indices, curr_index, adj_vecs, parents, heavies, adj, adj,
            );
        }
    }
}

fn dfs(
    depths: &mut [i32],
    parents: &mut [usize],
    heavies: &mut [usize],
    adj_vecs: &[Vec<usize>],
    depth: i32,
    parent: usize,
    node: usize,
) -> i32 {
    depths[node] = depth;
    parents[node] = parent;

    let mut size = 1;
    let mut max_c_size = 0;
    for &adj in &adj_vecs[node] {
        if adj != parent {
            let c_size = dfs(depths, parents, heavies, adj_vecs, depth + 1, node, adj);
            size += c_size;
            if c_size > max_c_size {
                max_c_size = c_size;
                heavies[node] = adj;
            }
        }
    }

    size
}

fn query_path(
    depths: &[i32],
    parents: &[usize],
    heads: &[usize],
    indices: &[usize],
    seg_tree: &SegTree,
    mut node1: usize,
    mut node2: usize,
) -> i32 {
    let mut result = i32::MIN;
    while heads[node1] != heads[node2] {
        if depths[heads[node1]] > depths[heads[node2]] {
            swap(&mut node1, &mut node2);
        }

        result = result.max(seg_tree.query(indices[heads[node2]], indices[node2]));

        node2 = parents[heads[node2]];
    }

    if depths[node1] > depths[node2] {
        swap(&mut node1, &mut node2);
    }

    result = result.max(seg_tree.query(indices[node1], indices[node2]));

    result
}

struct SegTree {
    n: usize,
    tree: Vec<i32>,
}

impl SegTree {
    fn new(values: &[i32]) -> Self {
        let n = values.len();
        let mut tree = vec![i32::MIN; 2 * n];
        tree[n..].copy_from_slice(values);

        for i in (1..n).rev() {
            tree[i] = tree[2 * i].max(tree[2 * i + 1]);
        }

        Self { n, tree }
    }

    fn update(&mut self, index: usize, value: i32) {
        let mut i = index + self.n;
        self.tree[i] = value;

        loop {
            i /= 2;
            if i == 0 {
                break;
            }

            self.tree[i] = self.tree[2 * i].max(self.tree[2 * i + 1]);
        }
    }

    fn query(&self, mut left: usize, mut right: usize) -> i32 {
        left += self.n;
        right += self.n + 1;

        let mut result = i32::MIN;
        while left < right {
            if left & 1 == 1 {
                result = result.max(self.tree[left]);
                left += 1;
            }
            if right & 1 == 1 {
                right -= 1;
                result = result.max(self.tree[right]);
            }

            left /= 2;
            right /= 2;
        }

        result
    }
}
