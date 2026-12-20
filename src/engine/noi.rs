//! Singapore NOI orientation: IOI Syllabus topic weighting plus a curated
//! index of historical Singapore National Olympiad in Informatics tasks.
//!
//! The topic classifications follow the official IOI Syllabus (2025/2027
//! edition, <https://algo.sk/ioi-syllabus/>). Historical task names and years
//! come from the `noisg/sg_noi_archive` and the later `noisg/noi-*` archives;
//! topics are a compact editorial index used to surface recurring Singapore
//! NOI patterns rather than an exhaustive per-task metadata feed.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Serialize;

/// Official IOI Syllabus topic classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SyllabusStatus {
    /// Included, unlimited (prerequisite knowledge).
    Included,
    /// Included, not for task description / included, to be defined.
    CodeOnly,
    /// Outside of focus.
    OutsideFocus,
    /// Explicitly excluded (or excluded but open to discussion).
    Excluded,
}

impl SyllabusStatus {
    fn weight(self) -> f64 {
        match self {
            SyllabusStatus::Included => 0.55,
            SyllabusStatus::CodeOnly => 0.85,
            SyllabusStatus::OutsideFocus => 0.35,
            SyllabusStatus::Excluded => 0.10,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct SyllabusTopic {
    /// Canonical topic id shared with Codeforces tags and the practice engine.
    pub topic: &'static str,
    /// Syllabus section/area (for example `AL3a`).
    pub area: &'static str,
    pub status: SyllabusStatus,
}

/// Official IOI Syllabus topics normalised onto CPOS's canonical topic ids.
pub static SYLLABUS_TOPICS: &[SyllabusTopic] = &[
    SyllabusTopic {
        topic: "implementation",
        area: "PF1/PF2",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "brute force",
        area: "AL2",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "math",
        area: "NG",
        status: SyllabusStatus::Included,
    },
    SyllabusTopic {
        topic: "greedy",
        area: "AL2",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "sortings",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "constructive algorithms",
        area: "AL2",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "binary search",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "two pointers",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "prefix sums",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "strings",
        area: "PF3/AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "number theory",
        area: "NG/AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "dp",
        area: "AL2",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "dfs and similar",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "expression parsing",
        area: "PF3/AL7",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "graphs",
        area: "DS5/AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "dsu",
        area: "AL3b",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "bitmasks",
        area: "DS4/AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "combinatorics",
        area: "DS4",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "trees",
        area: "DS5/AL3b",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "data structures",
        area: "AL3b",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "shortest paths",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "divide and conquer",
        area: "AL2/PF4",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "probabilities",
        area: "DS6",
        status: SyllabusStatus::OutsideFocus,
    },
    SyllabusTopic {
        topic: "geometry",
        area: "NG/AL10",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "convex hull",
        area: "AL10",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "sweep line",
        area: "AL10",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "coordinate compression",
        area: "AL10",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "games",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "flows",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "graph matchings",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "meet-in-the-middle",
        area: "AL2",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "ternary search",
        area: "AL3a",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "2-sat",
        area: "AL3a",
        status: SyllabusStatus::OutsideFocus,
    },
    SyllabusTopic {
        topic: "interactive",
        area: "PF5",
        status: SyllabusStatus::OutsideFocus,
    },
    SyllabusTopic {
        topic: "simulation",
        area: "PF2",
        status: SyllabusStatus::Included,
    },
    SyllabusTopic {
        topic: "observation",
        area: "PF2",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "optimization",
        area: "AL1",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "grid",
        area: "DS5",
        status: SyllabusStatus::Included,
    },
    SyllabusTopic {
        topic: "backtracking",
        area: "AL2/PF4",
        status: SyllabusStatus::CodeOnly,
    },
    SyllabusTopic {
        topic: "recursion",
        area: "PF4",
        status: SyllabusStatus::Included,
    },
    SyllabusTopic {
        topic: "hashing",
        area: "AL3b (excluded)",
        status: SyllabusStatus::Excluded,
    },
    SyllabusTopic {
        topic: "string suffix structures",
        area: "AL3b (excluded)",
        status: SyllabusStatus::Excluded,
    },
    SyllabusTopic {
        topic: "matrices",
        area: "Other mathematics (excluded)",
        status: SyllabusStatus::Excluded,
    },
    SyllabusTopic {
        topic: "fft",
        area: "Other mathematics (excluded)",
        status: SyllabusStatus::Excluded,
    },
];

/// Canonicalise platform tags onto the shared CPOS topic vocabulary.
///
/// Codeforces already uses its native tag names. AtCoder's AI-tagged API uses
/// a richer, natural-language vocabulary (`graph theory`, `shortest path`,
/// `segment tree`, `prefix sum`, ...), and a few Codeforces aliases exist too.
pub fn canonical_topic(tag: &str) -> String {
    let mut normalized = String::with_capacity(tag.len());
    for part in tag.split_whitespace() {
        if !normalized.is_empty() {
            normalized.push(' ');
        }
        for ch in part.chars() {
            normalized.push(ch.to_ascii_lowercase());
        }
    }
    match alias_map().get(normalized.as_str()) {
        Some(canonical) => (*canonical).to_string(),
        None => normalized,
    }
}

fn alias_map() -> &'static HashMap<&'static str, &'static str> {
    static ALIASES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    ALIASES.get_or_init(|| {
        TOPIC_ALIASES
            .iter()
            .copied()
            .collect::<HashMap<&'static str, &'static str>>()
    })
}

/// Exact or canonical topic equality, shared by UI and practice filters.
pub fn tag_matches(problem_tag: &str, wanted: &str) -> bool {
    problem_tag.trim().eq_ignore_ascii_case(wanted.trim())
        || canonical_topic(problem_tag) == canonical_topic(wanted)
}

/// Canonicalise and de-duplicate a problem/submission tag list. Order is
/// preserved with the first occurrence winning.
pub fn canonical_tags(tags: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for tag in tags {
        let canonical = canonical_topic(tag);
        if !canonical.is_empty() && seen.insert(canonical.clone()) {
            out.push(canonical);
        }
    }
    out
}

const TOPIC_ALIASES: &[(&str, &str)] = &[
    // Graphs / traversal.
    ("graph", "graphs"),
    ("graph theory", "graphs"),
    ("graphs", "graphs"),
    ("dfs", "graphs"),
    ("bfs", "graphs"),
    ("dfs and similar", "dfs and similar"),
    ("connected components", "graphs"),
    ("connectivity", "graphs"),
    ("cycle", "graphs"),
    ("cycle detection", "graphs"),
    ("topological sort", "graphs"),
    ("euler path", "graphs"),
    ("euler tour", "graphs"),
    ("grid graph", "grid"),
    ("flood fill", "graphs"),
    ("strongly connected components", "graphs"),
    ("scc", "graphs"),
    ("bridges", "graphs"),
    ("articulation points", "graphs"),
    ("biconnected components", "graphs"),
    ("bipartite graph", "graphs"),
    // Shortest paths.
    ("shortest path", "shortest paths"),
    ("shortest paths", "shortest paths"),
    ("dijkstra", "shortest paths"),
    ("0-1 bfs", "shortest paths"),
    ("bellman ford", "shortest paths"),
    ("floyd warshall", "shortest paths"),
    // Trees.
    ("tree", "trees"),
    ("trees", "trees"),
    ("lca", "trees"),
    ("binary lifting", "trees"),
    ("heavy light decomposition", "trees"),
    ("centroid decomposition", "trees"),
    ("dp on trees", "trees"),
    ("rerooting", "trees"),
    ("small to large", "trees"),
    ("diameter", "trees"),
    // DSU / flow / matching.
    ("union find", "dsu"),
    ("disjoint set union", "dsu"),
    ("disjoint sets", "dsu"),
    ("network flow", "flows"),
    ("max flow", "flows"),
    ("bipartite matching", "graph matchings"),
    ("matching", "graph matchings"),
    // Data structures.
    ("data structure", "data structures"),
    ("segment tree", "data structures"),
    ("lazy propagation", "data structures"),
    ("binary indexed tree", "data structures"),
    ("fenwick", "data structures"),
    ("fenwick tree", "data structures"),
    ("segment tree beats", "data structures"),
    ("sparse table", "data structures"),
    ("sqrt decomposition", "data structures"),
    ("treap", "data structures"),
    ("ordered set", "data structures"),
    ("persistent segment tree", "data structures"),
    ("range query", "data structures"),
    ("priority queue", "data structures"),
    ("monotonic stack", "data structures"),
    ("stack", "data structures"),
    ("queue", "data structures"),
    ("deque", "data structures"),
    ("trie", "data structures"),
    // Dynamic programming.
    ("dynamic programming", "dp"),
    ("knapsack", "dp"),
    ("bitmask dp", "bitmasks"),
    ("digit dp", "dp"),
    ("interval dp", "dp"),
    ("tree dp", "dp"),
    ("sos dp", "bitmasks"),
    ("memoization", "dp"),
    // Bitmasks.
    ("bitmask", "bitmasks"),
    ("bit manipulation", "bitmasks"),
    ("bitwise", "bitmasks"),
    ("xor", "bitmasks"),
    ("bitset", "bitmasks"),
    // Two pointers / prefix sums.
    ("two pointer", "two pointers"),
    ("sliding window", "two pointers"),
    ("prefix sum", "prefix sums"),
    ("difference array", "prefix sums"),
    // Strings.
    ("string", "strings"),
    ("string processing", "strings"),
    ("palindrome", "strings"),
    ("manacher", "strings"),
    ("z algorithm", "strings"),
    ("kmp", "strings"),
    ("rolling hash", "hashing"),
    ("suffix array", "string suffix structures"),
    ("suffix automaton", "string suffix structures"),
    ("aho corasick", "string suffix structures"),
    // Math / number theory.
    ("mathematics", "math"),
    ("arithmetic", "math"),
    ("formula", "math"),
    ("parity", "math"),
    ("modular arithmetic", "number theory"),
    ("modulo", "number theory"),
    ("gcd", "number theory"),
    ("prime factorization", "number theory"),
    ("sieve", "number theory"),
    ("divisors", "number theory"),
    ("primes", "number theory"),
    ("prime numbers", "number theory"),
    ("modular inverse", "number theory"),
    // Counting / combinatorics / probability.
    ("counting", "combinatorics"),
    ("inclusion exclusion", "combinatorics"),
    ("binomial coefficient", "combinatorics"),
    ("permutation", "combinatorics"),
    ("probability", "probabilities"),
    ("expectation", "probabilities"),
    ("game theory", "games"),
    ("two player game", "games"),
    ("minimax", "games"),
    // Search / strategies.
    ("binary search on answer", "binary search"),
    ("parallel binary search", "binary search"),
    ("search", "binary search"),
    ("ternary search", "ternary search"),
    ("meet in the middle", "meet-in-the-middle"),
    ("enumeration", "brute force"),
    ("exhaustive search", "brute force"),
    ("constructive", "constructive algorithms"),
    ("divide and conquer", "divide and conquer"),
    ("sorting", "sortings"),
    ("coordinate compression", "coordinate compression"),
    ("sweep line", "sweep line"),
    ("convex hull", "convex hull"),
    // Geometry.
    ("computational geometry", "geometry"),
    ("coordinate geometry", "geometry"),
    ("2d geometry", "geometry"),
    // Interactive / misc.
    ("convex hull trick", "data structures"),
    ("matrix", "matrices"),
    ("matrix exponentiation", "matrices"),
    ("polynomial", "matrices"),
    ("ntt", "fft"),
    ("fast fourier transform", "fft"),
    ("ad hoc", "implementation"),
    ("brute-force", "brute force"),
    ("case work", "implementation"),
    ("heuristic", "observation"),
    ("constraint", "observation"),
    ("state", "dp"),
    ("array", "implementation"),
    ("input output", "implementation"),
    ("language features", "implementation"),
    // Additional vocabulary emitted by the AtCoder AI tagging model.
    ("conditional", "implementation"),
    ("2d array", "implementation"),
    ("iterative", "implementation"),
    ("validation", "implementation"),
    ("introductory", "implementation"),
    ("encoding", "implementation"),
    ("swap", "implementation"),
    ("reversal", "implementation"),
    ("circular array", "implementation"),
    ("lexicographical", "implementation"),
    ("pattern", "observation"),
    ("invariant", "observation"),
    ("symmetry", "observation"),
    ("optimization", "optimization"),
    ("amortized analysis", "optimization"),
    ("scheduling", "greedy"),
    ("2d prefix sum", "prefix sums"),
    ("prefix", "prefix sums"),
    ("range sum query", "data structures"),
    ("range update", "data structures"),
    ("point update", "data structures"),
    ("range maximum query", "data structures"),
    ("range minimum query", "data structures"),
    ("lazy segment tree", "data structures"),
    ("offline processing", "data structures"),
    ("multiset", "data structures"),
    ("frequency array", "data structures"),
    ("precomputation", "data structures"),
    ("min cut", "flows"),
    ("min cost flow", "flows"),
    ("flow", "flows"),
    ("minimum spanning tree", "graphs"),
    ("spanning tree", "graphs"),
    ("kruskal", "graphs"),
    ("hamiltonian path", "graphs"),
    ("graph coloring", "graphs"),
    ("dag", "graphs"),
    ("directed graph", "graphs"),
    ("functional graph", "graphs"),
    ("reachability", "graphs"),
    ("grid path", "grid"),
    ("dp on grids", "dp"),
    ("tree diameter", "trees"),
    ("subtree", "trees"),
    ("binary tree", "trees"),
    ("lis", "dp"),
    ("subset sum", "dp"),
    ("linear dp", "dp"),
    ("dp optimization", "dp"),
    ("recurrence", "dp"),
    ("hash map", "hashing"),
    ("string matching", "strings"),
    ("substring", "strings"),
    ("periodicity", "strings"),
    ("balanced bracket sequence", "strings"),
    ("edit distance", "dp"),
    ("contribution counting", "combinatorics"),
    ("stars and bars", "combinatorics"),
    ("pigeonhole", "combinatorics"),
    ("sprague grundy", "games"),
    ("nim", "games"),
    ("impartial game", "games"),
    ("combinatorial game", "games"),
    ("randomization", "probabilities"),
    ("linear algebra", "matrices"),
    ("gaussian elimination", "matrices"),
    ("convolution", "fft"),
    ("formal power series", "fft"),
    ("xor basis", "bitmasks"),
    ("base representation", "number theory"),
    ("base conversion", "number theory"),
    ("digit sum", "number theory"),
    ("lcm", "number theory"),
    ("divisibility", "number theory"),
    ("modular exponentiation", "number theory"),
    ("euclidean algorithm", "number theory"),
    ("prime sieve", "number theory"),
    ("euclidean distance", "geometry"),
    ("manhattan distance", "geometry"),
    ("rectangle", "geometry"),
    ("plane sweep", "sweep line"),
    ("3d geometry", "geometry"),
    ("parsing", "expression parsing"),
    // Extended AtCoder AI-tag vocabulary, normalised to the same curriculum
    // vocabulary so weakness stats, filters and NOI scoring aggregate cleanly.
    ("degree", "graphs"),
    ("edge", "graphs"),
    ("eulerian path", "graphs"),
    ("longest path", "graphs"),
    ("traversal", "graphs"),
    ("bridge", "graphs"),
    ("tarjan", "graphs"),
    ("undirected graph", "graphs"),
    ("weighted graph", "graphs"),
    ("forest", "graphs"),
    ("unicyclic graph", "graphs"),
    ("clique", "graphs"),
    ("complete graph", "graphs"),
    ("bipartite", "graphs"),
    ("cactus graph", "graphs"),
    ("2 edge connected components", "graphs"),
    ("complement graph", "graphs"),
    ("planar graph", "graphs"),
    ("chinese postman problem", "graphs"),
    ("kirchhoff theorem", "graphs"),
    ("spanning forest", "graphs"),
    ("minimum spanning forest", "graphs"),
    ("maximum spanning forest", "graphs"),
    ("network", "graphs"),
    ("treewidth", "graphs"),
    ("graph matching", "graphs"),
    ("rooted tree", "trees"),
    ("centroid", "trees"),
    ("tree distance", "trees"),
    ("tree path", "trees"),
    ("virtual tree", "trees"),
    ("subtree size", "trees"),
    ("small to large merging", "trees"),
    ("cartesian tree", "trees"),
    ("prufer sequence", "trees"),
    ("binary search tree", "trees"),
    ("n-ary tree", "trees"),
    ("tree decomposition", "trees"),
    ("steiner tree", "trees"),
    ("block cut tree", "trees"),
    ("auxiliary tree", "trees"),
    ("kruskal reconstruction tree", "trees"),
    ("tree knapsack", "trees"),
    ("all pairs shortest paths", "shortest paths"),
    ("single source shortest path", "shortest paths"),
    ("multi source shortest path", "shortest paths"),
    ("negative cycle", "shortest paths"),
    ("spfa", "shortest paths"),
    ("k shortest paths", "shortest paths"),
    ("difference constraints", "shortest paths"),
    ("shortest path tree", "shortest paths"),
    ("union-find", "dsu"),
    ("weighted dsu", "dsu"),
    ("dsu with rollback", "dsu"),
    ("disjoint set", "dsu"),
    ("dinic", "flows"),
    ("min cost max flow", "flows"),
    ("max flow min cut", "flows"),
    ("ford fulkerson", "flows"),
    ("project selection problem", "flows"),
    ("vertex disjoint paths", "flows"),
    ("circulation", "flows"),
    ("bipartite flow", "flows"),
    ("maximum matching", "graph matchings"),
    ("maximum bipartite matching", "graph matchings"),
    ("perfect matching", "graph matchings"),
    ("minimum weight perfect matching", "graph matchings"),
    ("general matching", "graph matchings"),
    ("minimum cost matching", "graph matchings"),
    ("blossom algorithm", "graph matchings"),
    ("hopcroft karp", "graph matchings"),
    ("hall theorem", "graph matchings"),
    ("path cover", "graph matchings"),
    ("vertex cover", "graph matchings"),
    ("maximum weight matching", "graph matchings"),
    ("matching in general graph", "graph matchings"),
    ("linked list", "data structures"),
    ("order statistic tree", "data structures"),
    ("balanced bst", "data structures"),
    ("splay tree", "data structures"),
    ("rbst", "data structures"),
    ("top tree", "data structures"),
    ("monotonic queue", "data structures"),
    ("mo's algorithm", "data structures"),
    ("merge sort tree", "data structures"),
    ("dynamic segment tree", "data structures"),
    ("persistent data structure", "data structures"),
    ("2d segment tree", "data structures"),
    ("2d binary indexed tree", "data structures"),
    ("segment tree merging", "data structures"),
    ("rollback", "data structures"),
    ("dynamic data structure", "data structures"),
    ("online algorithm", "data structures"),
    ("binary trie", "data structures"),
    ("xor trie", "data structures"),
    ("chtholly tree", "data structures"),
    ("kd tree", "data structures"),
    ("li chao tree", "data structures"),
    ("dynamic connectivity", "data structures"),
    ("monoid", "data structures"),
    ("point query", "data structures"),
    ("range counting", "data structures"),
    ("2d range query", "data structures"),
    ("2d range counting", "data structures"),
    ("0-1 knapsack", "dp"),
    ("lcs", "dp"),
    ("lds", "dp"),
    ("kadane", "dp"),
    ("broken profile dp", "dp"),
    ("2d dp", "dp"),
    ("3d dp", "dp"),
    ("4d dp", "dp"),
    ("range dp", "dp"),
    ("string dp", "dp"),
    ("slope trick", "dp"),
    ("slope optimization", "dp"),
    ("monge optimization", "dp"),
    ("knuth optimization", "dp"),
    ("dp on graphs", "dp"),
    ("dp on dag", "dp"),
    ("dp on partitions", "dp"),
    ("dp on subsequences", "dp"),
    ("dp on automaton", "dp"),
    ("alien trick", "dp"),
    ("monge array", "dp"),
    ("quadrangle inequality", "dp"),
    ("convex dp", "dp"),
    ("divide and conquer optimization", "dp"),
    ("prefix dp", "dp"),
    ("suffix dp", "dp"),
    ("prefix suffix dp", "dp"),
    ("sequence dp", "dp"),
    ("subsequence dp", "dp"),
    ("segment dp", "dp"),
    ("consecutive segment dp", "dp"),
    ("connected component dp", "dp"),
    ("dp on ring", "dp"),
    ("transition", "dp"),
    ("layered graph", "dp"),
    ("subset", "bitmasks"),
    ("subset dp", "bitmasks"),
    ("xor convolution", "bitmasks"),
    ("zeta transform", "bitmasks"),
    ("gray code", "bitmasks"),
    ("gf2", "bitmasks"),
    ("bit", "bitmasks"),
    ("bitwise operations", "bitmasks"),
    ("boolean array", "bitmasks"),
    ("2d boolean array", "bitmasks"),
    ("chinese remainder theorem", "number theory"),
    ("extended euclidean algorithm", "number theory"),
    ("fermat little theorem", "number theory"),
    ("euler totient function", "number theory"),
    ("euler theorem", "number theory"),
    ("lucas theorem", "number theory"),
    ("segmented sieve", "number theory"),
    ("primality test", "number theory"),
    ("miller rabin", "number theory"),
    ("factorization", "number theory"),
    ("divisor sum", "number theory"),
    ("gcd lcm", "number theory"),
    ("floor sum", "number theory"),
    ("diophantine equation", "number theory"),
    ("primitive root", "number theory"),
    ("discrete logarithm", "number theory"),
    ("baby step giant step", "number theory"),
    ("legendre formula", "number theory"),
    ("perfect squares", "number theory"),
    ("perfect powers", "number theory"),
    ("triangular numbers", "number theory"),
    ("mobius inversion", "number theory"),
    ("mobius function", "number theory"),
    ("factoradic", "number theory"),
    ("factorial number system", "number theory"),
    ("du's sieve", "number theory"),
    ("min 25 sieve", "number theory"),
    ("carmichael function", "number theory"),
    ("goldbach conjecture", "number theory"),
    ("frobenius number", "number theory"),
    ("stern brocot tree", "number theory"),
    ("continuants", "number theory"),
    ("balanced ternary representation", "number theory"),
    ("balanced number system", "number theory"),
    ("algebra", "math"),
    ("arithmetic progression", "math"),
    ("geometric progression", "math"),
    ("fractions", "math"),
    ("big integer", "math"),
    ("inequality", "math"),
    ("induction", "math"),
    ("calculus", "math"),
    ("trigonometry", "math"),
    ("physics", "math"),
    ("numerical analysis", "math"),
    ("newton method", "math"),
    ("fibonacci", "math"),
    ("lucas numbers", "math"),
    ("pythagorean triples", "math"),
    ("pythagorean theorem", "math"),
    ("bezout theorem", "math"),
    ("stolz cesaro theorem", "math"),
    ("rearrangement inequality", "math"),
    ("power sum", "math"),
    ("powers of two", "math"),
    ("factorial", "combinatorics"),
    ("catalan numbers", "combinatorics"),
    ("stirling numbers", "combinatorics"),
    ("burnside lemma", "combinatorics"),
    ("polya enumeration", "combinatorics"),
    ("young tableau", "combinatorics"),
    ("derangement", "combinatorics"),
    ("binomial theorem", "combinatorics"),
    ("pascal triangle", "combinatorics"),
    ("lattice path", "combinatorics"),
    ("hook length formula", "combinatorics"),
    ("multinomial coefficient", "combinatorics"),
    ("ballot theorem", "combinatorics"),
    ("bell numbers", "combinatorics"),
    ("cayley formula", "combinatorics"),
    ("lagrange inversion", "combinatorics"),
    ("robinson schensted", "combinatorics"),
    ("pentagonal number theorem", "combinatorics"),
    ("antichain", "combinatorics"),
    ("poset", "combinatorics"),
    ("dilworth theorem", "combinatorics"),
    ("bijection", "combinatorics"),
    ("group theory", "combinatorics"),
    ("set theory", "combinatorics"),
    ("matroid", "combinatorics"),
    ("partition", "combinatorics"),
    ("tiling", "combinatorics"),
    ("ranking", "combinatorics"),
    ("voting", "combinatorics"),
    ("pigeonhole principle", "combinatorics"),
    ("inclusion-exclusion", "combinatorics"),
    ("generating function", "combinatorics"),
    ("generating functions", "combinatorics"),
    ("power series", "combinatorics"),
    ("exponential generating function", "combinatorics"),
    ("string reversal", "strings"),
    ("lcp", "strings"),
    ("suffix", "strings"),
    ("binary string", "strings"),
    ("string hashing", "strings"),
    ("palindromic tree", "strings"),
    ("eertree", "strings"),
    ("run-length encoding", "strings"),
    ("regular expressions", "strings"),
    ("kmp algorithm", "strings"),
    ("z-function", "strings"),
    ("manacher algorithm", "strings"),
    ("triangle", "geometry"),
    ("circle", "geometry"),
    ("polygon", "geometry"),
    ("convex polygon", "geometry"),
    ("lattice points", "geometry"),
    ("line intersection", "geometry"),
    ("line segment intersection", "geometry"),
    ("point in polygon", "geometry"),
    ("rectangle union", "geometry"),
    ("rectangle intersection", "geometry"),
    ("circle intersection", "geometry"),
    ("circle rectangle intersection", "geometry"),
    ("polyomino", "geometry"),
    ("minimum enclosing circle", "geometry"),
    ("voronoi diagram", "geometry"),
    ("area calculation", "geometry"),
    ("perimeter calculation", "geometry"),
    ("shoelace formula", "geometry"),
    ("circle geometry", "geometry"),
    ("angle calculation", "geometry"),
    ("dot product", "geometry"),
    ("triangle inequality", "geometry"),
    ("ray casting", "geometry"),
    ("bounding box", "geometry"),
    ("half plane", "geometry"),
    ("half plane intersection", "geometry"),
    ("segment intersection", "geometry"),
    ("line segment", "geometry"),
    ("visibility", "geometry"),
    ("visibility graph", "geometry"),
    ("high dimensional geometry", "geometry"),
    ("finite geometry", "geometry"),
    ("distance geometry", "geometry"),
    ("quadtree", "geometry"),
    ("minkowski sum", "geometry"),
    ("convexity", "geometry"),
    ("convex optimization", "geometry"),
    ("volume calculation", "geometry"),
    ("heron formula", "geometry"),
    ("law of cosines", "geometry"),
    ("midpoint formula", "geometry"),
    ("pick theorem", "geometry"),
    ("lattice basis reduction", "geometry"),
    ("lll algorithm", "geometry"),
    ("2d grid", "grid"),
    ("toroidal grid", "grid"),
    ("3d grid", "grid"),
    ("grid dp", "grid"),
    ("grundy number", "games"),
    ("misere game", "games"),
    ("partisan game", "games"),
    ("turn based", "games"),
    ("winning strategy", "games"),
    ("winning losing positions", "games"),
    ("zero sum game", "games"),
    ("alpha beta pruning", "games"),
    ("puzzle", "games"),
    ("lights out", "games"),
    ("water jug problem", "games"),
    ("tower of hanoi", "games"),
    ("random walk", "probabilities"),
    ("markov chain", "probabilities"),
    ("coupon collector problem", "probabilities"),
    ("simulated annealing", "probabilities"),
    ("randomized algorithm", "probabilities"),
    ("merge sort", "sortings"),
    ("bucket sort", "sortings"),
    ("selection", "sortings"),
    ("selection sort", "sortings"),
    ("insertion sort", "sortings"),
    ("inversion", "sortings"),
    ("inversion counting", "sortings"),
    ("patience sorting", "sortings"),
    ("sorted array", "sortings"),
    ("comparison", "sortings"),
    ("event processing", "sweep line"),
    ("offline queries", "sweep line"),
    ("cdq divide and conquer", "divide and conquer"),
    ("wqs binary search", "binary search"),
    ("overall binary search", "binary search"),
    ("pruning", "backtracking"),
    ("exact cover", "backtracking"),
    ("dancing links", "backtracking"),
    ("branch and bound", "backtracking"),
    ("stl", "implementation"),
    ("debugging", "implementation"),
    ("formatting", "implementation"),
    ("testing", "implementation"),
    ("error handling", "implementation"),
    ("integer overflow", "implementation"),
    ("date", "implementation"),
    ("direction", "implementation"),
    ("rotation", "implementation"),
    ("iteration", "implementation"),
    ("compression", "implementation"),
    ("deduplication", "implementation"),
    ("normalization", "implementation"),
    ("operations", "implementation"),
    ("pair", "implementation"),
    ("vector", "implementation"),
    ("data types", "implementation"),
    ("boolean", "implementation"),
    ("function", "implementation"),
    ("map", "data structures"),
    ("variable", "implementation"),
    ("value", "implementation"),
    ("modification", "implementation"),
    ("threshold", "implementation"),
    ("zigzag", "implementation"),
    ("two pass", "implementation"),
    ("circular arrangement", "implementation"),
    ("cellular automaton", "implementation"),
    ("fractal", "implementation"),
    ("reconstruction", "implementation"),
    ("simulation", "implementation"),
    ("evaluation", "implementation"),
    ("tracking", "implementation"),
    ("reasoning", "observation"),
    ("strategy", "implementation"),
    ("time", "implementation"),
    ("dependency", "implementation"),
    ("boundary", "implementation"),
    ("indexing", "implementation"),
    ("grouping", "implementation"),
    ("filtering", "implementation"),
    ("hash set", "hashing"),
    ("hashmap", "hashing"),
    ("hash table", "hashing"),
    ("zobrist hashing", "hashing"),
    ("double hashing", "hashing"),
    ("communication", "interactive"),
    ("queries", "data structures"),
    ("query", "data structures"),
    ("ad-hoc", "observation"),
    ("linear programming", "optimization"),
    ("fractional programming", "optimization"),
    ("complexity analysis", "optimization"),
    ("analysis", "optimization"),
    ("determinant", "matrices"),
    ("matrix multiplication", "matrices"),
    ("tutte matrix", "matrices"),
    ("pfaffian", "matrices"),
    ("fwht", "fft"),
    ("divide and conquer fft", "fft"),
    ("divide and conquer ntt", "fft"),
    ("2d fft", "fft"),
    ("bostan mori", "fft"),
    ("lagrange interpolation", "fft"),
    ("interpolation", "fft"),
    ("path", "graphs"),
    ("independent set", "graphs"),
    ("tournament", "graphs"),
    ("subgraph", "graphs"),
    ("maximum spanning tree", "graphs"),
    ("traveling salesman", "dp"),
    ("set", "data structures"),
    ("median", "data structures"),
    ("digit", "number theory"),
    ("finite field", "number theory"),
    ("harmonic series", "math"),
    ("prefix suffix", "prefix sums"),
    ("subarray sum", "prefix sums"),
    ("prefix xor", "prefix sums"),
    ("suffix sum", "prefix sums"),
    ("subarray", "prefix sums"),
    ("2d difference array", "prefix sums"),
    ("expression evaluation", "expression parsing"),
    ("line", "geometry"),
    ("merge", "sortings"),
];

/// A historical Singapore NOI task with its editorial topic index.
#[derive(Debug, Clone, Serialize)]
pub struct NoiProblem {
    pub year: i32,
    pub contest: &'static str,
    pub name: &'static str,
    pub topics: &'static [&'static str],
}

/// Latest edition represented in the historical index.
pub const LATEST_NOI_YEAR: i32 = 2026;

/// Curated historical Singapore NOI problem index (1998–2026).
///
/// The task list comes from the noisg archives; topics capture the main
/// techniques used in published editorial/write-up material. This is kept as
/// a small bundled seed so recommendations work offline and do not depend on
/// scraping the archive on every sync.
pub static HISTORICAL_PROBLEMS: &[NoiProblem] = &[
    NoiProblem {
        year: 1998,
        contest: "Finals",
        name: "Sum",
        topics: &["math", "implementation"],
    },
    NoiProblem {
        year: 1998,
        contest: "Finals",
        name: "Ship",
        topics: &["simulation"],
    },
    NoiProblem {
        year: 1998,
        contest: "Finals",
        name: "Knight",
        topics: &["graphs", "brute force"],
    },
    NoiProblem {
        year: 1999,
        contest: "Finals",
        name: "GCD",
        topics: &["number theory"],
    },
    NoiProblem {
        year: 1999,
        contest: "Finals",
        name: "Tile",
        topics: &["dp"],
    },
    NoiProblem {
        year: 1999,
        contest: "Finals",
        name: "Move",
        topics: &["greedy"],
    },
    NoiProblem {
        year: 1999,
        contest: "Finals",
        name: "Rect",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 1999,
        contest: "Finals",
        name: "Scout",
        topics: &["greedy"],
    },
    NoiProblem {
        year: 2000,
        contest: "Finals",
        name: "Coin",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2000,
        contest: "Finals",
        name: "Image",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2000,
        contest: "Finals",
        name: "Magic",
        topics: &["simulation"],
    },
    NoiProblem {
        year: 2000,
        contest: "Finals",
        name: "Route",
        topics: &["graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2000,
        contest: "Finals",
        name: "Triple",
        topics: &["math"],
    },
    NoiProblem {
        year: 2001,
        contest: "Finals",
        name: "Zeros",
        topics: &["number theory"],
    },
    NoiProblem {
        year: 2001,
        contest: "Finals",
        name: "Max",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2001,
        contest: "Finals",
        name: "Rank",
        topics: &["sortings"],
    },
    NoiProblem {
        year: 2001,
        contest: "Finals",
        name: "Cars",
        topics: &["simulation"],
    },
    NoiProblem {
        year: 2001,
        contest: "Finals",
        name: "Kansas",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2001,
        contest: "Finals",
        name: "Cube",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 2002,
        contest: "Finals",
        name: "Carpet",
        topics: &["geometry", "implementation"],
    },
    NoiProblem {
        year: 2002,
        contest: "Finals",
        name: "Cellular",
        topics: &["graphs", "simulation"],
    },
    NoiProblem {
        year: 2002,
        contest: "Finals",
        name: "ERP",
        topics: &["shortest paths"],
    },
    NoiProblem {
        year: 2002,
        contest: "Finals",
        name: "ID",
        topics: &["strings"],
    },
    NoiProblem {
        year: 2002,
        contest: "Finals",
        name: "Lexical",
        topics: &["dp", "strings"],
    },
    NoiProblem {
        year: 2002,
        contest: "Finals",
        name: "Progress",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2003,
        contest: "Finals",
        name: "Block",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2003,
        contest: "Finals",
        name: "Coin",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2003,
        contest: "Finals",
        name: "Compress",
        topics: &["strings", "data structures"],
    },
    NoiProblem {
        year: 2003,
        contest: "Finals",
        name: "Filter",
        topics: &["implementation"],
    },
    NoiProblem {
        year: 2003,
        contest: "Finals",
        name: "Label",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2003,
        contest: "Finals",
        name: "Triangle",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 2004,
        contest: "Finals",
        name: "Domino",
        topics: &["dp", "bitmasks"],
    },
    NoiProblem {
        year: 2004,
        contest: "Finals",
        name: "Gray",
        topics: &["math", "bitmasks"],
    },
    NoiProblem {
        year: 2004,
        contest: "Finals",
        name: "Lamp",
        topics: &["greedy"],
    },
    NoiProblem {
        year: 2004,
        contest: "Finals",
        name: "RNA",
        topics: &["dp", "strings"],
    },
    NoiProblem {
        year: 2004,
        contest: "Finals",
        name: "Small",
        topics: &["math"],
    },
    NoiProblem {
        year: 2004,
        contest: "Finals",
        name: "Train",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2005,
        contest: "Finals",
        name: "Matrix",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2005,
        contest: "Finals",
        name: "Pair",
        topics: &["data structures"],
    },
    NoiProblem {
        year: 2005,
        contest: "Finals",
        name: "Paths",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2005,
        contest: "Finals",
        name: "Rect",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 2005,
        contest: "Finals",
        name: "Width",
        topics: &["binary search"],
    },
    NoiProblem {
        year: 2005,
        contest: "Finals",
        name: "Word",
        topics: &["strings", "dp"],
    },
    NoiProblem {
        year: 2005,
        contest: "Preliminary",
        name: "Horse",
        topics: &["brute force", "implementation"],
    },
    NoiProblem {
        year: 2005,
        contest: "Preliminary",
        name: "Digits",
        topics: &["math", "implementation"],
    },
    NoiProblem {
        year: 2006,
        contest: "Finals",
        name: "Claws",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2006,
        contest: "Finals",
        name: "Ecasino",
        topics: &["games", "dp"],
    },
    NoiProblem {
        year: 2006,
        contest: "Finals",
        name: "Euclid",
        topics: &["number theory"],
    },
    NoiProblem {
        year: 2006,
        contest: "Finals",
        name: "Fludtown",
        topics: &["graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2006,
        contest: "Finals",
        name: "Genome",
        topics: &["strings"],
    },
    NoiProblem {
        year: 2006,
        contest: "Finals",
        name: "Heng",
        topics: &["math"],
    },
    NoiProblem {
        year: 2006,
        contest: "Preliminary",
        name: "Morton Numbers",
        topics: &["math", "implementation", "bitmasks"],
    },
    NoiProblem {
        year: 2006,
        contest: "Preliminary",
        name: "Sudoku",
        topics: &["backtracking", "brute force"],
    },
    NoiProblem {
        year: 2007,
        contest: "Finals",
        name: "Cipher",
        topics: &["strings"],
    },
    NoiProblem {
        year: 2007,
        contest: "Finals",
        name: "Gift",
        topics: &["greedy"],
    },
    NoiProblem {
        year: 2007,
        contest: "Finals",
        name: "Hole",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 2007,
        contest: "Finals",
        name: "Jawbreak",
        topics: &["data structures"],
    },
    NoiProblem {
        year: 2007,
        contest: "Finals",
        name: "Street",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2007,
        contest: "Finals",
        name: "Rect",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 2008,
        contest: "Finals",
        name: "4Sum",
        topics: &["two pointers", "sortings"],
    },
    NoiProblem {
        year: 2008,
        contest: "Finals",
        name: "Gecko",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2008,
        contest: "Finals",
        name: "Housing",
        topics: &["greedy"],
    },
    NoiProblem {
        year: 2008,
        contest: "Finals",
        name: "LVM",
        topics: &["bitmasks", "simulation"],
    },
    NoiProblem {
        year: 2008,
        contest: "Finals",
        name: "Prime",
        topics: &["number theory"],
    },
    NoiProblem {
        year: 2008,
        contest: "Finals",
        name: "Rank",
        topics: &["sortings"],
    },
    NoiProblem {
        year: 2009,
        contest: "Finals",
        name: "Cipher",
        topics: &["strings"],
    },
    NoiProblem {
        year: 2009,
        contest: "Finals",
        name: "Invest",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2009,
        contest: "Finals",
        name: "Lazycat",
        topics: &["games"],
    },
    NoiProblem {
        year: 2009,
        contest: "Finals",
        name: "Xmas",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2010,
        contest: "Finals",
        name: "BestP",
        topics: &["data structures"],
    },
    NoiProblem {
        year: 2010,
        contest: "Finals",
        name: "Card",
        topics: &["combinatorics"],
    },
    NoiProblem {
        year: 2010,
        contest: "Finals",
        name: "PKMatch",
        topics: &["graph matchings"],
    },
    NoiProblem {
        year: 2010,
        contest: "Finals",
        name: "Sail",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 2010,
        contest: "Finals",
        name: "Weather",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2011,
        contest: "Finals",
        name: "Paint",
        topics: &["data structures"],
    },
    NoiProblem {
        year: 2011,
        contest: "Finals",
        name: "Change",
        topics: &["binary search"],
    },
    NoiProblem {
        year: 2011,
        contest: "Finals",
        name: "Sequence",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2011,
        contest: "Finals",
        name: "Tour",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2011,
        contest: "Finals",
        name: "Tutor",
        topics: &["greedy"],
    },
    NoiProblem {
        year: 2012,
        contest: "Finals",
        name: "Forensic",
        topics: &["strings"],
    },
    NoiProblem {
        year: 2012,
        contest: "Finals",
        name: "Modsum",
        topics: &["number theory"],
    },
    NoiProblem {
        year: 2012,
        contest: "Finals",
        name: "Pancake",
        topics: &["sortings", "constructive algorithms"],
    },
    NoiProblem {
        year: 2012,
        contest: "Finals",
        name: "Walking",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2013,
        contest: "Finals",
        name: "Diesel",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2013,
        contest: "Finals",
        name: "Ferries",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2013,
        contest: "Finals",
        name: "Global Warming",
        topics: &["data structures"],
    },
    NoiProblem {
        year: 2014,
        contest: "Finals",
        name: "Cats",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2014,
        contest: "Finals",
        name: "Obelisk",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 2014,
        contest: "Finals",
        name: "Orchard",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2014,
        contest: "Finals",
        name: "Sightseeing",
        topics: &["graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2015,
        contest: "Finals",
        name: "Bananafarm",
        topics: &["graphs", "dp"],
    },
    NoiProblem {
        year: 2015,
        contest: "Finals",
        name: "Radioactive",
        topics: &["binary search", "greedy"],
    },
    NoiProblem {
        year: 2015,
        contest: "Finals",
        name: "Askonegetonefree",
        topics: &["dp", "combinatorics"],
    },
    NoiProblem {
        year: 2015,
        contest: "Finals",
        name: "Sudoku",
        topics: &["backtracking", "brute force"],
    },
    NoiProblem {
        year: 2016,
        contest: "Finals",
        name: "Fabric",
        topics: &["strings", "data structures"],
    },
    NoiProblem {
        year: 2016,
        contest: "Finals",
        name: "Lunchbox",
        topics: &["combinatorics", "greedy"],
    },
    NoiProblem {
        year: 2016,
        contest: "Finals",
        name: "Pandaski",
        topics: &["simulation", "implementation"],
    },
    NoiProblem {
        year: 2016,
        contest: "Finals",
        name: "Rockclimbing",
        topics: &["graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2016,
        contest: "Finals",
        name: "Unluckyfloors",
        topics: &["math", "number theory"],
    },
    NoiProblem {
        year: 2017,
        contest: "Finals",
        name: "Bestplace",
        topics: &["binary search", "greedy"],
    },
    NoiProblem {
        year: 2017,
        contest: "Finals",
        name: "Hotspot",
        topics: &["graphs", "greedy"],
    },
    NoiProblem {
        year: 2017,
        contest: "Finals",
        name: "Pokemonmaster",
        topics: &["graphs", "dp"],
    },
    NoiProblem {
        year: 2017,
        contest: "Finals",
        name: "RMQ",
        topics: &["data structures", "trees"],
    },
    NoiProblem {
        year: 2017,
        contest: "Finals",
        name: "Roadsideadverts",
        topics: &["graphs", "greedy"],
    },
    NoiProblem {
        year: 2018,
        contest: "Finals",
        name: "City Mapping",
        topics: &["interactive", "binary search", "trees"],
    },
    NoiProblem {
        year: 2018,
        contest: "Finals",
        name: "Collecting Mushrooms",
        topics: &["interactive", "binary search"],
    },
    NoiProblem {
        year: 2018,
        contest: "Finals",
        name: "Journey",
        topics: &["graphs", "data structures"],
    },
    NoiProblem {
        year: 2018,
        contest: "Finals",
        name: "Lightning Rod",
        topics: &["geometry", "data structures"],
    },
    NoiProblem {
        year: 2018,
        contest: "Finals",
        name: "Safety",
        topics: &["binary search", "implementation"],
    },
    NoiProblem {
        year: 2018,
        contest: "Preliminary Practice",
        name: "Hello",
        topics: &["implementation"],
    },
    NoiProblem {
        year: 2018,
        contest: "Preliminary Practice",
        name: "Sort",
        topics: &["sortings", "implementation"],
    },
    NoiProblem {
        year: 2018,
        contest: "Preliminary",
        name: "Snail",
        topics: &["simulation", "math"],
    },
    NoiProblem {
        year: 2018,
        contest: "Preliminary",
        name: "Knapsack",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2018,
        contest: "Preliminary",
        name: "Island",
        topics: &["graphs", "trees"],
    },
    NoiProblem {
        year: 2018,
        contest: "Practice",
        name: "Hello",
        topics: &["implementation"],
    },
    NoiProblem {
        year: 2018,
        contest: "Practice",
        name: "Sum",
        topics: &["implementation", "math"],
    },
    NoiProblem {
        year: 2018,
        contest: "Practice",
        name: "Sorting",
        topics: &["sortings", "implementation"],
    },
    NoiProblem {
        year: 2019,
        contest: "Finals",
        name: "Feast",
        topics: &["greedy", "sortings"],
    },
    NoiProblem {
        year: 2019,
        contest: "Finals",
        name: "Lasers",
        topics: &["geometry", "binary search", "data structures"],
    },
    NoiProblem {
        year: 2019,
        contest: "Finals",
        name: "Pilot",
        topics: &["data structures", "two pointers"],
    },
    NoiProblem {
        year: 2019,
        contest: "Finals",
        name: "Rigged Roads",
        topics: &["graphs", "dsu", "trees"],
    },
    NoiProblem {
        year: 2019,
        contest: "Finals",
        name: "Shuffle",
        topics: &["data structures", "trees"],
    },
    NoiProblem {
        year: 2019,
        contest: "Preliminary",
        name: "Palindromic FizzBuzz",
        topics: &["strings", "math", "implementation"],
    },
    NoiProblem {
        year: 2019,
        contest: "Preliminary",
        name: "Lost Array",
        topics: &["constructive algorithms", "greedy", "data structures"],
    },
    NoiProblem {
        year: 2019,
        contest: "Preliminary",
        name: "Experimental Charges",
        topics: &["graphs", "dsu", "data structures"],
    },
    NoiProblem {
        year: 2019,
        contest: "Preliminary",
        name: "Square or Rectangle?",
        topics: &["interactive", "geometry", "binary search"],
    },
    NoiProblem {
        year: 2020,
        contest: "Qualification",
        name: "Crypto",
        topics: &["strings", "math"],
    },
    NoiProblem {
        year: 2020,
        contest: "Qualification",
        name: "Firefighting",
        topics: &["graphs", "greedy"],
    },
    NoiProblem {
        year: 2020,
        contest: "Qualification",
        name: "Fuelstation",
        topics: &["graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2020,
        contest: "Qualification",
        name: "Relaymarathon",
        topics: &["graphs", "dp"],
    },
    NoiProblem {
        year: 2020,
        contest: "Preliminary",
        name: "Mountains",
        topics: &["data structures", "two pointers"],
    },
    NoiProblem {
        year: 2020,
        contest: "Preliminary",
        name: "Solarstorm",
        topics: &["graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2020,
        contest: "Preliminary",
        name: "Visiting Singapore",
        topics: &["dp", "greedy"],
    },
    NoiProblem {
        year: 2020,
        contest: "Finals",
        name: "Aesthetic",
        topics: &["strings", "greedy"],
    },
    NoiProblem {
        year: 2020,
        contest: "Finals",
        name: "Arcade",
        topics: &["dp", "games"],
    },
    NoiProblem {
        year: 2020,
        contest: "Finals",
        name: "Discharging",
        topics: &["data structures", "dp"],
    },
    NoiProblem {
        year: 2020,
        contest: "Finals",
        name: "Labels",
        topics: &["trees", "data structures"],
    },
    NoiProblem {
        year: 2020,
        contest: "Finals",
        name: "Progression",
        topics: &["dp", "combinatorics"],
    },
    NoiProblem {
        year: 2021,
        contest: "Qualification",
        name: "Competition",
        topics: &["greedy", "binary search"],
    },
    NoiProblem {
        year: 2021,
        contest: "Qualification",
        name: "Departure",
        topics: &["graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2021,
        contest: "Qualification",
        name: "Truck",
        topics: &["data structures", "greedy"],
    },
    NoiProblem {
        year: 2021,
        contest: "Finals",
        name: "Archaeologist",
        topics: &["strings", "data structures"],
    },
    NoiProblem {
        year: 2021,
        contest: "Finals",
        name: "Fraud",
        topics: &["graphs", "trees"],
    },
    NoiProblem {
        year: 2021,
        contest: "Finals",
        name: "Password",
        topics: &["dp", "combinatorics"],
    },
    NoiProblem {
        year: 2021,
        contest: "Finals",
        name: "Pond",
        topics: &["data structures", "geometry"],
    },
    NoiProblem {
        year: 2021,
        contest: "Finals",
        name: "Tiles",
        topics: &["dp", "combinatorics"],
    },
    NoiProblem {
        year: 2022,
        contest: "Qualification",
        name: "Dragonfly",
        topics: &["interactive", "graphs"],
    },
    NoiProblem {
        year: 2022,
        contest: "Qualification",
        name: "Lboard",
        topics: &["dp", "data structures"],
    },
    NoiProblem {
        year: 2022,
        contest: "Qualification",
        name: "Treecutting",
        topics: &["trees", "dp"],
    },
    NoiProblem {
        year: 2022,
        contest: "Finals",
        name: "Voting City",
        topics: &["graphs", "shortest paths", "dp"],
    },
    NoiProblem {
        year: 2022,
        contest: "Finals",
        name: "Gym Badges",
        topics: &["greedy", "sortings"],
    },
    NoiProblem {
        year: 2022,
        contest: "Finals",
        name: "Towers",
        topics: &["data structures", "geometry"],
    },
    NoiProblem {
        year: 2022,
        contest: "Finals",
        name: "Grapevine",
        topics: &["trees", "data structures"],
    },
    NoiProblem {
        year: 2022,
        contest: "Finals",
        name: "Fruits",
        topics: &["dp", "combinatorics"],
    },
    NoiProblem {
        year: 2023,
        contest: "Qualification",
        name: "Area",
        topics: &["geometry"],
    },
    NoiProblem {
        year: 2023,
        contest: "Qualification",
        name: "Swords",
        topics: &["greedy"],
    },
    NoiProblem {
        year: 2023,
        contest: "Qualification",
        name: "Dolls",
        topics: &["dp"],
    },
    NoiProblem {
        year: 2023,
        contest: "Qualification",
        name: "Burgers",
        topics: &["math", "combinatorics"],
    },
    NoiProblem {
        year: 2023,
        contest: "Qualification",
        name: "Network",
        topics: &["graphs"],
    },
    NoiProblem {
        year: 2023,
        contest: "Finals",
        name: "Topical",
        topics: &["greedy", "sortings", "implementation"],
    },
    NoiProblem {
        year: 2023,
        contest: "Finals",
        name: "Inspections",
        topics: &["data structures"],
    },
    NoiProblem {
        year: 2023,
        contest: "Finals",
        name: "Airplane",
        topics: &["graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2023,
        contest: "Finals",
        name: "Curtains",
        topics: &["divide and conquer", "data structures", "binary search"],
    },
    NoiProblem {
        year: 2023,
        contest: "Finals",
        name: "Toxic",
        topics: &["interactive", "bitmasks", "combinatorics"],
    },
    NoiProblem {
        year: 2024,
        contest: "Preliminary",
        name: "Tourist",
        topics: &["implementation", "greedy", "math"],
    },
    NoiProblem {
        year: 2024,
        contest: "Preliminary",
        name: "Party",
        topics: &["greedy", "sortings"],
    },
    NoiProblem {
        year: 2024,
        contest: "Preliminary",
        name: "School Photo",
        topics: &["sortings", "binary search", "two pointers"],
    },
    NoiProblem {
        year: 2024,
        contest: "Preliminary",
        name: "Amusement Park",
        topics: &["simulation", "data structures"],
    },
    NoiProblem {
        year: 2024,
        contest: "Preliminary",
        name: "Explosives",
        topics: &["greedy", "prefix sums"],
    },
    NoiProblem {
        year: 2024,
        contest: "Finals",
        name: "Problem Setter",
        topics: &["sortings", "binary search", "greedy"],
    },
    NoiProblem {
        year: 2024,
        contest: "Finals",
        name: "Shops",
        topics: &["graphs", "greedy", "constructive algorithms"],
    },
    NoiProblem {
        year: 2024,
        contest: "Finals",
        name: "Toxic Gene 2",
        topics: &["interactive", "observation", "combinatorics"],
    },
    NoiProblem {
        year: 2024,
        contest: "Finals",
        name: "Coin",
        topics: &["graphs", "sortings", "binary search"],
    },
    NoiProblem {
        year: 2024,
        contest: "Finals",
        name: "Field",
        topics: &["graphs", "shortest paths", "grid"],
    },
    NoiProblem {
        year: 2025,
        contest: "Preliminary",
        name: "Train Or Bus",
        topics: &["greedy", "binary search"],
    },
    NoiProblem {
        year: 2025,
        contest: "Preliminary",
        name: "Ducks And Buttons",
        topics: &["simulation", "implementation"],
    },
    NoiProblem {
        year: 2025,
        contest: "Preliminary",
        name: "Snacks",
        topics: &["greedy", "sortings"],
    },
    NoiProblem {
        year: 2025,
        contest: "Preliminary",
        name: "Itinerary",
        topics: &["graphs", "dp"],
    },
    NoiProblem {
        year: 2025,
        contest: "Preliminary",
        name: "Lasers 2",
        topics: &["geometry", "binary search"],
    },
    NoiProblem {
        year: 2025,
        contest: "Finals",
        name: "Monsters",
        topics: &["sortings", "greedy", "dp"],
    },
    NoiProblem {
        year: 2025,
        contest: "Finals",
        name: "Thumper",
        topics: &["simulation", "implementation"],
    },
    NoiProblem {
        year: 2025,
        contest: "Finals",
        name: "Reachability",
        topics: &["graphs", "trees", "dp"],
    },
    NoiProblem {
        year: 2025,
        contest: "Finals",
        name: "Robots",
        topics: &["simulation", "grid", "greedy"],
    },
    NoiProblem {
        year: 2025,
        contest: "Finals",
        name: "Flooding",
        topics: &["grid", "data structures", "graphs"],
    },
    NoiProblem {
        year: 2026,
        contest: "Preliminary",
        name: "Digits",
        topics: &["dp", "graphs", "shortest paths"],
    },
    NoiProblem {
        year: 2026,
        contest: "Preliminary",
        name: "Area 2",
        topics: &["sortings", "math", "implementation"],
    },
    NoiProblem {
        year: 2026,
        contest: "Preliminary",
        name: "Hungry Cats",
        topics: &["greedy", "sortings", "observation"],
    },
    NoiProblem {
        year: 2026,
        contest: "Preliminary",
        name: "Mushroom Ring",
        topics: &["graphs", "data structures"],
    },
    NoiProblem {
        year: 2026,
        contest: "Finals",
        name: "Monkeys",
        topics: &["math", "observation", "combinatorics"],
    },
    NoiProblem {
        year: 2026,
        contest: "Finals",
        name: "Famished Cats",
        topics: &["greedy", "prefix sums", "data structures"],
    },
    NoiProblem {
        year: 2026,
        contest: "Finals",
        name: "3 Raptors",
        topics: &["two pointers", "prefix sums", "brute force"],
    },
    NoiProblem {
        year: 2026,
        contest: "Finals",
        name: "Gemstones",
        topics: &["strings", "data structures", "two pointers"],
    },
    NoiProblem {
        year: 2026,
        contest: "Finals",
        name: "Lemon",
        topics: &["interactive", "games", "observation"],
    },
    NoiProblem {
        year: 2026,
        contest: "Preliminary",
        name: "Airplane 2",
        topics: &["binary search", "greedy", "sortings"],
    },
    NoiProblem {
        year: 2026,
        contest: "Practice",
        name: "Digits Communication",
        topics: &["interactive", "strings", "observation"],
    },
];

fn history_weights() -> &'static HashMap<String, f64> {
    static WEIGHTS: OnceLock<HashMap<String, f64>> = OnceLock::new();
    WEIGHTS.get_or_init(|| {
        let mut raw: HashMap<String, f64> = HashMap::new();
        for problem in HISTORICAL_PROBLEMS {
            let age = (LATEST_NOI_YEAR - problem.year).max(0) as i32;
            let recency = 0.92_f64.powi(age);
            for topic in problem.topics {
                *raw.entry(canonical_topic(topic)).or_insert(0.0) += recency;
            }
        }
        let max = raw.values().copied().fold(0.0_f64, f64::max).max(1.0);
        raw.into_iter()
            .map(|(topic, weight)| (topic, (weight / max).clamp(0.0, 1.0)))
            .collect()
    })
}

fn history_weight_canonical(key: &str) -> f64 {
    if key == "dfs and similar" {
        // Codeforces' native umbrella tag maps naturally onto graph tasks.
        return history_weights().get("graphs").copied().unwrap_or(0.0) * 0.85;
    }
    history_weights().get(key).copied().unwrap_or(0.0)
}

/// Normalised frequency weight of a topic in historical Singapore NOI tasks.
pub fn history_weight(tag: &str) -> f64 {
    history_weight_canonical(&canonical_topic(tag))
}

fn syllabus_weights() -> &'static HashMap<String, f64> {
    static WEIGHTS: OnceLock<HashMap<String, f64>> = OnceLock::new();
    WEIGHTS.get_or_init(|| {
        let mut out = HashMap::new();
        for topic in SYLLABUS_TOPICS {
            let key = canonical_topic(topic.topic);
            let weight = topic.status.weight();
            out.entry(key)
                .and_modify(|current: &mut f64| *current = current.max(weight))
                .or_insert(weight);
        }
        out
    })
}

/// Normalised IOI Syllabus relevance for a topic.
pub fn syllabus_weight(tag: &str) -> f64 {
    let key = canonical_topic(tag);
    syllabus_weights().get(&key).copied().unwrap_or(0.0)
}

fn topic_priority_canonical(key: &str) -> f64 {
    let history = history_weight_canonical(key);
    let syllabus = syllabus_weights().get(key).copied().unwrap_or(0.0);
    if history == 0.0 && syllabus == 0.0 {
        return 0.15;
    }
    (0.65 * history + 0.35 * syllabus).clamp(0.0, 1.0)
}

/// Combined Singapore NOI priority for a topic, in `0..=1`.
///
/// Historical NOI recurrence is the stronger signal; the official IOI
/// Syllabus category supplies the second component and de-prioritises topics
/// explicitly outside the syllabus (FFT, matrices, suffix structures, ...).
pub fn topic_priority(tag: &str) -> f64 {
    topic_priority_canonical(&canonical_topic(tag))
}

/// Return the highest-priority canonical topic among a problem's tags.
pub fn best_topic(tags: &[String]) -> Option<(String, f64)> {
    tags.iter()
        .map(|tag| {
            let canonical = canonical_topic(tag);
            let priority = topic_priority_canonical(&canonical);
            (canonical, priority)
        })
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
}

/// Overall Singapore NOI relevance of a problem, in `0..=1`.
///
/// The primary topic dominates, with a smaller bonus when a second topic is
/// also strongly relevant (a graph + DP + shortest-path task is more NOI-like
/// than a task carrying one relevant tag plus unrelated noise).
pub fn relevance(tags: &[String]) -> f64 {
    let canonical = canonical_tags(tags);
    relevance_canonical(&canonical)
}

/// Like [`relevance`] for tags already passed through [`canonical_tags`].
/// Avoids re-normalising and re-allocating every tag during scoring.
pub fn relevance_canonical(tags: &[String]) -> f64 {
    if tags.is_empty() {
        return 0.0;
    }
    let mut best = 0.0_f64;
    let mut second = 0.0_f64;
    for tag in tags {
        let priority = topic_priority_canonical(tag);
        if priority >= best {
            second = best;
            best = priority;
        } else if priority > second {
            second = priority;
        }
    }
    (0.75 * best + 0.25 * second).clamp(0.0, 1.0)
}

/// Historical NOI tasks sharing at least one canonical topic with `tags`,
/// most recent first.
pub fn matching_problems(tags: &[String]) -> Vec<&'static NoiProblem> {
    let wanted: Vec<String> = tags.iter().map(|tag| canonical_topic(tag)).collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let mut matches: Vec<&'static NoiProblem> = HISTORICAL_PROBLEMS
        .iter()
        .filter(|problem| {
            problem
                .topics
                .iter()
                .any(|topic| wanted.contains(&canonical_topic(topic)))
        })
        .collect();
    matches.sort_by(|a, b| b.year.cmp(&a.year));
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_syllabus_topics_are_classified() {
        assert_eq!(syllabus_weight("dp"), 0.85);
        assert_eq!(syllabus_weight("math"), 0.55);
        assert_eq!(syllabus_weight("fft"), 0.10);
    }

    #[test]
    fn canonicalises_atcoder_ai_tags_and_codeforces_tags() {
        assert_eq!(canonical_topic("Graph Theory"), "graphs");
        assert_eq!(canonical_topic("shortest path"), "shortest paths");
        assert_eq!(canonical_topic("segment tree"), "data structures");
        assert_eq!(canonical_topic("prefix sum"), "prefix sums");
        assert_eq!(canonical_topic("dp"), "dp");
        assert_eq!(canonical_topic("  Sliding   Window "), "two pointers");
    }

    #[test]
    fn tag_matching_is_alias_aware() {
        assert!(tag_matches("graph theory", "graphs"));
        assert!(tag_matches("binary indexed tree", "data structures"));
        assert!(!tag_matches("dp", "graphs"));
    }

    #[test]
    fn canonical_tags_deduplicates_aliases() {
        let tags = vec![
            "Segment Tree".to_string(),
            "binary indexed tree".to_string(),
            "DP".to_string(),
            "graph theory".to_string(),
        ];
        assert_eq!(
            canonical_tags(&tags),
            vec!["data structures", "dp", "graphs"]
        );
    }

    #[test]
    fn historical_noi_core_topics_outrank_excluded_topics() {
        assert!(topic_priority("dp") > 0.7);
        assert!(topic_priority("graphs") > 0.6);
        assert!(topic_priority("dp") > topic_priority("fft"));
        assert!(history_weight("dp") >= history_weight("fft"));
    }

    #[test]
    fn relevance_rewards_multiple_relevant_topics() {
        let single = relevance(&["dp".to_string()]);
        let multi = relevance(&["dp".to_string(), "graphs".to_string()]);
        let low = relevance(&["fft".to_string()]);
        assert!(single > low);
        assert!(multi >= single);
    }

    #[test]
    fn historical_index_contains_recent_singapore_noi_tasks() {
        assert!(
            HISTORICAL_PROBLEMS
                .iter()
                .any(|p| p.year == 2022 && p.name == "Voting City")
        );
        assert!(
            HISTORICAL_PROBLEMS
                .iter()
                .any(|p| p.year == 2026 && p.name == "Gemstones")
        );
        assert!(!matching_problems(&["dp".to_string()]).is_empty());
    }
}
