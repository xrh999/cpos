use std::time::Instant;
use cpos::data::cache::Cache;
use cpos::data::models::Platform;
use cpos::engine::practice::{self, Mode, PracticeIndex, PracticeQuery};

fn main() {
    let t0 = Instant::now();
    let cache = Cache::open().unwrap();
    let mut problems = cache.get_problems(Platform::Codeforces).unwrap();
    problems.extend(cache.get_problems(Platform::Cses).unwrap());
    problems.extend(cache.get_problems(Platform::AtCoder).unwrap());
    let submissions = cache.get_all_submissions().unwrap();
    let mut contests = cache.get_contests(Platform::Codeforces).unwrap();
    contests.extend(cache.get_contests(Platform::AtCoder).unwrap());
    let official = cache.get_rating_history(Platform::Codeforces).unwrap().last().map(|r| r.new_rating);
    let atcoder = cache.get_rating_history(Platform::AtCoder).unwrap().last().map(|r| r.new_rating);
    println!("load {}: problems={} subs={} contests={} official={:?} atcoder={:?}", t0.elapsed().as_millis(), problems.len(), submissions.len(), contests.len(), official, atcoder);
    let t = Instant::now();
    let index = PracticeIndex::build(&problems, &submissions, &contests, official);
    println!("index build: {} ms", t.elapsed().as_millis());
    for mode in Mode::ALL {
        let query = PracticeQuery { mode, atcoder_rating: atcoder, goal: Some(1900), difficulty_offset: 100, ..Default::default() };
        let t = Instant::now();
        let report = index.report(&problems, &submissions, &query);
        println!("index {:?}: {} ms, recs={}", mode, t.elapsed().as_millis(), report.recs.len());
    }
    for mode in Mode::ALL {
        let query = PracticeQuery { mode, atcoder_rating: atcoder, goal: Some(1900), difficulty_offset: 100, ..Default::default() };
        let t = Instant::now();
        let report = practice::build_report(&problems, &submissions, &contests, official, &query);
        println!("fresh {:?}: {} ms, recs={}", mode, t.elapsed().as_millis(), report.recs.len());
    }
    let query = PracticeQuery { mode: Mode::Auto, atcoder_rating: atcoder, goal: Some(1900), difficulty_offset: 100, noi_weighted: false, ..Default::default() };
    let t = Instant::now();
    let report = index.report(&problems, &submissions, &query);
    println!("index Auto-no-noi: {} ms, recs={}", t.elapsed().as_millis(), report.recs.len());
}
