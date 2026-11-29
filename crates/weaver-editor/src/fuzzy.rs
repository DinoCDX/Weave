#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FuzzyMatch {
    pub score: i32,
    pub positions: Vec<usize>,
}

fn is_word_start(chars: &[char], index: usize) -> bool {
    index == 0 || !chars[index - 1].is_alphanumeric()
}

pub fn fuzzy_match(query: &str, candidate: &str) -> Option<FuzzyMatch> {
    let query: Vec<char> = query.trim().to_lowercase().chars().collect();
    let text: Vec<char> = candidate.chars().collect();
    let lowered: Vec<char> = candidate.to_lowercase().chars().collect();
    if query.is_empty() {
        return Some(FuzzyMatch {
            score: 0,
            positions: Vec::new(),
        });
    }
    let mut positions = Vec::with_capacity(query.len());
    let mut score = 0;
    let mut cursor = 0;
    let mut previous: Option<usize> = None;
    for &wanted in &query {
        let found = (cursor..lowered.len()).find(|&i| lowered[i] == wanted)?;
        score += 10;
        if is_word_start(&text, found) {
            score += 15;
        }
        match previous {
            Some(prev) if found == prev + 1 => score += 8,
            Some(prev) => score -= (found - prev - 1) as i32,
            None => score -= found as i32,
        }
        positions.push(found);
        previous = Some(found);
        cursor = found + 1;
    }
    score -= (text.len() / 16) as i32;
    Some(FuzzyMatch { score, positions })
}

pub fn rank(query: &str, candidates: &[String]) -> Vec<(usize, i32)> {
    let mut ranked: Vec<(usize, i32, usize)> = candidates
        .iter()
        .enumerate()
        .filter_map(|(i, c)| fuzzy_match(query, c).map(|m| (i, m.score, c.chars().count())))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
    ranked.into_iter().map(|(i, s, _)| (i, s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_characters_must_appear_in_order() {
        assert!(fuzzy_match("ab", "ba").is_none());
        assert!(fuzzy_match("ba", "ba").is_some());
        assert!(fuzzy_match("doo", "door_controller").is_some());
        assert!(fuzzy_match("zz", "door").is_none());
    }

    #[test]
    fn matching_is_case_insensitive() {
        assert!(fuzzy_match("DOOR", "door").is_some());
        assert!(fuzzy_match("door", "DoorScript").is_some());
    }

    #[test]
    fn an_empty_query_matches_everything() {
        assert_eq!(fuzzy_match("", "anything").map(|m| m.score), Some(0));
        assert_eq!(fuzzy_match("   ", "x").map(|m| m.score), Some(0));
    }

    #[test]
    fn consecutive_and_word_start_matches_rank_higher() {
        let consecutive = fuzzy_match("door", "door").expect("matches").score;
        let scattered = fuzzy_match("door", "dxoxoxr").expect("matches").score;
        assert!(consecutive > scattered);
        let word_start = fuzzy_match("ct", "a_ct").expect("matches").score;
        let buried = fuzzy_match("ct", "xxct").expect("matches").score;
        assert!(word_start > buried);
    }

    #[test]
    fn the_positions_point_at_the_matched_characters() {
        let m = fuzzy_match("ps", "player_script").expect("matches");
        assert_eq!(m.positions, vec![0, 7]);
    }

    #[test]
    fn ranking_puts_the_best_match_first_and_drops_non_matches() {
        let names = vec![
            "scene_hall".to_owned(),
            "door".to_owned(),
            "doorway".to_owned(),
            "window".to_owned(),
        ];
        let ranked = rank("door", &names);
        let order: Vec<&str> = ranked.iter().map(|(i, _)| names[*i].as_str()).collect();
        assert_eq!(order, vec!["door", "doorway"]);
        assert!(rank("zzz", &names).is_empty());
    }
}
