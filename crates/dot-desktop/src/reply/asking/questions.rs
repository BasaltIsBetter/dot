use std::sync::mpsc;

use dot_api::{Answers, Cancellation, Questions};

use crate::reply::asking::{Asker, Asking, waited};
use crate::reply::awake::Wakefulness;
use crate::reply::{News, ReplyNews};

impl Asking {
    pub(crate) fn answer_questions(&self, answers: Answers) -> bool {
        let waiting = self.shared().questioned.take();
        waiting.is_some_and(|waiting| waiting.send(answers).is_ok())
    }
}

impl<W: Wakefulness> Asker<'_, W> {
    pub(super) fn wait_for_answers(
        &self,
        questions: &Questions,
        cancellation: &Cancellation,
    ) -> Answers {
        if cancellation.is_cancelled() {
            return Answers::Closed;
        }
        let (sender, answers) = mpsc::channel();
        self.asking.shared().questioned = Some(sender);

        self.vigil.rest_while(|| {
            (self.deliver)(ReplyNews {
                id: self.id,
                news: News::Questioned(questions.clone()),
            });
            waited(&answers, cancellation, Answers::Closed)
        })
    }
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/reply/asking/questions.rs"]
mod tests;
