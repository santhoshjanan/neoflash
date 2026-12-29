// One undo history for a book: typing, and changes to its chapters.
use crate::{chapters::ListEdit, darlings, markup::Chapter, notes::Page, progress::Unit, stickies};
use iced::widget::text_editor::Cursor;

const STEPS: usize = 1_000;
const BYTES: usize = 8_000_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Caret {
    pub id: String,
    // None leaves the caret where it was in that chapter.
    pub cursor: Option<Cursor>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    // Each chapter before and after. None means that it was not in the book.
    pub chapters: Vec<(String, Option<Chapter>, Option<Chapter>)>,
    pub edits: Vec<ListEdit>,
    pub back: Vec<ListEdit>,
    // What goes into Darlings or comes out of it, and the way back.
    pub darlings: Vec<darlings::Edit>,
    pub darlings_back: Vec<darlings::Edit>,
    // The same for sticky notes.
    pub stickies: Vec<stickies::Edit>,
    pub stickies_back: Vec<stickies::Edit>,
    // Pages of notes that get those of another chapter, before and after. One that is the
    // same on both sides came back with its chapter, or has nothing to get.
    pub notes: Vec<(Page, String, String)>,
    pub from: Caret,
    pub to: Caret,
    // What the step earned, for each writing day.
    pub credit: Vec<(i64, i64)>,
    // The sprint it was made in, and what it earned there.
    pub sprint: Option<(u32, i64)>,
    // What was counted then.
    pub unit: Unit,
}
impl Step {
    pub fn turned(self) -> Self {
        let chapters = self.chapters.into_iter();
        Self {
            chapters: chapters.map(|(id, a, b)| (id, b, a)).collect(),
            edits: self.back,
            back: self.edits,
            darlings: self.darlings_back,
            darlings_back: self.darlings,
            stickies: self.stickies_back,
            stickies_back: self.stickies,
            notes: self.notes.into_iter().map(|(p, a, b)| (p, b, a)).collect(),
            from: self.to,
            to: self.from,
            credit: self.credit.into_iter().map(|(day, n)| (day, -n)).collect(),
            sprint: self.sprint.map(|(id, n)| (id, -n)),
            unit: self.unit,
        }
    }
    // It changes nothing on any page.
    pub fn only_darlings(&self) -> bool {
        self.chapters.is_empty() && self.edits.is_empty() && !self.darlings.is_empty()
    }
    // The memory that this step needs and its neighbours do not share.
    fn weight(&self) -> usize {
        let sides = |(_, a, b): &(String, Option<Chapter>, Option<Chapter>)| {
            let one = |c: &Option<Chapter>, beside: &Option<Chapter>| {
                c.as_ref().map_or(0, |c| c.weight(beside.as_ref()))
            };
            one(a, b) + one(b, a)
        };
        let notes = self.notes.iter().map(|(_, a, b)| a.len() + b.len());
        self.chapters.iter().map(sides).chain(notes).sum()
    }
}
#[derive(Default)]
pub struct History {
    done: Vec<(Step, usize)>,
    undone: Vec<(Step, usize)>,
}
impl History {
    pub fn add(&mut self, step: Step) {
        self.undone.clear();
        let weight = step.weight();
        self.done.push((step, weight));
        let mut total: usize = self.done.iter().map(|(_, weight)| weight).sum();
        let mut old = 0;
        while self.done.len() - old > 1 && (self.done.len() - old > STEPS || total > BYTES) {
            total -= self.done[old].1;
            old += 1;
        }
        self.done.drain(..old);
    }
    // Makes the last step end where this one ends, so that both are undone together.
    pub fn merge(&mut self, step: Step) {
        let same = |last: &Step| {
            let ids = |s: &Step| s.chapters.iter().map(|c| c.0.clone()).collect::<Vec<_>>();
            let same = last.unit == step.unit && last.edits.len() == step.edits.len();
            let own = |s: &Step| {
                let lists = s.darlings.is_empty() && s.stickies.is_empty();
                lists && s.notes.is_empty()
            };
            let moves = !own(last) || !own(&step);
            same && !moves && ids(last) == ids(&step)
        };
        let last = self.done.pop_if(|(last, _)| same(last));
        let Some((mut last, _)) = last else {
            return self.add(step);
        };
        for (last, new) in last.chapters.iter_mut().zip(step.chapters) {
            last.2 = new.2;
        }
        last.edits = step.edits;
        last.to = step.to;
        for (day, credit) in step.credit {
            match last.credit.iter_mut().find(|(known, _)| *known == day) {
                Some((_, sum)) => *sum += credit,
                None => last.credit.push((day, credit)),
            }
        }
        // What was earned in a sprint that is over no longer matters.
        last.sprint = match (last.sprint, step.sprint) {
            (Some((old, had)), Some((id, more))) if old == id => Some((id, had + more)),
            (old, new) => new.or(old),
        };
        self.add(last);
    }
    // The last step also changes these sticky notes.
    pub fn noted(&mut self, stickies: Vec<stickies::Edit>, back: Vec<stickies::Edit>) {
        if let Some((step, _)) = self.done.last_mut() {
            (step.stickies, step.stickies_back) = (stickies, back);
        }
    }
    pub fn can(&self, back: bool) -> bool {
        !if back { &self.done } else { &self.undone }.is_empty()
    }
    // The next step to undo or redo, turned so that it can be applied.
    pub fn next(&self, back: bool) -> Option<Step> {
        if back {
            self.done.last().map(|(step, _)| step.clone().turned())
        } else {
            self.undone.last().map(|(step, _)| step.clone())
        }
    }
    // The step that next gave was applied, with the notes that go along now.
    pub fn made(&mut self, back: bool, step: Step) {
        let weight = step.weight();
        if back {
            self.done.pop();
            self.undone.push((step.turned(), weight));
        } else {
            self.undone.pop();
            self.done.push((step, weight));
        }
    }
    // The same for one that is as it was.
    pub fn moved(&mut self, back: bool) {
        if back {
            self.undone.extend(self.done.pop());
        } else {
            self.done.extend(self.undone.pop());
        }
    }
    // What a sprint loses with the passage that a step has put into Darlings is given
    // back with it.
    pub fn sprint_of(&self, id: &str) -> Option<(u32, i64)> {
        let adds = |step: &&(Step, usize)| {
            let mut edits = step.0.darlings.iter();
            // A footnote's words were never counted.
            edits.any(|e| match e {
                darlings::Edit::Add { darling, .. } => darling.id() == id && !darling.is_footnote(),
                darlings::Edit::Drop { .. } => false,
            })
        };
        let step = self.done.iter().rev().find(adds)?;
        step.0.sprint.map(|(sprint, words)| (sprint, -words))
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    // The chapters that undo or redo could change.
    pub fn chapters(&self) -> impl Iterator<Item = &str> {
        let steps = self.done.iter().chain(&self.undone);
        steps.flat_map(|(step, _)| step.chapters.iter().map(|c| &c.0[..]))
    }
}
#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
