use super::{Answer, Candidate, Effective, encode, report};

pub fn choices(
    answer: &Answer,
    candidates: &[Candidate],
    listed: &[(usize, Effective)],
) -> Option<Vec<usize>> {
    let mut result = Vec::new();
    for path in &answer.choices {
        let Some(index) = listed
            .iter()
            .map(|l| l.0)
            .find(|&i| candidates[i].path == *path)
        else {
            eprintln!(
                "janise: agent chose {}, not an eligible candidate; using deterministic choice",
                encode(path)
            );
            return None;
        };
        if !result.contains(&index) {
            result.push(index);
        }
    }
    report::decision(answer);
    Some(result)
}
