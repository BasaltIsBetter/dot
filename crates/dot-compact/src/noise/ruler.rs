const RULERS: [char; 3] = ['─', '━', '═'];
const LONGEST_KEPT: usize = 3;
const LENGTHENED: [&str; 3] = ["────", "━━━━", "════"];

pub(crate) fn shorten(text: &str) -> Option<String> {
    let mut next = LENGTHENED.map(|lengthened| text.find(lengthened));
    let mut shorter: Option<String> = None;
    let mut copied = 0;

    while let Some((index, start)) = earliest(&next) {
        let ruler = RULERS[index];
        let kept_end = start + LONGEST_KEPT * ruler.len_utf8();
        let run_end = text[kept_end..]
            .find(|drawn| drawn != ruler)
            .map_or(text.len(), |after| kept_end + after);
        let shorter = shorter.get_or_insert_with(|| String::with_capacity(text.len()));
        shorter.push_str(&text[copied..kept_end]);
        copied = run_end;
        next[index] = text[copied..]
            .find(LENGTHENED[index])
            .map(|after| copied + after);
    }

    let mut shorter = shorter?;
    shorter.push_str(&text[copied..]);
    Some(shorter)
}

fn earliest(next: &[Option<usize>; 3]) -> Option<(usize, usize)> {
    next.iter()
        .enumerate()
        .filter_map(|(index, start)| start.map(|start| (index, start)))
        .min_by_key(|&(_, start)| start)
}

#[cfg(test)]
#[path = "../../../../tests/dot-compact/noise/ruler.rs"]
mod tests;
