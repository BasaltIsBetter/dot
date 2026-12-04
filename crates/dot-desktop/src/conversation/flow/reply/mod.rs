mod agent;
mod answered;
mod code;
mod pace;
mod tool;

use std::time::Instant;

use dot_api::{
    AnsweredQuestion, Answers, Permission, Prompt, Questions, ReplyEvent, Text, ToolEnd, ToolKind,
    Translator,
};
use winit::keyboard::{Key, ModifiersState};

use crate::conversation::flow::Conversation;
use crate::conversation::flow::inquiry::Inquiry;
use crate::conversation::flow::question::Question;
use crate::conversation::flow::reply::code::change_of;
use crate::conversation::flow::reply::tool::{Summed, aside, result, started};

pub(in crate::conversation) use self::agent::{name_of, summary};
pub(in crate::conversation::flow) use self::code::Words;

pub(crate) use self::pace::Pacer;
use crate::reply::Answer;
use crate::status_bar::token_count;

use dot_transcript::Kind;

impl Conversation {
    pub(crate) fn hear(&mut self, event: ReplyEvent, now: Instant, translator: &impl Translator) {
        match &event {
            ReplyEvent::Thinking(piece) | ReplyEvent::Text(piece) => {
                self.instrument.hear(piece.chars().count(), now);
            }
            ReplyEvent::Unshown(characters) => {
                let characters = usize::try_from(*characters).unwrap_or(usize::MAX);
                self.instrument.hear(characters, now);
                return;
            }
            ReplyEvent::Counted(tokens) => {
                self.instrument.count(*tokens, now);
                return;
            }
            _ => {}
        }
        self.count_agent(&event, now);
        if let Some(event) = self.hold(event) {
            self.pace_in(event, now, translator);
        }
    }

    pub(super) fn apply(&mut self, event: ReplyEvent, now: Instant, translator: &impl Translator) {
        match event {
            ReplyEvent::Thinking(piece) => self.transcript.hear(Kind::Thinking, &piece, now),
            ReplyEvent::Text(piece) => {
                self.writing = true;
                self.audible.wrote(&piece, self.prompter.width().columns());
                self.transcript.hear(Kind::Answer, &piece, now);
            }
            ReplyEvent::ToolStarted { id, tool } => {
                if tool.kind == ToolKind::Delegate && self.transcript.is_live() {
                    self.agents.start(id.clone(), tool.subject.clone(), now);
                }
                if tool.kind == ToolKind::Skill && self.transcript.is_live() {
                    self.loaded.start(&id, &tool.subject);
                }
                if self.transcript.is_live() {
                    self.audible.tool_started(tool.kind == ToolKind::Delegate);
                }
                let tool = started(&tool, translator);
                self.transcript.start_tool(id, tool, now);
            }
            ReplyEvent::ToolOutput { id, lines } => self.transcript.tool_output(&id, lines),
            ReplyEvent::ToolChanged { id, change } => {
                self.transcript.change_tool(&id, change_of(&change), now);
                self.touched.record(*change);
            }
            ReplyEvent::ToolEnded { id, end } => {
                let exchange = self.transcript.exchanges().saturating_sub(1);
                self.loaded.end(&id, end, exchange);
                if !matches!(end, ToolEnd::Stopped) {
                    self.audible
                        .tool_ended(matches!(end, ToolEnd::Failed | ToolEnd::Refused));
                }
                let result = result(end, translator);
                self.agents.end(&id, now);
                let answered = self.answered.iter().position(|(asking, _)| *asking == id);
                let answered = answered.map(|at| self.answered.swap_remove(at).1);
                let aside = match (self.agents.get(&id), answered) {
                    (_, Some(answers)) => answers.map(Summed::whole),
                    (Some(agent), None) => {
                        Some(Summed::whole(agent::aside(agent, now, translator)))
                    }
                    (None, None) => self.transcript.running_tool(&id).and_then(|(tool, since)| {
                        let elapsed = now.saturating_duration_since(since);
                        aside(tool, (&result, elapsed), translator)
                    }),
                };
                let aside = aside.as_ref().map(Summed::as_aside);
                self.transcript.end_tool(&id, aside, now);
            }
            ReplyEvent::Agent { id, event } => self.follow_agent(&id, event, translator),
            ReplyEvent::Answered { id, answers } => {
                let aside = self.footnote(&answers, now, translator);
                self.answered.push((id, aside));
            }
            ReplyEvent::Unshown(_) | ReplyEvent::Counted(_) => {}
            ReplyEvent::Compacted { before, after } => {
                let notice = compacted(before, after, translator);
                self.transcript.hear(Kind::Notice, &notice, now);
            }
        }
    }

