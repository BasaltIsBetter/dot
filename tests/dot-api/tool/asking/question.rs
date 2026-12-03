use super::*;

fn library() -> Question {
    Question {
        header: "Library".to_owned(),
        text: "Which library should we use?".to_owned(),
        details: String::new(),
        choices: ["chrono", "time", "jiff"]
            .into_iter()
            .map(|label| Choice {
                label: label.to_owned(),
                ..Choice::default()
            })
            .collect(),
        several: true,
    }
}

#[test]
fn shows_the_labels_picked_in_the_order_of_the_choices() {
    let answer = Answer {
        picked: vec![2, 0],
        own: String::new(),
    };

    let answered = library().answered(&answer);

    assert_eq!(answered.header, "Library");
    assert_eq!(answered.picked, ["chrono", "jiff"]);
    assert_eq!(answered.own, "");
}

#[test]
fn keeps_the_user_s_own_words() {
    let answer = Answer {
        picked: vec![1],
        own: "whichever is lighter".to_owned(),
    };

    let answered = library().answered(&answer);

    assert_eq!(answered.picked, ["time"]);
    assert_eq!(answered.own, "whichever is lighter");
}

#[test]
fn leaves_out_a_place_that_names_no_choice() {
    let answer = Answer {
        picked: vec![1, 3, usize::MAX],
        own: String::new(),
    };

    assert_eq!(library().answered(&answer).picked, ["time"]);
}

#[test]
fn answers_nothing_when_nothing_was_picked_or_written() {
    let answered = library().answered(&Answer::default());

    assert_eq!(answered.picked, Vec::<String>::new());
    assert_eq!(answered.own, "");
}
