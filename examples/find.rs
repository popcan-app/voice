use std::collections::HashMap;

fn main() {
    let mut args = std::env::args().skip(1);
    let corpus = std::fs::read(args.next().expect("a file: language to sentences")).expect("read");
    let corpus: HashMap<String, Vec<Vec<String>>> = serde_json::from_slice(&corpus).expect("json");
    let installed: Vec<String> = args.next().expect("installed languages").split(',').map(String::from).collect();
    let (mut good, mut all) = (0, 0);
    for l in &installed {
        let mut wrong = Vec::new();
        for s in corpus.get(l).into_iter().flatten().filter_map(|s| s.first()) {
            all += 1;
            match speak::language::find(s, &installed, &[]) {
                Some(f) if f == *l => good += 1,
                f => wrong.push(f.unwrap_or_default()),
            }
        }
        if !wrong.is_empty() {
            println!("{l}: {}", wrong.join(" "));
        }
    }
    println!("{good} of {all}");
}
