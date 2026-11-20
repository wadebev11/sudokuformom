use crate::game::Game;
use crate::grid::{CELL_COUNT, Cell, Digit, cell_name};
use crate::techniques::{LogicBoard, Step, Technique};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hint {
    /// A number the player entered that doesn't match the solution.
    Mistake(Cell),
    /// A cell's answer that the player crossed out of its Pencil Marks.
    CrossedOutAnswer(Cell, Digit),
    Step(Step),
}

impl Hint {
    pub fn cells(&self) -> Vec<Cell> {
        match self {
            Hint::Mistake(cell) | Hint::CrossedOutAnswer(cell, _) => vec![*cell],
            Hint::Step(step) => step.cells.clone(),
        }
    }

    /// Cells the Hint changes when applied.
    pub fn target_cells(&self) -> Vec<Cell> {
        match self {
            Hint::Mistake(cell) | Hint::CrossedOutAnswer(cell, _) => vec![*cell],
            Hint::Step(step) => step
                .placement
                .iter()
                .chain(&step.eliminations)
                .map(|(cell, _)| *cell)
                .collect(),
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Hint::Mistake(_) => "Mistake",
            Hint::CrossedOutAnswer(..) => "Mistake in your notes",
            Hint::Step(step) => step.technique.name(),
        }
    }

    pub fn technique(&self) -> Option<Technique> {
        match self {
            Hint::Mistake(_) | Hint::CrossedOutAnswer(..) => None,
            Hint::Step(step) => Some(step.technique),
        }
    }

    pub fn explanation(&self) -> String {
        match self {
            Hint::Mistake(cell) => format!("The number in {} isn't right.", cell_name(*cell)),
            Hint::CrossedOutAnswer(cell, digit) => format!(
                "The {digit} you crossed out of {} is the number that belongs there.",
                cell_name(*cell)
            ),
            Hint::Step(step) => step.explanation.clone(),
        }
    }

    pub fn places_a_number(&self) -> bool {
        matches!(self, Hint::Step(step) if step.placement.is_some())
    }
}

impl Game {
    /// Finds the simplest next step from the numbers on the board, ignoring
    /// Pencil Marks as evidence. Eliminations the player already crossed out,
    /// or an earlier Hint showed, are left out, so repeated Hints keep moving forward.
    pub fn hint(&mut self) -> Option<Hint> {
        let hint = match (0..CELL_COUNT).find(|cell| self.is_mistake(*cell)) {
            Some(cell) => Some(Hint::Mistake(cell)),
            None => match self.crossed_out_answer() {
                Some((cell, digit)) => Some(Hint::CrossedOutAnswer(cell, digit)),
                None => self.next_unseen_step().map(Hint::Step),
            },
        };
        if let Some(Hint::Step(step)) = &hint {
            self.shown_eliminations.extend(&step.eliminations);
        }
        hint
    }

    fn next_unseen_step(&self) -> Option<Step> {
        let mut board = LogicBoard::new(&self.board());
        let mut found = None;
        while found.is_none()
            && let Some(step) = board.next_step()
        {
            let unseen = self.without_known_eliminations(&step);
            if unseen.placement.is_none() && unseen.eliminations.is_empty() {
                board.apply(&step);
            } else {
                found = Some(unseen);
            }
        }
        found
    }

    fn without_known_eliminations(&self, step: &Step) -> Step {
        Step {
            eliminations: step
                .eliminations
                .iter()
                .filter(|(cell, digit)| {
                    !self.is_crossed_out(*cell, *digit)
                        && !self.shown_eliminations.contains(&(*cell, *digit))
                })
                .copied()
                .collect(),
            ..step.clone()
        }
    }
}