    pub(crate) fn end_reply(
        &mut self,
        notice: Option<&str>,
        written: Option<u64>,
        now: Instant,
    ) -> Option<Prompt> {
        self.instrument.end(written, now);
        if self.hold_the_end(notice, written) || self.wait_for_the_end(notice, written, now) {
            return None;
        }
        self.finish_reply(notice, written, now);
        self.send_the_queue(now)
    }

    pub(super) fn end_without_a_word(&mut self, now: Instant) {
        self.finish_reply(None, None, now);
    }

    pub(super) fn finish_reply(
        &mut self,
        notice: Option<&str>,
        written: Option<u64>,
        now: Instant,
    ) {
        self.audible
            .settled(notice.is_none() && self.transcript.is_live());
        self.question = None;
        self.inquiry = None;
        self.held_inquiry = None;
        self.answered.clear();
        self.loaded.land(now);
        self.agents.end_working(now);
        self.instrument.end(written, now);
        self.transcript.end_reply(notice, now);
        self.help.stir(now);
    }

    pub(crate) fn ask(
        &mut self,
        permission: &Permission,
        now: Instant,
        translator: &impl Translator,
    ) {
        if !self.transcript.is_live() {
            return;
        }
        let width = self.prompter.width();
        let mut question = Question::new(permission, width, now, translator);
        question.fit_to(self.rows_in_view);
        self.question = Some(question);
        self.audible.asked();
        self.reader.come_back();
    }

    pub(crate) fn answer_to(
        &mut self,
        key: &Key,
        modifiers: ModifiersState,
        now: Instant,
    ) -> Option<Answer> {
        self.question.as_mut()?.answer_to(key, modifiers, now)
    }

    pub(crate) fn close_question(&mut self) {
        self.question = None;
    }

    pub(crate) const fn is_asking(&self) -> bool {
        self.puts_a_question()
    }

    pub(crate) fn put_questions(
        &mut self,
        questions: &Questions,
        now: Instant,
        translator: &impl Translator,
    ) {
        if !self.transcript.is_live() {
            return;
        }
        let width = self.prompter.width();
        self.held_inquiry = Inquiry::new(questions, width, now, translator);
        self.show_held_questions(now);
    }

    pub(in crate::conversation::flow) fn show_held_questions(&mut self, now: Instant) {
        if self.is_pacing() || self.inquiry.is_some() {
            return;
        }
        if let Some(mut inquiry) = self.held_inquiry.take() {
            inquiry.show_from(now);
            self.inquiry = Some(inquiry);
            self.audible.asked();
            self.reader.come_back();
        }
    }

    pub(crate) fn answer_questions(
        &mut self,
        key: &Key,
        (text, modifiers): (Option<&str>, ModifiersState),
        now: Instant,
    ) -> Option<Answers> {
        self.blink.restart(now);
        let answers = self.inquiry.as_mut()?.key(key, text, modifiers, now);
        self.reader.come_back();
        answers
    }

    pub(crate) fn press_questions(
        &mut self,
        at: winit::dpi::PhysicalPosition<f64>,
        layout: &crate::canvas::Layout,
        now: Instant,
    ) -> Option<Answers> {
        let stage = crate::conversation::stage::Stage::of(layout);
        let row = stage.row_at(dot_transcript::to_f32(at.y), self.reader.focus(now))?;
        let row = row.checked_sub(self.below(now).draft)?;
        let answers = self.inquiry.as_mut()?.press(row, now);
        self.reader.come_back();
        answers
    }

    pub(crate) fn take_heard(&mut self) -> Vec<super::Heard> {
        self.audible.take()
    }

    pub(crate) const fn is_questioning(&self) -> bool {
        self.inquiry.is_some()
    }

    pub(crate) fn close_inquiry(&mut self) {
        self.inquiry = None;
    }

    fn footnote(
        &mut self,
        answers: &[AnsweredQuestion],
        now: Instant,
        translator: &impl Translator,
    ) -> Option<String> {
        let lines = answered::footnote(answers, translator);
        let pairs: Vec<(&str, &str)> = lines
            .iter()
            .map(|(label, answer)| (label.as_str(), answer.as_str()))
            .collect();
        if self.transcript.footnote(&pairs, now) {
            return None;
        }
        Some(answered::summed_up(answers, translator))
    }
}

fn compacted(before: u64, after: u64, translator: &impl Translator) -> String {
    format!(
        "{} {} → {}",
        translator.translate(Text::ConversationCompacted),
        token_count(before),
        token_count(after)
    )
}

#[cfg(test)]
#[path = "../../../../../../tests/dot-desktop/conversation/flow/reply/mod.rs"]
mod tests;
