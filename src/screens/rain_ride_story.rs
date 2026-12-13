//! Isolated, deterministic state for the rain-fare prototype. No campaign state or saves.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Start,
    Wipers,
    Mirror,
    KeepWatchingRoad,
    Rules,
    CloseRules,
    Restart,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Start => "Take the river road",
            Self::Wipers => "Switch on wipers",
            Self::Mirror => "Look in the mirror",
            Self::KeepWatchingRoad => "Keep eyes on the road",
            Self::Rules => "Rules",
            Self::CloseRules => "Back to the fare",
            Self::Restart => "Replay fare",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Pickup,
    Rain,
    Request,
    Paid,
    MissedFare,
    Stranded,
}

const PICKUP: &[Action] = &[Action::Start, Action::Rules];
const RAIN: &[Action] = &[Action::Wipers, Action::KeepWatchingRoad, Action::Rules];
const REQUEST: &[Action] = &[
    Action::Mirror,
    Action::KeepWatchingRoad,
    Action::Wipers,
    Action::Rules,
];
const CLEAR_REQUEST: &[Action] = &[Action::Mirror, Action::KeepWatchingRoad, Action::Rules];
const FINISHED: &[Action] = &[Action::Restart];
const READING: &[Action] = &[Action::CloseRules];

pub struct Ride {
    phase: Phase,
    wipers_on: bool,
    reading_rules: bool,
}

impl Default for Ride {
    fn default() -> Self {
        Self {
            phase: Phase::Pickup,
            wipers_on: false,
            reading_rules: false,
        }
    }
}

impl Ride {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, action: Action) {
        if !self.actions().contains(&action) {
            return;
        }

        match action {
            Action::Start => self.phase = Phase::Rain,
            Action::Wipers => {
                self.wipers_on = true;
                self.phase = Phase::Request;
            }
            Action::Mirror => {
                self.phase = if self.wipers_on {
                    Phase::Paid
                } else {
                    Phase::Stranded
                };
            }
            Action::KeepWatchingRoad => {
                self.phase = match self.phase {
                    Phase::Rain => Phase::Request,
                    Phase::Request => Phase::MissedFare,
                    other => other,
                };
            }
            Action::Rules => self.reading_rules = true,
            Action::CloseRules => self.reading_rules = false,
            Action::Restart => *self = Self::new(),
        }
    }

    pub fn line(&self) -> &'static str {
        if self.reading_rules {
            return "Rain fare protocol";
        }

        match self.phase {
            Phase::Pickup => "The passenger gives no street number. \"Just take the river road.\"",
            Phase::Rain => "Rain swallows the lane markings. A bend sign flickers through the glass.",
            Phase::Request => "\"Driver. Look at me. I need you to see where I get out.\"",
            Phase::Paid => {
                "In the mirror, she points to a drowned bus stop. You catch the bend and pull in."
            }
            Phase::MissedFare => {
                "You make the bend. At the next light, the back seat is empty and the fare is gone."
            }
            Phase::Stranded => {
                "You catch her pointing at the river. When you look back, the kerb is under a wheel."
            }
        }
    }

    pub fn hint(&self) -> &'static str {
        if self.reading_rules {
            return "Clear the windscreen before looking away. You can refuse a passenger's request, but you might miss a tell. Take your time: no decisions advance while you read.";
        }

        match self.phase {
            Phase::Pickup => "River road: low visibility, tight bend ahead.",
            Phase::Rain => {
                "The wipers can clear a momentary view. You can also stay focused ahead."
            }
            Phase::Request if self.wipers_on => {
                "The sweep shows where the road bends. A brief glance could reveal her stop."
            }
            Phase::Request => {
                "A glance could reveal her stop, but the glass is blind and the bend is close."
            }
            Phase::Paid => "Fare paid. The meter clears before the door closes.",
            Phase::MissedFare => "Cab intact. You missed the only clue to her stop.",
            Phase::Stranded => {
                "Fare lost. The wipers could have shown the bend before you glanced."
            }
        }
    }

    pub fn actions(&self) -> &'static [Action] {
        if self.reading_rules {
            return READING;
        }

        match self.phase {
            Phase::Pickup => PICKUP,
            Phase::Rain => RAIN,
            Phase::Request if self.wipers_on => CLEAR_REQUEST,
            Phase::Request => REQUEST,
            Phase::Paid | Phase::MissedFare | Phase::Stranded => FINISHED,
        }
    }

    pub fn finished(&self) -> bool {
        self.phase == Phase::Paid
            || self.phase == Phase::MissedFare
            || self.phase == Phase::Stranded
    }

    pub fn wipers(&self) -> bool {
        self.wipers_on
    }

    pub fn mirror(&self) -> bool {
        matches!(self.phase, Phase::Paid | Phase::Stranded)
    }

    pub fn rules_open(&self) -> bool {
        self.reading_rules
    }
}
